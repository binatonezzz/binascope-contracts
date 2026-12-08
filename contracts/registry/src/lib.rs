#![no_std]
//! # SorobanScope Registry
//!
//! A public, on-chain directory of Soroban contracts that should be indexed by
//! SorobanScope. Anyone can register a contract (optionally paying a fee in a
//! Stellar Asset Contract token), and the indexer discovers what to poll by
//! reading this contract.
//!
//! ## Wasm hash verification (limitation)
//! `soroban-sdk` **30.0.0** does not expose a host function that lets a
//! contract read *another* contract's executable (Wasm) hash. The registry
//! therefore stores the *claimed* hash supplied by the owner and emits it so
//! it is publicly auditable. Off-chain components (the deploy script and the
//! SorobanScope indexer, via RPC `getContractData`) cross-check the claimed
//! hash against the on-chain Wasm. This is documented prominently in the
//! README and in `docs/`.
use crate::error::RegistryError;
use crate::storage::{ContractEntry, DataKey};
use soroban_sdk::{contract, contractimpl, token, Address, BytesN, Env, String, Vec};

mod error;
mod events;
mod storage;

#[cfg(test)]
mod test;

/// ~5s per ledger on testnet.
const DAY_IN_LEDGERS: u32 = 17_280;
/// Instance (admin/fee/counter) TTL bump window.
const INSTANCE_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
const INSTANCE_LIFETIME_THRESHOLD: u32 = INSTANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;
/// Persistent (entry) TTL bump window - long, entries are durable data.
const PERSISTENT_BUMP_AMOUNT: u32 = 180 * DAY_IN_LEDGERS;
const PERSISTENT_LIFETIME_THRESHOLD: u32 = PERSISTENT_BUMP_AMOUNT - DAY_IN_LEDGERS;

const MAX_NAME_LEN: u32 = 64;
const MAX_URL_LEN: u32 = 256;

#[contract]
pub struct Registry;

