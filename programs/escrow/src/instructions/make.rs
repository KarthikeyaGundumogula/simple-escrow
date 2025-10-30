use anchor_lang::{
    prelude::*
};
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface,TransferChecked,transfer_checked},
};

use crate::state::Escrow;

#[derive(Accounts)]
#[instruction(seed:u64)]
pub struct Make<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,
    #[account(mint::token_program = token_program)]
    pub mint_a: InterfaceAccount<'info, Mint>,
    pub mint_b: InterfaceAccount<'info, Mint>,
    #[account(
      mut,
      associated_token::mint = mint_a,
      associated_token::authority = maker,
      associated_token::token_program = token_program,
    )]
    pub maker_ata_a: InterfaceAccount<'info, TokenAccount>,
    #[account(
      init,
      payer = maker,
      seeds = [b"escrow",maker.key().as_ref(),seed.to_le_bytes().as_ref()],
      space = Escrow::INIT_SPACE + 8,
      bump
    )]
    pub escrow: Account<'info, Escrow>,
    #[account(
      init,
      payer = maker,
      associated_token::mint = mint_a,
      associated_token::authority = escrow,
      associated_token::token_program = token_program,
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> Make<'info> {
    pub fn init_escrow(&mut self, seed: u64, amount: u64, bumps: &MakeBumps) -> Result<()> {
        self.escrow.set_inner(Escrow {
            seed,
            maker: self.maker.key(),
            mint_a: self.mint_a.key(),
            mint_b: self.mint_b.key(),
            amount,
            bump: bumps.escrow,
        });
        Ok(())
    }

    pub fn deposit(&mut self, deposit_amount: u64) -> Result<()> {
        // let cpi_accounts = Transfer {
        //     from: self.maker.to_account_info(),
        //     to: self.vault.to_account_info(),
        // };
        // let cpi_program = self.system_program.to_account_info();
        // let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        // transfer(cpi_ctx,deposit_amount)

        let transfer_accounts = TransferChecked{
          from: self.maker_ata_a.to_account_info(),
          mint:self.mint_a.to_account_info(),
          to:self.vault.to_account_info(),
          authority: self.maker.to_account_info(),
        };

        let transfer_program = self.token_program.to_account_info();
        let transfer_ctx = CpiContext::new(transfer_program, transfer_accounts);
        transfer_checked(transfer_ctx, deposit_amount, self.mint_a.decimals)
        
    }
}
