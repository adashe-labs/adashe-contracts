#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype,
    panic_with_error, Address, Env, Vec,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    InvalidSize = 1,
    AlreadyJoined = 2,
    GroupFull = 3,
}

#[contracttype]
pub enum DataKey {
    MaxMembers,
    Members,
}

#[contract]
pub struct Adashe;

#[contractimpl]
impl Adashe {
    pub fn __constructor(env: Env, max_members: u32) {
        if !(2..=20).contains(&max_members) {
            panic_with_error!(&env, Error::InvalidSize);
        }
        env.storage().instance().set(&DataKey::MaxMembers, &max_members);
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

    pub fn members(env: Env) -> Vec<Address> {
        env.storage()
            .instance()
            .get(&DataKey::Members)
            .unwrap_or(Vec::new(&env))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn join_rules() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register(Adashe, (2u32,));
        let client = AdasheClient::new(&env, &id);
        let a = Address::generate(&env);

        client.join(&a);
        assert_eq!(client.try_join(&a), Err(Ok(Error::AlreadyJoined)));
        client.join(&Address::generate(&env));
        assert_eq!(
            client.try_join(&Address::generate(&env)),
            Err(Ok(Error::GroupFull))
        );
    }
}
