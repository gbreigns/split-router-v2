use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("rwe46Pp8eECtJ4pEpaKeboZZ9s8mGJFPrrUhYBXEhzo");

#[program]
pub mod split_router {
    use super::*;

    /// Creates a new SplitConfig PDA and its associated vault token account.
    pub fn create_split(ctx: Context<CreateSplit>, args: CreateSplitArgs) -> Result<()> {
        instructions::create_split::handler(ctx, args)
    }

    /// Distributes vault balance atomically to all recipients by BPS.
    pub fn distribute(ctx: Context<Distribute>) -> Result<()> {
        instructions::distribute::handler(ctx)
    }

    /// Updates the recipient list on an existing SplitConfig.
    pub fn update_recipients(
        ctx: Context<UpdateRecipients>,
        args: UpdateRecipientsArgs,
    ) -> Result<()> {
        instructions::update_recipients::handler(ctx, args)
    }

    /// Sweeps accumulated dust from the vault to a specified destination.
    pub fn sweep_dust(ctx: Context<SweepDust>) -> Result<()> {
        instructions::sweep_dust::handler(ctx)
    }

    /// Closes the SplitConfig and vault ATA, returning rent to the authority.
    pub fn close_split(ctx: Context<CloseSplit>) -> Result<()> {
        instructions::close_split::handler(ctx)
    }
}
