use crate::{
    constants::*,
    errors::SplitError,
    events::{DistributionRecord, FundsDistributed},
    state::SplitConfig,
};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

#[derive(Accounts)]
pub struct Distribute<'info> {
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [
            SPLIT_SEED,
            split_config.authority.as_ref(),
            &split_config.id.to_le_bytes(),
        ],
        bump = split_config.bump,
    )]
    pub split_config: Account<'info, SplitConfig>,

    #[account(
        mut,
        associated_token::mint = split_config.mint,
        associated_token::authority = split_config,
    )]
    pub vault_ata: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<Distribute>) -> Result<()> {
    let vault_balance = ctx.accounts.vault_ata.amount;
    require!(vault_balance > 0, SplitError::VaultEmpty);

    let config = &ctx.accounts.split_config;
    let recipients = config.recipients.clone();

    require!(
        ctx.remaining_accounts.len() == recipients.len(),
        SplitError::WrongRecipientCount
    );

    for (i, (recipient, account_info)) in
        recipients.iter().zip(ctx.remaining_accounts.iter()).enumerate()
    {
        let ata: Account<TokenAccount> =
            Account::try_from(account_info).map_err(|_| {
                msg!("Account at index {} is not a valid token account", i);
                SplitError::RecipientAtaMismatch
            })?;

        require!(ata.owner == recipient.pubkey, SplitError::RecipientAtaMismatch);
        require!(ata.mint == config.mint, SplitError::RecipientAtaMismatch);
    }

    let mut amounts: Vec<u64> = Vec::with_capacity(recipients.len());
    let mut amounts_sum: u64 = 0;

    for recipient in recipients.iter() {
        let amount = (vault_balance as u128)
            .checked_mul(recipient.bps as u128)
            .ok_or(SplitError::ArithmeticOverflow)?
            .checked_div(BPS_DENOMINATOR as u128)
            .ok_or(SplitError::ArithmeticOverflow)? as u64;

        require!(
            amount > 0 || vault_balance < BPS_DENOMINATOR as u64,
            SplitError::ZeroTransferAmount
        );

        amounts.push(amount);
        amounts_sum = amounts_sum
            .checked_add(amount)
            .ok_or(SplitError::ArithmeticOverflow)?;
    }

    let dust = vault_balance.saturating_sub(amounts_sum);

    let authority_key = config.authority;
    let id_bytes = config.id.to_le_bytes();
    let bump = config.bump;
    let signer_seeds: &[&[&[u8]]] = &[&[
        SPLIT_SEED,
        authority_key.as_ref(),
        &id_bytes,
        &[bump],
    ]];

    let mut distribution_records: Vec<DistributionRecord> =
        Vec::with_capacity(recipients.len());

    for (i, (recipient, account_info)) in
        recipients.iter().zip(ctx.remaining_accounts.iter()).enumerate()
    {
        let amount = amounts[i];
        if amount == 0 {
            msg!("Skipping recipient {} ({}): computed amount is 0", i, recipient.pubkey);
            continue;
        }

        let cpi_accounts = Transfer {
            from: ctx.accounts.vault_ata.to_account_info(),
            to: account_info.clone(),
            authority: ctx.accounts.split_config.to_account_info(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer_seeds,
        );
        token::transfer(cpi_ctx, amount)?;

        distribution_records.push(DistributionRecord {
            recipient: recipient.pubkey,
            ata: account_info.key(),
            amount,
            bps: recipient.bps,
        });

        msg!(
            "Transferred {} tokens to recipient[{}] {} (ATA: {})",
            amount, i, recipient.pubkey, account_info.key()
        );
    }

    let config = &mut ctx.accounts.split_config;
    config.total_distributed = config.total_distributed.saturating_add(amounts_sum);
    config.distribute_count = config.distribute_count.saturating_add(1);

    let clock = Clock::get()?;
    emit!(FundsDistributed {
        config: config.key(),
        mint: config.mint,
        total_amount: vault_balance,
        distributions: distribution_records,
        dust,
        lifetime_total: config.total_distributed,
        timestamp: clock.unix_timestamp,
    });

    msg!(
        "Distribution complete: total={} | dust={} | calls={}",
        amounts_sum, dust, config.distribute_count
    );

    Ok(())
}
