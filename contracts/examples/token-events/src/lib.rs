#![no_std]
//! # SorobanScope Token Events (example fixture)
//!
//! A demo contract that moves value exclusively through the **Stellar Asset
//! Contract** (no custom balance bookkeeping) and emits *rich* event payloads:
//! structs, an enum, a `Vec<i128>`, `Address`es and `i128` amounts. It exists to
//! exercise the SorobanScope decoder end to end.
use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, vec, Address, Env,
    String, Vec,
};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Token,
}

/// Enum embedded in event payloads to exercise enum decoding.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Action {
    Mint,
    Burn,
    Transfer,
}

/// Struct event payload (exercise struct decoding).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MovementEvent {
    pub action: Action,
    pub from: Option<Address>,
    pub to: Option<Address>,
    pub amount: i128,
}

/// Struct event with a vec + string (exercise vec/string decoding).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DemoEvent {
    pub actor: Address,
    pub action: Action,
    pub amounts: Vec<i128>,
    pub note: String,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum TokenEventsError {
    NotInitialized = 1,
    AlreadyInitialized = 2,
    Unauthorized = 3,
    BadAmount = 4,
}

const DAY_IN_LEDGERS: u32 = 17_280;
const INSTANCE_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
const INSTANCE_LIFETIME_THRESHOLD: u32 = INSTANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;

// -- events ----------------------------------------------------------------

/// Emitted once when the contract is initialized.
#[contractevent(topics = ["tokens", "init"])]
pub struct Initialized {
    pub admin: Address,
    pub token: Address,
}

/// Emitted when value moves from `from` to `to`. The whole `MovementEvent`
/// struct (enum + option addresses + i128) is the single-value payload.
#[contractevent(topics = ["tokens", "transfer"], data_format = "single-value")]
pub struct Transfer {
    pub movement: MovementEvent,
}

/// Emitted when the admin mints value to `to`.
#[contractevent(topics = ["tokens", "mint"], data_format = "single-value")]
pub struct Mint {
    pub movement: MovementEvent,
}

/// Emitted when value is burned from `from`.
#[contractevent(topics = ["tokens", "burn"], data_format = "single-value")]
pub struct Burn {
    pub movement: MovementEvent,
}

/// Emitted by `emit_demo`; carries a struct, enum, `Vec<i128>`, `Address` and
/// `String` so the decoder can be tested against rich ScVals.
#[contractevent(topics = ["tokens", "demo"], data_format = "single-value")]
pub struct Demo {
    pub event: DemoEvent,
}

#[contract]
pub struct TokenEvents;

#[contractimpl]
impl TokenEvents {
    /// Bind the contract to a SAC `token`. The contract admin is expected to be
    /// set as the SAC admin so `mint`/`burn` can be forwarded.
    pub fn initialize(env: Env, admin: Address, token: Address) -> Result<(), TokenEventsError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(TokenEventsError::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        Self::bump(&env);
        Initialized { admin, token }.publish(&env);
        Ok(())
    }

    /// Move `amount` from `from` to `to` through the SAC.
    pub fn transfer(
        env: Env,
        from: Address,
        to: Address,
        amount: i128,
    ) -> Result<(), TokenEventsError> {
        from.require_auth();
        if amount <= 0 {
            return Err(TokenEventsError::BadAmount);
        }
        token::TokenClient::new(&env, &Self::token(&env)?).transfer(&from, &to, &amount);
        Transfer {
            movement: MovementEvent {
                action: Action::Transfer,
                from: Some(from),
                to: Some(to),
                amount,
            },
        }
        .publish(&env);
        Ok(())
    }

    /// Mint `amount` to `to` through the SAC (admin only).
    pub fn mint(env: Env, to: Address, amount: i128) -> Result<(), TokenEventsError> {
        Self::require_admin(&env)?;
        if amount <= 0 {
            return Err(TokenEventsError::BadAmount);
        }
        token::StellarAssetClient::new(&env, &Self::token(&env)?).mint(&to, &amount);
        Mint {
            movement: MovementEvent {
                action: Action::Mint,
                from: None,
                to: Some(to),
                amount,
            },
        }
        .publish(&env);
        Ok(())
    }

    /// Burn `amount` from `from` through the SAC.
    pub fn burn(env: Env, from: Address, amount: i128) -> Result<(), TokenEventsError> {
        from.require_auth();
        if amount <= 0 {
            return Err(TokenEventsError::BadAmount);
        }
        token::StellarAssetClient::new(&env, &Self::token(&env)?).burn(&from, &amount);
        Burn {
            movement: MovementEvent {
                action: Action::Burn,
                from: Some(from),
                to: None,
                amount,
            },
        }
        .publish(&env);
        Ok(())
    }

    /// Emit a struct/enum/vec/string/address event purely as a decoder fixture.
    pub fn emit_demo(env: Env, actor: Address, note: String) -> DemoEvent {
        let event = DemoEvent {
            actor: actor.clone(),
            action: Action::Mint,
            amounts: vec![&env, 1_i128, 2, 3, 5, 8],
            note,
        };
        Demo {
            event: event.clone(),
        }
        .publish(&env);
        event
    }

    /// Configured admin address.
    pub fn admin(env: Env) -> Result<Address, TokenEventsError> {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(TokenEventsError::NotInitialized)
    }

    /// Configured SAC token address.
    pub fn token(env: &Env) -> Result<Address, TokenEventsError> {
        env.storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(TokenEventsError::NotInitialized)
    }

    // -- helpers -----------------------------------------------------------

    fn require_admin(env: &Env) -> Result<(), TokenEventsError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(TokenEventsError::NotInitialized)?;
        admin.require_auth();
        Ok(())
    }

    fn bump(env: &Env) {
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
    }
}
