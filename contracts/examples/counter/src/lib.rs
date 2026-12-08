#![no_std]
//! # SorobanScope Counter (example fixture)
//!
//! A deliberately small contract whose only job is to emit a variety of event
//! shapes so the SorobanScope indexer/decoder can be tested against them.
//! It emits: a `(i128, i128)` tuple, a bare `i128`, a `(i128, i128, i128)`
//! triple, unit data, and a `String`.
use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, Env, String,
};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Count,
    Label,
}

// -- events ----------------------------------------------------------------
//
// The counter deliberately publishes each event with a different data format
// (vec of values, a single value, an empty payload and a string) so the
// SorobanScope decoder is exercised against several shapes.

/// Two-value `(old, new)` payload encoded as a `Vec`.
#[contractevent(topics = ["counter", "increment"], data_format = "vec")]
pub struct Increment {
    pub old: i128,
    pub new: i128,
}

/// Three-value `(old, new, by)` payload encoded as a `Vec`.
#[contractevent(topics = ["counter", "incr_by"], data_format = "vec")]
pub struct IncrementBy {
    pub old: i128,
    pub new: i128,
    pub by: i128,
}

/// Two-value `(old, new)` payload encoded as a `Vec`.
#[contractevent(topics = ["counter", "decrement"], data_format = "vec")]
pub struct Decrement {
    pub old: i128,
    pub new: i128,
}

/// A bare `i128` payload encoded as a single value.
#[contractevent(topics = ["counter", "set"], data_format = "single-value")]
pub struct SetValue {
    pub number: i128,
}

/// An empty payload (encoded as an empty `Vec`).
#[contractevent(topics = ["counter", "reset"], data_format = "vec")]
pub struct Reset {}

/// A `String` payload encoded as a single value.
#[contractevent(topics = ["counter", "label"], data_format = "single-value")]
pub struct Label {
    pub label: String,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum CounterError {
    /// Adding would exceed `i128::MAX`.
    Overflow = 1,
    /// Subtracting would drop below `i128::MIN`.
    Underflow = 2,
    /// The supplied label is longer than [`MAX_LABEL_LEN`].
    LabelTooLong = 3,
}

const MAX_LABEL_LEN: u32 = 32;
const DAY_IN_LEDGERS: u32 = 17_280;
const INSTANCE_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
const INSTANCE_LIFETIME_THRESHOLD: u32 = INSTANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;

#[contract]
pub struct Counter;

#[contractimpl]
impl Counter {
    /// Increment the counter by one and return the new value.
    pub fn increment(env: Env) -> Result<i128, CounterError> {
        let old = Self::read_count(&env);
        let new = old.checked_add(1).ok_or(CounterError::Overflow)?;
        Self::write_count(&env, new);
        Increment { old, new }.publish(&env);
        Ok(new)
    }

    /// Increment the counter by an arbitrary (possibly negative) amount.
    pub fn increment_by(env: Env, by: i128) -> Result<i128, CounterError> {
        let old = Self::read_count(&env);
        let new = old.checked_add(by).ok_or(CounterError::Overflow)?;
        Self::write_count(&env, new);
        IncrementBy { old, new, by }.publish(&env);
        Ok(new)
    }

    /// Decrement the counter by one and return the new value.
    pub fn decrement(env: Env) -> Result<i128, CounterError> {
        let old = Self::read_count(&env);
        let new = old.checked_sub(1).ok_or(CounterError::Underflow)?;
        Self::write_count(&env, new);
        Decrement { old, new }.publish(&env);
        Ok(new)
    }

    /// Set the counter to an absolute value.
    pub fn set(env: Env, number: i128) -> Result<(), CounterError> {
        Self::write_count(&env, number);
        SetValue { number }.publish(&env);
        Ok(())
    }

    /// Reset the counter to zero.
    pub fn reset(env: Env) {
        Self::write_count(&env, 0);
        Reset {}.publish(&env);
    }

    /// Attach a human readable label (emits a `String` payload).
    pub fn set_label(env: Env, label: String) -> Result<(), CounterError> {
        if label.len() > MAX_LABEL_LEN {
            return Err(CounterError::LabelTooLong);
        }
        env.storage().instance().set(&DataKey::Label, &label);
        Self::bump(&env);
        Label { label }.publish(&env);
        Ok(())
    }

    /// Read the current counter value.
    pub fn get(env: Env) -> i128 {
        Self::read_count(&env)
    }

    /// Read the current label, if any.
    pub fn get_label(env: Env) -> Option<String> {
        env.storage().instance().get(&DataKey::Label)
    }

    // -- helpers -----------------------------------------------------------

    fn read_count(env: &Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::Count)
            .unwrap_or_default()
    }

    fn write_count(env: &Env, value: i128) {
        env.storage().instance().set(&DataKey::Count, &value);
        Self::bump(env);
    }

    fn bump(env: &Env) {
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
    }
}
