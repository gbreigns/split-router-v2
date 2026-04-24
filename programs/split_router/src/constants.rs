/// Maximum number of recipients per SplitConfig.
pub const MAX_RECIPIENTS: usize = 10;

/// BPS denominator — all shares must sum to this.
pub const BPS_DENOMINATOR: u16 = 10_000;

/// PDA seed for SplitConfig accounts.
pub const SPLIT_SEED: &[u8] = b"split";

/// PDA seed for the vault ATA authority (same PDA as SplitConfig).
pub const VAULT_SEED: &[u8] = b"vault";

/// Maximum byte length for a recipient label (UTF-8, zero-padded).
pub const LABEL_LEN: usize = 32;

/// Anchor discriminator size.
pub const DISCRIMINATOR: usize = 8;
