use anchor_lang::prelude::*;

#[account]
pub struct ProtocolState {
    pub authority: Pubkey,
    pub fee_bps: u16,
    pub paused: bool,
    pub total_deposits: u64,
    pub total_users: u64,
}

#[account]
pub struct UserBalance {
    pub owner: Pubkey,
    pub credits: u64,
    pub total_deposited: u64,
    pub stake_amount: u64,
    pub discount_tier: u8,
}

#[account]
pub struct StakingPool {
    pub total_staked: u64,
    pub reward_rate: u64,
    pub last_update: i64,
}
