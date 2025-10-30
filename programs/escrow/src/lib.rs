#![allow(unexpected_cfgs, deprecated)] // update for the mac not usefull here
use anchor_lang::prelude::*;

pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("GLQcn5BSmjP4JMA48bJjhF6kx1bavzyUCe7Nzx1CgP6y");

#[program]
pub mod escrow {
    use crate::instructions::make::Make;

    use super::*;

    pub fn initialize(
        ctx: Context<Make>,
        seed: u64,
        receiving_amount: u64,
        deposit_amount: u64,
    ) -> Result<()> {
        ctx.accounts
            .init_escrow(seed, receiving_amount, &ctx.bumps)?;
        ctx.accounts.deposit(deposit_amount)
    }

    pub fn take(ctx: Context<Take>) -> Result<()> {
        ctx.accounts.deposit()?;
        ctx.accounts.withdraw_and_close_vault()
    }

    pub fn refund_and_close(ctx: Context<Refund>) -> Result<()> {
        ctx.accounts.refund_and_close()
    }
}

#[derive(Accounts)]
pub struct Initialize {}
