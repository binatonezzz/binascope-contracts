use super::*;
use crate::error::RegistryError;
use soroban_sdk::{testutils::Address as _, token, Address, BytesN, Env, String};

fn setup() -> (Env, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(Registry, ());
    (env, contract_id)
}

fn s(env: &Env, v: &str) -> String {
    String::from_str(env, v)
}

fn h(env: &Env, b: u8) -> BytesN<32> {
    BytesN::from_array(env, &[b; 32])
}

fn register(client: &RegistryClient, env: &Env, owner: &Address, name: &str) -> u32 {
    client.register(
        owner,
        &Address::generate(env),
        &s(env, name),
        &s(env, "https://example.com/contract"),
        &h(env, 7),
    )
}

#[test]
fn initializes_and_exposes_admin_and_fee() {
    let (env, id) = setup();
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);

    client.initialize(&admin, &None, &0);

    assert_eq!(client.admin(), admin);
    assert_eq!(client.count(), 0);
    let (token, amount) = client.fee();
    assert!(token.is_none());
    assert_eq!(amount, 0);
}

#[test]
fn rejects_double_initialize() {
    let (env, id) = setup();
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);

    client.initialize(&admin, &None, &0);
    let res = client.try_initialize(&admin, &None, &0);

    assert!(matches!(res, Err(Ok(RegistryError::AlreadyInitialized))));
}

#[test]
fn register_requires_owner_auth() {
    let env = Env::default();
    let id = env.register(Registry, ());
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);
    let owner = Address::generate(&env);

    env.mock_all_auths();
    client.initialize(&admin, &None, &0);
    // Drop the recorded/mocked authorizations: the next call must fail.
    env.set_auths(&[]);

    let res = client.try_register(
        &owner,
        &Address::generate(&env),
        &s(&env, "NoAuth"),
        &s(&env, "u"),
        &h(&env, 1),
    );
    assert!(res.is_err());
}

#[test]
fn register_assigns_incrementing_ids_and_stores_entry() {
    let (env, id) = setup();
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);
    let owner = Address::generate(&env);
    client.initialize(&admin, &None, &0);

    let first = register(&client, &env, &owner, "Counter");
    let second = register(&client, &env, &owner, "Token");

    assert_eq!(first, 0);
    assert_eq!(second, 1);
    assert_eq!(client.count(), 2);

    let entry = client.get(&first);
    assert_eq!(entry.id, 0);
    assert_eq!(entry.owner, owner);
    assert_eq!(entry.name, s(&env, "Counter"));
    assert!(entry.active);
}

#[test]
fn register_validates_metadata() {
    let (env, id) = setup();
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);
    let owner = Address::generate(&env);
    client.initialize(&admin, &None, &0);

    let empty = client.try_register(
        &owner,
        &Address::generate(&env),
        &s(&env, ""),
        &s(&env, "u"),
        &h(&env, 1),
    );
    assert!(matches!(empty, Err(Ok(RegistryError::EmptyName))));

    let long_name = "x".repeat((MAX_NAME_LEN + 1) as usize);
    let too_long = client.try_register(
        &owner,
        &Address::generate(&env),
        &s(&env, &long_name),
        &s(&env, "u"),
        &h(&env, 1),
    );
    assert!(matches!(too_long, Err(Ok(RegistryError::NameTooLong))));

    let long_url = "y".repeat((MAX_URL_LEN + 1) as usize);
    let bad_url = client.try_register(
        &owner,
        &Address::generate(&env),
        &s(&env, "Ok"),
        &s(&env, &long_url),
        &h(&env, 1),
    );
    assert!(matches!(bad_url, Err(Ok(RegistryError::UriTooLong))));
}

#[test]
fn get_missing_id_returns_not_found() {
    let (env, id) = setup();
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);
    client.initialize(&admin, &None, &0);

    let res = client.try_get(&42);
    assert!(matches!(res, Err(Ok(RegistryError::NotFound))));
}

#[test]
fn update_by_owner_persists_changes() {
    let (env, id) = setup();
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);
    let owner = Address::generate(&env);
    client.initialize(&admin, &None, &0);
    let entry_id = register(&client, &env, &owner, "Old");

    client.update(
        &owner,
        &entry_id,
        &s(&env, "New"),
        &s(&env, "https://new"),
        &h(&env, 9),
    );

    let entry = client.get(&entry_id);
    assert_eq!(entry.name, s(&env, "New"));
    assert_eq!(entry.source_url, s(&env, "https://new"));
    assert_eq!(entry.wasm_hash, h(&env, 9));
}

