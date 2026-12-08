use super::*;
use soroban_sdk::{testutils::Address as _, token, Address, Env, String};

fn s(env: &Env, v: &str) -> String {
    String::from_str(env, v)
}

/// Registers the token-events contract, creates a SAC whose admin is the
/// contract itself, and returns the wiring needed by the tests.
fn setup() -> (Env, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let te_id = env.register(TokenEvents, ());
    let admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(te_id.clone());
    let token_id = sac.address();
    (env, te_id, admin, token_id)
}

#[test]
fn initialize_sets_admin_and_token() {
    let (env, te_id, admin, token_id) = setup();
    let client = TokenEventsClient::new(&env, &te_id);

    client.initialize(&admin, &token_id);
    assert_eq!(client.admin(), admin);
    assert_eq!(client.token(), token_id);

    let res = client.try_initialize(&admin, &token_id);
    assert!(matches!(res, Err(Ok(TokenEventsError::AlreadyInitialized))));
}

#[test]
fn mint_transfer_burn_move_sac_balances() {
    let (env, te_id, admin, token_id) = setup();
    let client = TokenEventsClient::new(&env, &te_id);
    let user = Address::generate(&env);
    let other = Address::generate(&env);
    let token_client = token::TokenClient::new(&env, &token_id);

    client.initialize(&admin, &token_id);

    client.mint(&user, &1_000);
    assert_eq!(token_client.balance(&user), 1_000);

    client.transfer(&user, &other, &400);
    assert_eq!(token_client.balance(&user), 600);
    assert_eq!(token_client.balance(&other), 400);

    client.burn(&user, &100);
    assert_eq!(token_client.balance(&user), 500);
}

#[test]
fn transfer_rejects_non_positive_amount() {
    let (env, te_id, admin, token_id) = setup();
    let client = TokenEventsClient::new(&env, &te_id);
    let user = Address::generate(&env);
    client.initialize(&admin, &token_id);

    let res = client.try_transfer(&user, &Address::generate(&env), &0);
    assert!(matches!(res, Err(Ok(TokenEventsError::BadAmount))));
}

#[test]
fn mint_before_initialize_is_rejected() {
    let (env, te_id, _admin, _token_id) = setup();
    let client = TokenEventsClient::new(&env, &te_id);
    let user = Address::generate(&env);

    let res = client.try_mint(&user, &10);
    assert!(matches!(res, Err(Ok(TokenEventsError::NotInitialized))));
}

#[test]
fn emit_demo_returns_rich_payload() {
    let (env, te_id, admin, token_id) = setup();
    let client = TokenEventsClient::new(&env, &te_id);
    let actor = Address::generate(&env);
    client.initialize(&admin, &token_id);

    let event = client.emit_demo(&actor, &s(&env, "drips"));
    assert_eq!(event.actor, actor);
    assert_eq!(event.action, Action::Mint);
    assert_eq!(event.note, s(&env, "drips"));
    assert_eq!(event.amounts.len(), 5);
    assert_eq!(event.amounts.get(0).unwrap(), 1);
    assert_eq!(event.amounts.get(4).unwrap(), 8);
}
