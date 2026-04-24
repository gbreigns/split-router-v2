use anchor_lang::prelude::*;

#[event]
pub struct SplitCreated {
    pub config: Pubkey,
    pub authority: Pubkey,
    pub id: u64,
    pub mint: Pubkey,
    pub recipient_count: u8,
    pub timestamp: i64,
}

#[event]
pub struct FundsDistributed {
    pub config: Pubkey,
    pub mint: Pubkey,
    pub total_amount: u64,
    pub distributions: Vec<DistributionRecord>,
    pub dust: u64,
    pub lifetime_total: u64,
    pub timestamp: i64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct DistributionRecord {
    pub recipient: Pubkey,
    pub ata: Pubkey,
    pub amount: u64,
    pub bps: u16,
}

#[event]
pub struct RecipientsUpdated {
    pub config: Pubkey,
    pub authority: Pubkey,
    pub recipient_count: u8,
    pub timestamp: i64,
}

#[event]
pub struct DustSwept {
    pub config: Pubkey,
    pub destination: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct SplitClosed {
    pub config: Pubkey,
    pub authority: Pubkey,
    pub id: u64,
    pub total_distributed: u64,
    pub timestamp: i64,
}
