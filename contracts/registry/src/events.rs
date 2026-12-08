//! Typed contract events for the registry.
//!
//! Every event is declared with the `#[contractevent]` macro so its shape is
//! published in the contract spec. That lets the SorobanScope indexer decode
//! topics and data into typed JSON without guessing (and fall back to a
//! generic ScVal conversion only when a contract has no spec).
//!
//! All registry events share the `"registry"` prefix topic; the second static
//! topic is the event name and the optional dynamic topic is the indexed
//! contract address so the API can filter by topic value.
use crate::storage::ContractEntry;
use soroban_sdk::{contractevent, Address, BytesN, Env};

/// Emitted once when the contract is initialized.
#[contractevent(topics = ["registry", "init"])]
pub struct Initialized {
    pub admin: Address,
    pub fee_token: Option<Address>,
    pub fee_amount: i128,
}

/// Emitted when a new contract entry is registered.
#[contractevent(topics = ["registry", "register"])]
pub struct Registered {
    /// Address of the contract being indexed (topic so it is filterable).
    #[topic]
    pub contract_id: Address,
    pub id: u32,
    pub owner: Address,
    pub name: soroban_sdk::String,
    pub source_url: soroban_sdk::String,
    pub wasm_hash: BytesN<32>,
    pub registered_at_ledger: u32,
    pub active: bool,
}

/// Emitted when an existing entry is updated.
#[contractevent(topics = ["registry", "update"])]
pub struct Updated {
    #[topic]
    pub contract_id: Address,
    pub id: u32,
    pub name: soroban_sdk::String,
    pub source_url: soroban_sdk::String,
    pub wasm_hash: BytesN<32>,
    pub updated_at_ledger: u32,
    pub active: bool,
}

/// Emitted when ownership of an entry is transferred.
#[contractevent(topics = ["registry", "transfer"])]
pub struct OwnershipTransferred {
    #[topic]
    pub contract_id: Address,
    pub id: u32,
    pub from: Address,
    pub to: Address,
}

/// Emitted when the admin changes the registration fee.
#[contractevent(topics = ["registry", "fee"])]
pub struct FeeChanged {
    pub fee_token: Option<Address>,
    pub fee_amount: i128,
}

/// Emitted once when the contract is initialized.
pub fn initialized(env: &Env, admin: &Address, fee_token: &Option<Address>, fee_amount: &i128) {
    Initialized {
        admin: admin.clone(),
        fee_token: fee_token.clone(),
        fee_amount: *fee_amount,
    }
    .publish(env);
}

/// Emitted when a new contract entry is registered.
pub fn registered(env: &Env, entry: &ContractEntry) {
    Registered {
        contract_id: entry.contract_id.clone(),
        id: entry.id,
        owner: entry.owner.clone(),
        name: entry.name.clone(),
        source_url: entry.source_url.clone(),
        wasm_hash: entry.wasm_hash.clone(),
        registered_at_ledger: entry.registered_at_ledger,
        active: entry.active,
    }
    .publish(env);
}

/// Emitted when an existing entry is updated.
pub fn updated(env: &Env, entry: &ContractEntry) {
    Updated {
        contract_id: entry.contract_id.clone(),
        id: entry.id,
        name: entry.name.clone(),
        source_url: entry.source_url.clone(),
        wasm_hash: entry.wasm_hash.clone(),
        updated_at_ledger: entry.updated_at_ledger,
        active: entry.active,
    }
    .publish(env);
}

/// Emitted when ownership of an entry is transferred.
pub fn transferred(env: &Env, contract_id: &Address, id: u32, from: &Address, to: &Address) {
    OwnershipTransferred {
        contract_id: contract_id.clone(),
        id,
        from: from.clone(),
        to: to.clone(),
    }
    .publish(env);
}

/// Emitted when the admin changes the registration fee.
pub fn fee_changed(env: &Env, fee_token: &Option<Address>, fee_amount: &i128) {
    FeeChanged {
        fee_token: fee_token.clone(),
        fee_amount: *fee_amount,
    }
    .publish(env);
}
