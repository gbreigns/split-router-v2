use crate::{
    constants::SPLIT_SEED,
    errors::SplitError,
    events::DustSwept,
    state::SplitConfig,
};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

#[derive(Accounts)]
pub struct SweepDust<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [
            SPLIT_SEED,
            authority.key().as_ref(),
            &split_config.id.to_le_bytes(),
        ],
        bump = split_config.bump,
        has_one = authority @ SplitError::Unauthorized,
    )]
    pub split_config: Account<'info, SplitConfig>,

    #[account(
        mut,
        associated_token::mint = split_config.mint,
        associated_token::authority = split_config,
    )]
    pub vault_ata: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = destination_ata.mint == split_config.mint @ SplitError::RecipientAtaMismatch
    )]
    pub destination_ata: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<SweepDust>) -> Result<()> {
    let dust = ctx.accounts.vault_ata.amount;
    require!(dust > 0, SplitError::VaultEmpty);

    let config = &ctx.accounts.split_config;
    let authority_key = config.authority;
    let id_bytes = config.id.to_le_bytes();
    let bump = config.bump;

    let signer_seeds: &[&[&[u8]]] = &[&[
        SPLIT_SEED,
        authority_key.as_ref(),
        &id_bytes,
        &[bump],
    ]];

    let cpi_accounts = Transfer {
        from: ctx.accounts.vault_ata.to_account_info(),
        to: ctx.accounts.destination_ata.to_account_info(),
        authority: ctx.accounts.split_config.to_account_info(),
    };
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    );
    token::transfer(cpi_ctx, dust)?;

    let destination = ctx.accounts.destination_ata.owner;
    let clock = Clock::get()?;
    emit!(DustSwept {
        config: ctx.accounts.split_config.key(),
        destination,
        amount: dust,
        timestamp: clock.unix_timestamp,
    });

    msg!(
        "Dust swept: {} tokens → {} (ATA: {})",
        dust, destination, ctx.accounts.destination_ata.key()
    );

    Ok(())
}
