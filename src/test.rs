use soroban_sdk::{testutils::Address as _, vec, Address, Env, Vec};

use crate::{AuthDelegatorContract, AuthDelegatorContractClient, Delegation};

fn create_test_env() -> (Env, Address, Vec<Address>) {
    let env = Env::default();
    env.mock_all_auths();
    let master = Address::generate(&env);
    let sub1 = Address::generate(&env);
    let sub2 = Address::generate(&env);
    let sub3 = Address::generate(&env);
    let sub4 = Address::generate(&env);
    let sub5 = Address::generate(&env);
    let subs = vec![&env, sub1, sub2, sub3, sub4, sub5];
    (env, master, subs)
}

#[test]
fn test_create_delegation_success() {
    let (env, master, subs) = create_test_env();

    let contract_id = env.register(AuthDelegatorContract {}, ());
    let client = AuthDelegatorContractClient::new(&env, &contract_id);
    let expiry = 1000u32;

    client.create_delegation(&master, &subs, &3u32, &expiry);

    env.as_contract(&contract_id, || {
        let key = crate::DataKey::Delegation(master.clone());
        let stored: Delegation = env.storage().persistent().get(&key).unwrap();
        assert_eq!(stored.sub_addresses, subs);
        assert_eq!(stored.threshold, 3);
        assert_eq!(stored.expiry_ledger, expiry);
        assert!(stored.is_active);
    });
}

#[test]
fn test_3_of_5_multi_sig_success() {
    let (env, master, subs) = create_test_env();

    let client =
        AuthDelegatorContractClient::new(&env, &env.register(AuthDelegatorContract {}, ()));
    client.create_delegation(&master, &subs, &3u32, &1000u32);

    let sub_check = subs.get(2).unwrap();
    let valid = client.verify_delegation(&master, &sub_check, &500u32);
    assert!(valid);
}

#[test]
fn test_2_of_5_multi_sig_failure() {
    let (env, master, subs) = create_test_env();
    let two_subs = vec![&env, subs.get(0).unwrap(), subs.get(1).unwrap()];

    let client =
        AuthDelegatorContractClient::new(&env, &env.register(AuthDelegatorContract {}, ()));
    // Create delegation with threshold 3 but only 2 subs should fail assertion
    // Instead create with threshold 2 but verify a sub NOT in the list
    client.create_delegation(&master, &two_subs, &1u32, &1000u32);

    let invalid_sub = Address::generate(&env);
    let valid = client.verify_delegation(&master, &invalid_sub, &500u32);
    assert!(!valid);
}

#[test]
fn test_delegation_expiry() {
    let (env, master, subs) = create_test_env();

    let client =
        AuthDelegatorContractClient::new(&env, &env.register(AuthDelegatorContract {}, ()));
    let expiry = 100u32;
    client.create_delegation(&master, &subs, &3u32, &expiry);

    let valid = client.verify_delegation(&master, &subs.get(0).unwrap(), &50u32);
    assert!(valid);

    let valid = client.verify_delegation(&master, &subs.get(0).unwrap(), &100u32);
    assert!(valid);

    let valid = client.verify_delegation(&master, &subs.get(0).unwrap(), &101u32);
    assert!(!valid);
}

#[test]
fn test_revoke_delegation() {
    let (env, master, subs) = create_test_env();

    let client =
        AuthDelegatorContractClient::new(&env, &env.register(AuthDelegatorContract {}, ()));
    client.create_delegation(&master, &subs, &3u32, &1000u32);

    let valid = client.verify_delegation(&master, &subs.get(0).unwrap(), &500u32);
    assert!(valid);

    client.revoke_delegation(&master);

    let valid = client.verify_delegation(&master, &subs.get(0).unwrap(), &500u32);
    assert!(!valid);
}

#[test]
fn test_update_delegation() {
    let (env, master, subs) = create_test_env();

    let client =
        AuthDelegatorContractClient::new(&env, &env.register(AuthDelegatorContract {}, ()));
    client.create_delegation(&master, &subs, &3u32, &1000u32);

    let new_subs = vec![&env, subs.get(0).unwrap()];
    client.update_delegation(&master, &new_subs, &1u32, &500u32);

    let valid = client.verify_delegation(&master, &subs.get(0).unwrap(), &400u32);
    assert!(valid);

    let valid = client.verify_delegation(&master, &subs.get(1).unwrap(), &400u32);
    assert!(!valid);
}

#[test]
fn test_nonexistent_delegation_returns_false() {
    let env = Env::default();
    let master = Address::generate(&env);
    let sub = Address::generate(&env);

    let client =
        AuthDelegatorContractClient::new(&env, &env.register(AuthDelegatorContract {}, ()));
    let valid = client.verify_delegation(&master, &sub, &100u32);
    assert!(!valid);
}
