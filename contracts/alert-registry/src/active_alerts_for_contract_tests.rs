//! Tests for `get_active_alerts_for_contract` — verifies that inactive alerts
//! are excluded from results (#394).

#![cfg(test)]

use soroban_sdk::{testutils::Address as _, vec, Address, Env, String};

use crate::{AlertRegistry, AlertRegistryClient};

const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn setup() -> (Env, AlertRegistryClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(AlertRegistry, ());
    (env.clone(), AlertRegistryClient::new(&env, &contract_id))
}

fn register(env: &Env, client: &AlertRegistryClient<'static>, owner: &Address, target: &Address, label: &str) -> u64 {
    client.register_alert(
        owner,
        target,
        &String::from_str(env, label),
        &String::from_str(env, HASH),
        &vec![env, String::from_str(env, "rule:transfer")],
        &None,
    )
}

/// An inactive alert must not appear in `get_active_alerts_for_contract` even
/// when other active alerts for the same contract do appear.
#[test]
fn excludes_inactive_alert_when_active_alerts_also_exist() {
    let (env, client) = setup();
    let owner = Address::generate(&env);
    let target = Address::generate(&env);

    let active_id = register(&env, &client, &owner, &target, "Active");
    let inactive_id = register(&env, &client, &owner, &target, "Inactive");

    // Deactivate the second alert via update_alert.
    client.update_alert(
        &owner,
        &inactive_id,
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &false,
    );

    // Both alerts exist in the full listing.
    let all = client.get_alerts_for_contract(&owner, &target);
    assert_eq!(all.len(), 2);

    // Only the active one is returned by get_active_alerts_for_contract.
    let active = client.get_active_alerts_for_contract(&owner, &target).unwrap();
    assert_eq!(active.len(), 1);
    assert_eq!(active.get(0).unwrap().label, String::from_str(&env, "Active"));

    // Confirm the excluded alert is the inactive one.
    let _ = active_id;
    assert!(!client.get_alert(&inactive_id).unwrap().active);
}

/// When every alert for a contract is inactive the result is an empty vec.
#[test]
fn returns_empty_when_all_alerts_are_inactive() {
    let (env, client) = setup();
    let owner = Address::generate(&env);
    let target = Address::generate(&env);

    let id1 = register(&env, &client, &owner, &target, "A");
    let id2 = register(&env, &client, &owner, &target, "B");

    client.update_alert(&owner, &id1, &vec![&env, String::from_str(&env, "rule:transfer")], &false);
    client.update_alert(&owner, &id2, &vec![&env, String::from_str(&env, "rule:transfer")], &false);

    let active = client.get_active_alerts_for_contract(&owner, &target).unwrap();
    assert_eq!(active.len(), 0);
}

/// When a contract has no registered alerts the result is an empty vec.
#[test]
fn returns_empty_for_unknown_contract() {
    let (env, client) = setup();
    let querier = Address::generate(&env);
    let target = Address::generate(&env);

    let active = client.get_active_alerts_for_contract(&querier, &target).unwrap();
    assert_eq!(active.len(), 0);
}

/// An alert deactivated via `set_alert_active(false)` is also excluded.
#[test]
fn excludes_alert_deactivated_via_set_alert_active() {
    let (env, client) = setup();
    let owner = Address::generate(&env);
    let target = Address::generate(&env);

    let id = register(&env, &client, &owner, &target, "Toggle");

    client.set_alert_active(&owner, &id, &false);

    let active = client.get_active_alerts_for_contract(&owner, &target).unwrap();
    assert_eq!(active.len(), 0);
}

/// Re-activating a previously deactivated alert makes it appear again.
#[test]
fn reactivated_alert_reappears() {
    let (env, client) = setup();
    let owner = Address::generate(&env);
    let target = Address::generate(&env);

    let id = register(&env, &client, &owner, &target, "Revive");
    client.set_alert_active(&owner, &id, &false);

    let before = client.get_active_alerts_for_contract(&owner, &target).unwrap();
    assert_eq!(before.len(), 0);

    client.set_alert_active(&owner, &id, &true);

    let after = client.get_active_alerts_for_contract(&owner, &target).unwrap();
    assert_eq!(after.len(), 1);
}
