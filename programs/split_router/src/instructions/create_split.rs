use crate::{
    constants::*,
    errors::SplitError,
    events::SplitCreated,
    state::{Recipient, SplitConfig},
};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct RecipientInput {
    pub pubkey: Pubkey,
    pub bps: u16,
    pub label: String,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct CreateSplitArgs {
    pub id: u64,
    pub recipients: Vec<RecipientInput>,
}

#[derive(Accounts)]
#[instruction(args: CreateSplitArgs)]
pub struct CreateSplit<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = SplitConfig::MAX_SIZE,
        seeds = [
            SPLIT_SEED,
            authority.key().as_ref(),
            &args.id.to_le_bytes(),
        ],
        bump,
    )]
    pub split_config: Account<'info, SplitConfig>,

    #[account(
        init,
        payer = authority,
        associated_token::mint = mint,
        associated_token::authority = split_config,
    )]
    pub vault_ata: Account<'info, TokenAccount>,

    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<CreateSplit>, args: CreateSplitArgs) -> Result<()> {
    let recipients = validate_recipients(&args.recipients)?;

    let config = &mut ctx.accounts.split_config;
    config.authority = ctx.accounts.authority.key();
    config.id = args.id;
    config.mint = ctx.accounts.mint.key();
    config.recipients = recipients;
    config.total_distributed = 0;
    config.distribute_count = 0;
    config.bump = ctx.bumps.split_config;

    let clock = Clock::get()?;
    emit!(SplitCreated {
        config: config.key(),
        authority: config.authority,
        id: config.id,
        mint: config.mint,
        recipient_count: config.recipients.len() as u8,
        timestamp: clock.unix_timestamp,
    });

    msg!(
        "SplitConfig created: {} | id={} | mint={} | recipients={}",
        config.key(),
        config.id,
        config.mint,
        config.recipients.len(),
    );

    Ok(())
}

pub fn validate_recipients(inputs: &[RecipientInput]) -> Result<Vec<Recipient>> {
    require!(
        !inputs.is_empty() && inputs.len() <= MAX_RECIPIENTS,
        SplitError::InvalidRecipientCount
    );

    let mut seen = std::collections::HashSet::new();
    let mut bps_sum: u32 = 0;
    let mut recipients = Vec::with_capacity(inputs.len());

    for input in inputs {
        require!(input.bps > 0, SplitError::ZeroBps);
        require!(seen.insert(input.pubkey), SplitError::DuplicateRecipient);

        bps_sum = bps_sum
            .checked_add(input.bps as u32)
            .ok_or(SplitError::ArithmeticOverflow)?;

        let mut label = [0u8; LABEL_LEN];
        let bytes = input.label.as_bytes();
        let copy_len = bytes.len().min(LABEL_LEN);
        label[..copy_len].copy_from_slice(&bytes[..copy_len]);

        recipients.push(Recipient {
            pubkey: input.pubkey,
            bps: input.bps,
            label,
        });
    }

    require!(
        bps_sum == BPS_DENOMINATOR as u32,
        SplitError::InvalidBpsSum
    );

    Ok(recipients)
}
