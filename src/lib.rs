#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Vec, symbol_short};

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct Delegation {
    pub sub_addresses: Vec<Address>,
    pub threshold: u32,
    pub expiry_ledger: u32,
    pub is_active: bool,
}

#[contracttype]
pub enum DataKey {
    Delegation(Address),
}

#[contract]
pub struct AuthDelegatorContract;

#[contractimpl]
impl AuthDelegatorContract {
    pub fn create_delegation(
        env: Env,
        master: Address,
        sub_addresses: Vec<Address>,
        threshold: u32,
        expiry_ledger: u32,
    ) {
        master.require_auth();

        assert!(sub_addresses.len() <= 5, "max 5 sub-addresses allowed");
        assert!(threshold >= 1, "threshold must be at least 1");
        assert!(
            threshold <= sub_addresses.len() as u32,
            "threshold cannot exceed sub-address count"
        );

        let key = DataKey::Delegation(master.clone());
        assert!(
            !env.storage().persistent().has(&key),
            "delegation already exists for this master"
        );

        let delegation = Delegation {
            sub_addresses: sub_addresses.clone(),
            threshold,
            expiry_ledger,
            is_active: true,
        };

        env.storage().persistent().set(&key, &delegation);

        env.events().publish((
            symbol_short!("delegate"),
            master,
        ), sub_addresses);
    }

    pub fn update_delegation(
        env: Env,
        master: Address,
        sub_addresses: Vec<Address>,
        threshold: u32,
        expiry_ledger: u32,
    ) {
        master.require_auth();

        assert!(sub_addresses.len() <= 5, "max 5 sub-addresses allowed");
        assert!(threshold >= 1, "threshold must be at least 1");
        assert!(
            threshold <= sub_addresses.len() as u32,
            "threshold cannot exceed sub-address count"
        );

        let key = DataKey::Delegation(master.clone());
        let mut delegation = env
            .storage()
            .persistent()
            .get::<DataKey, Delegation>(&key)
            .expect("delegation not found");

        delegation.sub_addresses = sub_addresses.clone();
        delegation.threshold = threshold;
        delegation.expiry_ledger = expiry_ledger;

        env.storage().persistent().set(&key, &delegation);

        env.events().publish((
            symbol_short!("delegate"),
            master,
        ), sub_addresses);
    }

    pub fn revoke_delegation(env: Env, master: Address) {
        master.require_auth();

        let key = DataKey::Delegation(master.clone());
        let mut delegation = env
            .storage()
            .persistent()
            .get::<DataKey, Delegation>(&key)
            .expect("delegation not found");

        delegation.is_active = false;
        env.storage().persistent().set(&key, &delegation);

        env.events().publish((
            symbol_short!("revoke"),
            master,
        ), ());
    }

    pub fn verify_delegation(
        env: Env,
        master: Address,
        sub_address: Address,
        current_ledger: u32,
    ) -> bool {
        let key = DataKey::Delegation(master);
        let delegation = match env.storage().persistent().get::<DataKey, Delegation>(&key) {
            Some(d) => d,
            None => return false,
        };

        if !delegation.is_active {
            return false;
        }

        if current_ledger > delegation.expiry_ledger {
            return false;
        }

        delegation
            .sub_addresses
            .iter()
            .any(|addr| addr == sub_address)
    }
}

#[cfg(test)]
mod test;