#[contractimpl]
impl Registry {
    /// Initialize the registry. Can only be called once.
    ///
    /// * `admin` - the address allowed to change the fee.
    /// * `fee_token` - optional SAC token used to charge a registration fee.
    /// * `fee_amount` - fee amount in the token's smallest unit (0 = free).
    pub fn initialize(
        env: Env,
        admin: Address,
        fee_token: Option<Address>,
        fee_amount: i128,
    ) -> Result<(), RegistryError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(RegistryError::AlreadyInitialized);
        }
        if fee_amount < 0 {
            return Err(RegistryError::InvalidFee);
        }
        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::FeeToken, &fee_token);
        env.storage()
            .instance()
            .set(&DataKey::FeeAmount, &fee_amount);
        env.storage().instance().set(&DataKey::NextId, &0_u32);
        Self::bump_instance(&env);

        events::initialized(&env, &admin, &fee_token, &fee_amount);
        Ok(())
    }

    /// Register a contract for indexing. Returns the assigned entry id.
    ///
    /// If a fee is configured, `owner` must have authorized a SAC transfer of
    /// `fee_amount` of `fee_token` to the registry admin (this happens as part
    /// of `owner`'s authorization for this call).
    pub fn register(
        env: Env,
        owner: Address,
        contract_id: Address,
        name: String,
        source_url: String,
        wasm_hash: BytesN<32>,
    ) -> Result<u32, RegistryError> {
        owner.require_auth();
        Self::require_initialized(&env)?;
        Self::validate_metadata(&name, &source_url)?;
        Self::charge_fee(&env, &owner)?;

        let id: u32 = env
            .storage()
            .instance()
            .get(&DataKey::NextId)
            .ok_or(RegistryError::NotInitialized)?;
        let sequence = env.ledger().sequence();

        let entry = ContractEntry {
            id,
            owner: owner.clone(),
            contract_id,
            name,
            source_url,
            wasm_hash,
            registered_at_ledger: sequence,
            updated_at_ledger: sequence,
            active: true,
        };
        Self::write_entry(&env, &entry);

        let next = id.checked_add(1).ok_or(RegistryError::Overflow)?;
        env.storage().instance().set(&DataKey::NextId, &next);
        Self::bump_instance(&env);

        events::registered(&env, &entry);
        Ok(id)
    }

    /// Update the mutable metadata of an entry the caller owns.
    pub fn update(
        env: Env,
        owner: Address,
        id: u32,
        name: String,
        source_url: String,
        wasm_hash: BytesN<32>,
    ) -> Result<(), RegistryError> {
        owner.require_auth();
        Self::require_initialized(&env)?;
        Self::validate_metadata(&name, &source_url)?;

        let mut entry = Self::read_entry(&env, id)?;
        if entry.owner != owner {
            return Err(RegistryError::NotOwner);
        }

        entry.name = name;
        entry.source_url = source_url;
        entry.wasm_hash = wasm_hash;
        entry.updated_at_ledger = env.ledger().sequence();
        Self::write_entry(&env, &entry);
        Self::bump_instance(&env);

        events::updated(&env, &entry);
        Ok(())
    }

    /// Enable or disable indexing for an entry the caller owns.
    pub fn set_active(
        env: Env,
        owner: Address,
        id: u32,
        active: bool,
    ) -> Result<(), RegistryError> {
        owner.require_auth();
        Self::require_initialized(&env)?;

        let mut entry = Self::read_entry(&env, id)?;
        if entry.owner != owner {
            return Err(RegistryError::NotOwner);
        }

        entry.active = active;
        entry.updated_at_ledger = env.ledger().sequence();
        Self::write_entry(&env, &entry);
        Self::bump_instance(&env);

        events::updated(&env, &entry);
        Ok(())
    }

    /// Transfer ownership of an entry to `new_owner`.
    pub fn transfer_ownership(
        env: Env,
        current_owner: Address,
        id: u32,
        new_owner: Address,
    ) -> Result<(), RegistryError> {
        current_owner.require_auth();
        Self::require_initialized(&env)?;

        let mut entry = Self::read_entry(&env, id)?;
        if entry.owner != current_owner {
            return Err(RegistryError::NotOwner);
        }
        if entry.owner == new_owner {
            return Err(RegistryError::SameOwner);
        }

        entry.owner = new_owner.clone();
        entry.updated_at_ledger = env.ledger().sequence();
        Self::write_entry(&env, &entry);
        Self::bump_instance(&env);

        events::transferred(&env, &entry.contract_id, id, &current_owner, &new_owner);
        Ok(())
    }

    /// Fetch a single entry by id.
    pub fn get(env: Env, id: u32) -> Result<ContractEntry, RegistryError> {
        Self::read_entry(&env, id)
    }

    /// Number of entries ever registered (next id).
    pub fn count(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::NextId)
            .unwrap_or_default()
    }

    /// Paginated listing of entries in id order.
    pub fn list(env: Env, start: u32, limit: u32) -> Vec<ContractEntry> {
        let mut out = Vec::new(&env);
        let count = Self::count(env.clone());
        let mut i = start;
        while i < count && out.len() < limit {
            if let Ok(entry) = Self::read_entry(&env, i) {
                out.push_back(entry);
            }
            i = i.saturating_add(1);
        }
        out
    }

    /// Current admin address.
    pub fn admin(env: Env) -> Result<Address, RegistryError> {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(RegistryError::NotInitialized)
    }

    /// Current fee configuration as `(token, amount)`.
    pub fn fee(env: Env) -> (Option<Address>, i128) {
        let token: Option<Address> = env.storage().instance().get(&DataKey::FeeToken).flatten();
        let amount: i128 = env
            .storage()
            .instance()
            .get(&DataKey::FeeAmount)
            .unwrap_or_default();
        (token, amount)
    }

    /// Admin-only: change the registration fee.
    pub fn set_fee(
        env: Env,
        admin: Address,
        fee_token: Option<Address>,
        fee_amount: i128,
    ) -> Result<(), RegistryError> {
        admin.require_auth();
        let stored: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(RegistryError::NotInitialized)?;
        if stored != admin {
            return Err(RegistryError::Unauthorized);
        }
        if fee_amount < 0 {
            return Err(RegistryError::InvalidFee);
        }

        env.storage().instance().set(&DataKey::FeeToken, &fee_token);
        env.storage()
            .instance()
            .set(&DataKey::FeeAmount, &fee_amount);
        Self::bump_instance(&env);

        events::fee_changed(&env, &fee_token, &fee_amount);
        Ok(())
    }

    // ---------------------------------------------------------------------
    // Internal helpers
    // ---------------------------------------------------------------------

    fn require_initialized(env: &Env) -> Result<(), RegistryError> {
        if env.storage().instance().has(&DataKey::Admin) {
            Ok(())
        } else {
            Err(RegistryError::NotInitialized)
        }
    }

    fn validate_metadata(name: &String, source_url: &String) -> Result<(), RegistryError> {
        if name.is_empty() {
            return Err(RegistryError::EmptyName);
        }
        if name.len() > MAX_NAME_LEN {
            return Err(RegistryError::NameTooLong);
        }
        if source_url.len() > MAX_URL_LEN {
            return Err(RegistryError::UriTooLong);
        }
        Ok(())
    }

    /// Collect the registration fee through the Stellar Asset Contract.
    ///
    /// No custom balance bookkeeping is performed: the SAC `transfer` moves the
    /// tokens directly from `owner` to the registry admin.
    fn charge_fee(env: &Env, owner: &Address) -> Result<(), RegistryError> {
        let fee_amount: i128 = env
            .storage()
            .instance()
            .get(&DataKey::FeeAmount)
            .unwrap_or_default();
        if fee_amount <= 0 {
            return Ok(());
        }
        let fee_token: Option<Address> = env.storage().instance().get(&DataKey::FeeToken).flatten();
        let token_id = fee_token.ok_or(RegistryError::InvalidFee)?;
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(RegistryError::NotInitialized)?;

        token::TokenClient::new(env, &token_id).transfer(owner, &admin, &fee_amount);
        Ok(())
    }

    fn write_entry(env: &Env, entry: &ContractEntry) {
        let key = DataKey::Entry(entry.id);
        env.storage().persistent().set(&key, entry);
        env.storage().persistent().extend_ttl(
            &key,
            PERSISTENT_LIFETIME_THRESHOLD,
            PERSISTENT_BUMP_AMOUNT,
        );
    }

    fn read_entry(env: &Env, id: u32) -> Result<ContractEntry, RegistryError> {
        let key = DataKey::Entry(id);
        let entry = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(RegistryError::NotFound)?;
        env.storage().persistent().extend_ttl(
            &key,
            PERSISTENT_LIFETIME_THRESHOLD,
            PERSISTENT_BUMP_AMOUNT,
        );
        Ok(entry)
    }

    fn bump_instance(env: &Env) {
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
    }
}
