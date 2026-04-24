use crate::{
    constants::SPLIT_SEED,
    errors::SplitError,
    events::RecipientsUpdated,
    instructions::create_split::{validate_recipients, RecipientInput},
    state::SplitConfig,
};
use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct UpdateRecipientsArgs {
    pub recipients: Vec<RecipientInput>,
}

#[derive(Accounts)]
pub struct UpdateRecipients<'info> {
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
}

pub fn handler(ctx: Context<UpdateRecipients>, args: UpdateRecipientsArgs) -> Result<()> {
    let recipients = validate_recipients(&args.recipients)?;

    let config = &mut ctx.accounts.split_config;
    config.recipients = recipients;

    let clock = Clock::get()?;
    emit!(RecipientsUpdated {
        config: config.key(),
        authority: config.authority,
        recipient_count: config.recipients.len() as u8,
        timestamp: clock.unix_timestamp,
    });

    msg!(
        "Recipients updated: config={} | new_count={}",
        config.key(),
        config.recipients.len()
    );

    Ok(())
}
