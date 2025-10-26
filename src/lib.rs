#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address};

#[derive(Clone)]
#[contracttype]
enum DataKey {
    Total(Address),
}

#[contract]
pub struct RewardManager;

#[contractimpl]
impl RewardManager {
    // REMOVE the require_auth so the server can write on behalf of players
    pub fn record(env: Env, player: Address, amount: i128) -> i128 {
        // player.require_auth();  // ← delete this line

        let key = DataKey::Total(player.clone());
        let mut total: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        total = total.saturating_add(amount);
        env.storage().persistent().set(&key, &total);

        let ttl = 30 * 24 * 60 * 60 / 5; // ~30d at 5s/ledger
        env.storage().persistent().extend_ttl(&key, ttl, ttl);

        total
    }

    pub fn get_total(env: Env, player: Address) -> i128 {
        let key = DataKey::Total(player);
        env.storage().persistent().get(&key).unwrap_or(0)
    }

    pub fn bump(env: Env, player: Address) {
        let key = DataKey::Total(player);
        let ttl = 30 * 24 * 60 * 60 / 5;
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }
}
