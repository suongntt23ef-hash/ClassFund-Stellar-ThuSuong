#![no_std]

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, String};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    InvalidTarget = 3,
    InvalidAmount = 4,
    FundClosed = 5,
    Unauthorized = 6,
    Overflow = 7,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FundState {
    pub admin: Address,
    pub name: String,
    pub target: i128,
    pub total_raised: i128,
    pub is_closed: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Fund,
    Contribution(Address),
}

#[contract]
pub struct ClassFundContract;

#[contractimpl]
impl ClassFundContract {
    pub fn init(env: Env, admin: Address, name: String, target: i128) -> Result<(), Error> {
        admin.require_auth();

        let storage = env.storage().instance();
        if storage.has(&DataKey::Fund) {
            return Err(Error::AlreadyInitialized);
        }

        if target <= 0 {
            return Err(Error::InvalidTarget);
        }

        let state = FundState {
            admin,
            name,
            target,
            total_raised: 0,
            is_closed: false,
        };

        storage.set(&DataKey::Fund, &state);
        Ok(())
    }

    pub fn contribute(env: Env, contributor: Address, amount: i128) -> Result<i128, Error> {
        contributor.require_auth();

        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        let storage = env.storage().instance();
        let mut state: FundState = storage.get(&DataKey::Fund).ok_or(Error::NotInitialized)?;

        if state.is_closed {
            return Err(Error::FundClosed);
        }

        let contrib_key = DataKey::Contribution(contributor);
        let current_contrib: i128 = storage.get(&contrib_key).unwrap_or(0);
        let new_contrib = current_contrib.checked_add(amount).ok_or(Error::Overflow)?;
        let new_total = state.total_raised.checked_add(amount).ok_or(Error::Overflow)?;

        state.total_raised = new_total;
        storage.set(&contrib_key, &new_contrib);
        storage.set(&DataKey::Fund, &state);

        Ok(new_contrib)
    }

    pub fn close(env: Env, caller: Address) -> Result<(), Error> {
        caller.require_auth();

        let storage = env.storage().instance();
        let mut state: FundState = storage.get(&DataKey::Fund).ok_or(Error::NotInitialized)?;

        if caller != state.admin {
            return Err(Error::Unauthorized);
        }

        if state.is_closed {
            return Err(Error::FundClosed);
        }

        state.is_closed = true;
        storage.set(&DataKey::Fund, &state);

        Ok(())
    }

    pub fn get_fund_summary(env: Env) -> Result<FundState, Error> {
        env.storage()
            .instance()
            .get(&DataKey::Fund)
            .ok_or(Error::NotInitialized)
    }

    pub fn get_total_raised(env: Env) -> i128 {
        env.storage()
            .instance()
            .get::<DataKey, FundState>(&DataKey::Fund)
            .map(|state| state.total_raised)
            .unwrap_or(0)
    }

    pub fn get_contribution(env: Env, contributor: Address) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::Contribution(contributor))
            .unwrap_or(0)
    }

    pub fn is_closed(env: Env) -> bool {
        env.storage()
            .instance()
            .get::<DataKey, FundState>(&DataKey::Fund)
            .map(|state| state.is_closed)
            .unwrap_or(false)
    }

    pub fn get_target(env: Env) -> i128 {
        env.storage()
            .instance()
            .get::<DataKey, FundState>(&DataKey::Fund)
            .map(|state| state.target)
            .unwrap_or(0)
    }
}