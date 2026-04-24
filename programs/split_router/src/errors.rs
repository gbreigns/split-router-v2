use anchor_lang::prelude::*;

#[error_code]
pub enum SplitError {
    #[msg("Recipient count must be between 1 and 10")]
    InvalidRecipientCount,
    #[msg("BPS allocations must sum to exactly 10,000")]
    InvalidBpsSum,
    #[msg("Each recipient must have a BPS allocation greater than zero")]
    ZeroBps,
    #[msg("Duplicate recipient pubkey detected")]
    DuplicateRecipient,
    #[msg("Vault token account is empty — nothing to distribute")]
    VaultEmpty,
    #[msg("Number of remaining accounts does not match recipient count")]
    WrongRecipientCount,
    #[msg("A remaining account does not match the expected recipient ATA")]
    RecipientAtaMismatch,
    #[msg("Computed transfer amount for a recipient rounded down to zero")]
    ZeroTransferAmount,
    #[msg("Signer is not the config authority")]
    Unauthorized,
    #[msg("Vault must be empty before closing. Call distribute or sweep_dust first")]
    VaultNotEmpty,
    #[msg("Arithmetic overflow in distribution calculation")]
    ArithmeticOverflow,
}
