use crate::constants::*;
use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Default, Debug, PartialEq)]
pub struct Recipient {
    pub pubkey: Pubkey,
    pub bps: u16,
    pub label: [u8; LABEL_LEN],
}

impl Recipient {
    pub const SIZE: usize = 32 + 2 + LABEL_LEN;
}

#[account]
#[derive(Debug)]
pub struct SplitConfig {
    pub authority: Pubkey,
    pub id: u64,
    pub mint: Pubkey,
    pub recipients: Vec<Recipient>,
    pub total_distributed: u64,
    pub distribute_count: u64,
    pub bump: u8,
}

impl SplitConfig {
    pub const MAX_SIZE: usize = DISCRIMINATOR
        + 32
        + 8
        + 32
        + 4 + (MAX_RECIPIENTS * Recipient::SIZE)
        + 8
        + 8
        + 1;

    pub fn seeds<'a>(authority: &'a [u8], id_bytes: &'a [u8]) -> Vec<&'a [u8]> {
        vec![SPLIT_SEED, authority, id_bytes]
    }
}
