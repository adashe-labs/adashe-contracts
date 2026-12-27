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
    InvalidPeriod = 10,
    DeadlinePassed = 11,
    TooEarly = 12,
    AllPaid = 13,
    NothingToRefund = 14,
}

#[contracttype]
pub enum DataKey {
    Token,
    Amount,
    MaxMembers,
    Members,
    Paid,
    Round,
    Period,
    Deadline,
}

#[contract]
pub struct Adashe;

#[contractimpl]
impl Adashe {
    pub fn __constructor(
        env: Env,
        token: Address,
        amount: i128,
        max_members: u32,
        period: u64,
    ) {
        if !(2..=20).contains(&max_members) {
            panic_with_error!(&env, Error::InvalidSize);
        }
        if amount <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }
        if period == 0 {
            panic_with_error!(&env, Error::InvalidPeriod);
        }
        let store = env.storage().instance();
        store.set(&DataKey::Token, &token);
        store.set(&DataKey::Amount, &amount);
        store.set(&DataKey::MaxMembers, &max_members);
        store.set(&DataKey::Period, &period);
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
        if members.len() == max {
            Self::start_round(&env);
        }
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
        if env.ledger().timestamp() > Self::deadline(env.clone()) {
            return Err(Error::DeadlinePassed);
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
        Self::start_round(&env);

        let token: Address = store.get(&DataKey::Token).unwrap();
        let amount: i128 = store.get(&DataKey::Amount).unwrap();
        token::Client::new(&env, &token).transfer(
            &env.current_contract_address(),
            &winner,
            &(amount * max as i128),
        );
        Ok(())
    }

    pub fn refund(env: Env, member: Address) -> Result<(), Error> {
        member.require_auth();
        let store = env.storage().instance();
        let max: u32 = store.get(&DataKey::MaxMembers).unwrap();
        if Self::members(env.clone()).len() < max {
            return Err(Error::GroupNotFull);
        }
        if env.ledger().timestamp() <= Self::deadline(env.clone()) {
            return Err(Error::TooEarly);
        }
        let mut paid = Self::paid(env.clone());
        if paid.len() >= max {
            return Err(Error::AllPaid);
        }
        let Some(index) = paid.first_index_of(&member) else {
            return Err(Error::NothingToRefund);
        };
        paid.remove(index);
        store.set(&DataKey::Paid, &paid);

        let token: Address = store.get(&DataKey::Token).unwrap();
        let amount: i128 = store.get(&DataKey::Amount).unwrap();
        token::Client::new(&env, &token)
            .transfer(&env.current_contract_address(), &member, &amount);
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

    pub fn deadline(env: Env) -> u64 {
        env.storage().instance().get(&DataKey::Deadline).unwrap_or(0)
    }

    fn start_round(env: &Env) {
        let store = env.storage().instance();
        let period: u64 = store.get(&DataKey::Period).unwrap();
        let deadline = env.ledger().timestamp().saturating_add(period);
        store.set(&DataKey::Deadline, &deadline);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, Ledger as _};

    fn setup(env: &Env) -> (AdasheClient<'_>, token::Client<'_>, Address, Address) {
        env.mock_all_auths();
        let token = env
            .register_stellar_asset_contract_v2(Address::generate(env))
            .address();
        let mint = token::StellarAssetClient::new(env, &token);
        let id = env.register(Adashe, (token.clone(), 100i128, 2u32, 1000u64));
        let a = Address::generate(env);
        let b = Address::generate(env);
        mint.mint(&a, &200);
        mint.mint(&b, &200);
        (AdasheClient::new(env, &id), token::Client::new(env, &token), a, b)
    }

    #[test]
    fn full_cycle() {
        let env = Env::default();
        let (client, coin, a, b) = setup(&env);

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

    #[test]
    fn refund_after_deadline() {
        let env = Env::default();
        let (client, coin, a, b) = setup(&env);
        client.join(&a);
        client.join(&b);
        client.contribute(&a);

        env.ledger().set_timestamp(1000);
        assert_eq!(client.try_refund(&a), Err(Ok(Error::TooEarly)));

        env.ledger().set_timestamp(1001);
        assert_eq!(client.try_contribute(&b), Err(Ok(Error::DeadlinePassed)));
        assert_eq!(client.try_refund(&b), Err(Ok(Error::NothingToRefund)));
        client.refund(&a);
        assert_eq!(coin.balance(&a), 200);
        assert_eq!(client.try_refund(&a), Err(Ok(Error::NothingToRefund)));
    }

    #[test]
    fn no_refund_when_all_paid() {
        let env = Env::default();
        let (client, _, a, b) = setup(&env);
        client.join(&a);
        client.join(&b);
        client.contribute(&a);
        client.contribute(&b);

        env.ledger().set_timestamp(1001);
        assert_eq!(client.try_refund(&a), Err(Ok(Error::AllPaid)));
        client.payout();
    }
}