#[test]
fn update_by_non_owner_is_rejected() {
    let (env, id) = setup();
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);
    let owner = Address::generate(&env);
    let stranger = Address::generate(&env);
    client.initialize(&admin, &None, &0);
    let entry_id = register(&client, &env, &owner, "Owned");

    let res = client.try_update(
        &stranger,
        &entry_id,
        &s(&env, "X"),
        &s(&env, "u"),
        &h(&env, 2),
    );
    assert!(matches!(res, Err(Ok(RegistryError::NotOwner))));
}

#[test]
fn transfer_ownership_moves_entry() {
    let (env, id) = setup();
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);
    let owner = Address::generate(&env);
    let new_owner = Address::generate(&env);
    client.initialize(&admin, &None, &0);
    let entry_id = register(&client, &env, &owner, "Movable");

    client.transfer_ownership(&owner, &entry_id, &new_owner);
    assert_eq!(client.get(&entry_id).owner, new_owner);

    // Now the *old* owner can no longer update.
    let res = client.try_update(&owner, &entry_id, &s(&env, "X"), &s(&env, "u"), &h(&env, 2));
    assert!(matches!(res, Err(Ok(RegistryError::NotOwner))));
}

#[test]
fn transfer_to_same_owner_is_rejected() {
    let (env, id) = setup();
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);
    let owner = Address::generate(&env);
    client.initialize(&admin, &None, &0);
    let entry_id = register(&client, &env, &owner, "Same");

    let res = client.try_transfer_ownership(&owner, &entry_id, &owner);
    assert!(matches!(res, Err(Ok(RegistryError::SameOwner))));
}

#[test]
fn set_active_toggles_indexing_flag() {
    let (env, id) = setup();
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);
    let owner = Address::generate(&env);
    client.initialize(&admin, &None, &0);
    let entry_id = register(&client, &env, &owner, "Toggle");

    client.set_active(&owner, &entry_id, &false);
    assert!(!client.get(&entry_id).active);

    client.set_active(&owner, &entry_id, &true);
    assert!(client.get(&entry_id).active);
}

#[test]
fn list_paginates_in_id_order() {
    let (env, id) = setup();
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);
    let owner = Address::generate(&env);
    client.initialize(&admin, &None, &0);

    for i in 0..5 {
        client.register(
            &owner,
            &Address::generate(&env),
            &s(&env, "C"),
            &s(&env, "u"),
            &h(&env, i as u8),
        );
    }

    let page = client.list(&1, &2);
    assert_eq!(page.len(), 2);
    assert_eq!(page.get(0).unwrap().id, 1);
    assert_eq!(page.get(1).unwrap().id, 2);

    let tail = client.list(&4, &10);
    assert_eq!(tail.len(), 1);
    assert_eq!(tail.get(0).unwrap().id, 4);
}

#[test]
fn set_fee_allows_only_admin() {
    let (env, id) = setup();
    let client = RegistryClient::new(&env, &id);
    let admin = Address::generate(&env);
    let other = Address::generate(&env);
    client.initialize(&admin, &None, &0);

    let res = client.try_set_fee(&other, &None, &50);
    assert!(matches!(res, Err(Ok(RegistryError::Unauthorized))));

    let neg = client.try_set_fee(&admin, &None, &-1);
    assert!(matches!(neg, Err(Ok(RegistryError::InvalidFee))));

    client.set_fee(&admin, &None, &50);
    assert_eq!(client.fee().1, 50);
}

/// Multi-step scenario: initialize with a SAC fee, mint tokens, register (fee
/// is collected through the SAC), update metadata, then transfer ownership.
#[test]
fn scenario_fee_register_update_transfer() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(Registry, ());
    let client = RegistryClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let owner = Address::generate(&env);
    let buyer = Address::generate(&env);

    // 1. Deploy a SAC and give the owner some balance.
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token_id = sac.address();
    token::StellarAssetClient::new(&env, &token_id).mint(&owner, &1_000);

    // 2. Initialize the registry with a 100-unit registration fee.
    client.initialize(&admin, &Some(token_id.clone()), &100);

    // 3. Register: the fee must move owner -> admin via the SAC.
    let entry_id = register(&client, &env, &owner, "PayToPlay");
    let token_client = token::TokenClient::new(&env, &token_id);
    assert_eq!(token_client.balance(&owner), 900);
    assert_eq!(token_client.balance(&admin), 100);

    // 4. Update metadata and transfer ownership to `buyer`.
    client.update(
        &owner,
        &entry_id,
        &s(&env, "PayToPlay v2"),
        &s(&env, "u2"),
        &h(&env, 3),
    );
    client.transfer_ownership(&owner, &entry_id, &buyer);

    let entry = client.get(&entry_id);
    assert_eq!(entry.owner, buyer);
    assert_eq!(entry.name, s(&env, "PayToPlay v2"));
    assert_eq!(client.count(), 1);
}
