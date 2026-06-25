use anchor_lang::prelude::*;

declare_id!("So1qora11111111111111111111111111111111111");

pub mod state;
pub mod deposit;
pub mod token;
pub mod staking;

use deposit::*;
use token::*;
use staking::*;

#[program]
pub mod solqora {
    use super::*;

    /// Initialize the protocol state
    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16) -> Result<()> {
        let state = &mut ctx.accounts.state;
        state.authority = ctx.accounts.authority.key();
        state.fee_bps = fee_bps;
        state.paused = false;
        Ok(())
    }

    /// Deposit USDC to get Solqora credits
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        deposit::handler(ctx, amount)
    }

    /// Mint $QORA tokens
    pub fn mint_token(ctx: Context<MintToken>, amount: u64) -> Result<()> {
        token::mint(ctx, amount)
    }

    /// Stake $QORA for API credits
    pub fn stake(ctx: Context<Stake>, amount: u64) -> Result<()> {
        staking::stake(ctx, amount)
    }

    /// Unstake $QORA
    pub fn unstake(ctx: Context<Unstake>, amount: u64) -> Result<()> {
        staking::unstake(ctx, amount)
    }
}
