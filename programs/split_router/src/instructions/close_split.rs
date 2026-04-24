use crate::{
    constants::SPLIT_SEED,
    errors::SplitError,
    events::SplitClosed,
    state::SplitConfig,
};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, CloseAccount, Token, TokenAccount};

#[derive(Accounts)]
pub struct CloseSplit<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        close = authority,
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

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<CloseSplit>) -> Result<()> {
    require!(
        ctx.accounts.vault_ata.amount == 0,
        SplitError::VaultNotEmpty
    );

    let config = &ctx.accounts.split_config;
    let authority_key = config.authority;
    let id = config.id;
    let total_distributed = config.total_distributed;
    let id_bytes = id.to_le_bytes();
    let bump = config.bump;

    let signer_seeds: &[&[&[u8]]] = &[&[
        SPLIT_SEED,
        authority_key.as_ref(),
        &id_bytes,
        &[bump],
    ]];

    let cpi_accounts = CloseAccount {
        account: ctx.accounts.vault_ata.to_account_info(),
        destination: ctx.accounts.authority.to_account_info(),
        authority: ctx.accounts.split_config.to_account_info(),
    };
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    );
    token::close_account(cpi_ctx)?;

    let clock = Clock::get()?;
    emit!(SplitClosed {
        config: ctx.accounts.split_config.key(),
        authority: authority_key,
        id,
        total_distributed,
        timestamp: clock.unix_timestamp,
    });

    msg!(
        "SplitConfig closed: config={} | id={} | lifetime_distributed={}",
        ctx.accounts.split_config.key(), id, total_distributed,
    );

    Ok(())
}
