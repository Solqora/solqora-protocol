use anchor_lang::prelude::*;
use crate::state::*;

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        mut,
        seeds = [b"user", user.key().as_ref()],
        bump
    )]
    pub user_balance: Account<'info, UserBalance>,
    
    #[account(mut)]
    pub staking_pool: Account<'info, StakingPool>,
}

pub fn stake(ctx: Context<Stake>, amount: u64) -> Result<()> {
    let balance = &mut ctx.accounts.user_balance;
    balance.stake_amount = balance.stake_amount.checked_add(amount).unwrap();
    
    let pool = &mut ctx.accounts.staking_pool;
    pool.total_staked = pool.total_staked.checked_add(amount).unwrap();
    
    // Update discount tier based on staked amount
    balance.discount_tier = match balance.stake_amount {
        a if a >= 100_000_000_000 => 5, // 100k tokens → 12% discount
        a if a >= 50_000_000_000  => 4, // 50k  → 10%
        a if a >= 10_000_000_000  => 3, // 10k  → 7%
        a if a >= 1_000_000_000   => 2, // 1k   → 5%
        a if a >= 100_000_000     => 1, // 100  → 3%
        _ => 0,
    };
    
    Ok(())
}

#[derive(Accounts)]
pub struct Unstake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        mut,
        seeds = [b"user", user.key().as_ref()],
        bump
    )]
    pub user_balance: Account<'info, UserBalance>,
    
    #[account(mut)]
    pub staking_pool: Account<'info, StakingPool>,
}

pub fn unstake(ctx: Context<Unstake>, amount: u64) -> Result<()> {
    let balance = &mut ctx.accounts.user_balance;
    balance.stake_amount = balance.stake_amount.checked_sub(amount).unwrap();
    
    let pool = &mut ctx.accounts.staking_pool;
    pool.total_staked = pool.total_staked.checked_sub(amount).unwrap();
    
    Ok(())
}
