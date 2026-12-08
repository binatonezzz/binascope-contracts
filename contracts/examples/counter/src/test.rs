use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

fn s(env: &Env, v: &str) -> String {
    String::from_str(env, v)
}

fn setup() -> (Env, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(Counter, ());
    (env, id)
}

#[test]
fn increment_starts_from_zero() {
    let (env, id) = setup();
    let client = CounterClient::new(&env, &id);

    assert_eq!(client.get(), 0);
    assert_eq!(client.increment(), 1);
    assert_eq!(client.increment(), 2);
    assert_eq!(client.get(), 2);
}

#[test]
fn increment_by_and_decrement_are_symmetric() {
    let (env, id) = setup();
    let client = CounterClient::new(&env, &id);

    assert_eq!(client.increment_by(&10), 10);
    assert_eq!(client.decrement(), 9);
    assert_eq!(client.increment_by(&-4), 5);
    assert_eq!(client.get(), 5);
}

#[test]
fn set_and_reset() {
    let (env, id) = setup();
    let client = CounterClient::new(&env, &id);

    client.set(&123);
    assert_eq!(client.get(), 123);
    client.reset();
    assert_eq!(client.get(), 0);
}

#[test]
fn increment_overflow_is_rejected() {
    let (env, id) = setup();
    let client = CounterClient::new(&env, &id);

    client.set(&i128::MAX);
    let res = client.try_increment();
    assert!(matches!(res, Err(Ok(CounterError::Overflow))));
}

#[test]
fn decrement_underflow_is_rejected() {
    let (env, id) = setup();
    let client = CounterClient::new(&env, &id);

    client.set(&i128::MIN);
    let res = client.try_decrement();
    assert!(matches!(res, Err(Ok(CounterError::Underflow))));
}

#[test]
fn label_roundtrip_and_length_limit() {
    let (env, id) = setup();
    let client = CounterClient::new(&env, &id);

    assert_eq!(client.get_label(), None);
    client.set_label(&s(&env, "hello"));
    assert_eq!(client.get_label(), Some(s(&env, "hello")));

    let too_long = "z".repeat((MAX_LABEL_LEN + 1) as usize);
    let res = client.try_set_label(&s(&env, &too_long));
    assert!(matches!(res, Err(Ok(CounterError::LabelTooLong))));
}
