#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype,
    panic_with_error, token, Address, Env, Vec,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    InvalidSize = 1,
    AlreadyJoined = 2,
    GroupFull = 3,
    InvalidAmount = 4,
    GroupNotFull = 5,
    NotMember = 6,
    AlreadyPaid = 7,
    NotAllPaid = 8,
    Finished = 9,
}

#[contracttype]
pub enum DataKey {
    Token,
    Amount,
    MaxMembers,
    Members,
    Paid,
    Round,
}

#[contract]
pub struct Adashe;

#[contractimpl]
impl Adashe {
    pub fn __constructor(env: Env, token: Address, amount: i128, max_members: u32) {
        if !(2..=20).contains(&max_members) {
            panic_with_error!(&env, Error::InvalidSize);
        }
        if amount <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        let store = env.storage().instance();
        store.set(&DataKey::Token, &token);
        store.set(&DataKey::Amount, &amount);
        store.set(&DataKey::MaxMembers, &max_members);
    }

    pub fn join(env: Env, member: Address) -> Result<(), Error> {
        member.require_auth();
        let max: u32 = env.storage().instance().get(&DataKey::MaxMembers).unwrap();
        let mut members = Self::members(env.clone());
        if members.contains(&member) {
            return Err(Error::AlreadyJoined);
        }
        if members.len() >= max {
            return Err(Error::GroupFull);
        }
        members.push_back(member);
        env.storage().instance().set(&DataKey::Members, &members);
        Ok(())
    }

    pub fn contribute(env: Env, member: Address) -> Result<(), Error> {
        member.require_auth();
        let store = env.storage().instance();
        let members = Self::members(env.clone());
        let max: u32 = store.get(&DataKey::MaxMembers).unwrap();
        if members.len() < max {
            return Err(Error::GroupNotFull);
        }
        if Self::round(env.clone()) >= max {
            return Err(Error::Finished);
        }
        if !members.contains(&member) {
            return Err(Error::NotMember);
        }
        let mut paid = Self::paid(env.clone());
        if paid.contains(&member) {
            return Err(Error::AlreadyPaid);
        }
        paid.push_back(member.clone());
        store.set(&DataKey::Paid, &paid);

        let token: Address = store.get(&DataKey::Token).unwrap();
        let amount: i128 = store.get(&DataKey::Amount).unwrap();
        token::Client::new(&env, &token)
            .transfer(&member, &env.current_contract_address(), &amount);
        Ok(())
    }

    pub fn payout(env: Env) -> Result<(), Error> {
        let store = env.storage().instance();
        let members = Self::members(env.clone());
        let round = Self::round(env.clone());
        let max: u32 = store.get(&DataKey::MaxMembers).unwrap();
        if round >= max {
            return Err(Error::Finished);
        }
        if members.len() < max || Self::paid(env.clone()).len() < max {
            return Err(Error::NotAllPaid);
        }
        let winner = members.get(round).unwrap();
        store.set(&DataKey::Round, &(round + 1));
        store.set(&DataKey::Paid, &Vec::<Address>::new(&env));

        let token: Address = store.get(&DataKey::Token).unwrap();
        let amount: i128 = store.get(&DataKey::Amount).unwrap();
        token::Client::new(&env, &token).transfer(
            &env.current_contract_address(),
            &winner,
            &(amount * max as i128),
        );
        Ok(())
    }

    pub fn members(env: Env) -> Vec<Address> {
        env.storage()
            .instance()
            .get(&DataKey::Members)
            .unwrap_or(Vec::new(&env))
    }

    pub fn paid(env: Env) -> Vec<Address> {
        env.storage()
            .instance()
            .get(&DataKey::Paid)
            .unwrap_or(Vec::new(&env))
    }

    pub fn round(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::Round).unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn full_cycle() {
        let env = Env::default();
        env.mock_all_auths();
        let token = env
            .register_stellar_asset_contract_v2(Address::generate(&env))
            .address();
        let mint = token::StellarAssetClient::new(&env, &token);
        let coin = token::Client::new(&env, &token);
        let id = env.register(Adashe, (token.clone(), 100i128, 2u32));
        let client = AdasheClient::new(&env, &id);

        let a = Address::generate(&env);
        let b = Address::generate(&env);
        mint.mint(&a, &200);
        mint.mint(&b, &200);

        client.join(&a);
        assert_eq!(client.try_contribute(&a), Err(Ok(Error::GroupNotFull)));
        client.join(&b);

        client.contribute(&a);
        assert_eq!(client.try_contribute(&a), Err(Ok(Error::AlreadyPaid)));
        assert_eq!(client.try_payout(), Err(Ok(Error::NotAllPaid)));
        client.contribute(&b);
        client.payout();
        assert_eq!(coin.balance(&a), 300);

        client.contribute(&a);
        client.contribute(&b);
        client.payout();
        assert_eq!(coin.balance(&a), 200);
        assert_eq!(coin.balance(&b), 200);
        assert_eq!(client.try_payout(), Err(Ok(Error::Finished)));
    }
}
