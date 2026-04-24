# Revenue Split Router

A Solana program for non-custodial, atomic SPL token revenue distribution.

## Overview

Revenue Split Router lets any wallet create a **SplitConfig** that routes
incoming tokens to predefined recipients according to basis-point (BPS)
allocations. Distributions are atomic and permissionless — anyone can trigger
them, making the protocol composable with keeper bots and other on-chain programs.

### Design Properties

| Property | Detail |
|---|---|
| Non-custodial | Vault holds tokens only during a single transaction |
| Atomic | All recipients paid or none (single tx) |
| Permissionless distribute | Anyone can call `distribute` |
| Composable | Full CPI support — any Solana program can invoke |
| Indexable | Structured Anchor events on every state change |
| Token-agnostic | Works with any SPL token mint |

---

## Program Instructions

### `create_split(args: CreateSplitArgs)`

Initialises a `SplitConfig` PDA and its vault ATA for a given mint.

- Caller becomes the `authority`
- Recipients must total exactly **10,000 BPS**
- Supports 1–10 recipients

### `distribute()`

Reads the full vault balance and transfers to all recipient ATAs atomically.

- **Permissionless** — any signer may call
- Uses BPS integer math: `amount_i = (balance × bps_i) / 10_000`
- Dust (rounding residual) stays in vault
- Recipient ATAs must be pre-created

### `update_recipients(args: UpdateRecipientsArgs)`

Replaces the recipient list. Authority-only. New list must also sum to 10,000 BPS.

### `sweep_dust()`

Moves accumulated dust from the vault to any destination ATA. Authority-only.

### `close_split()`

Closes the config and vault ATA, returning rent to the authority.
Vault must be empty first.

---

## Account Model

```
SplitConfig PDA
  seeds: [b"split", authority, id.to_le_bytes()]

  ├─ authority: Pubkey       # owns + controls
  ├─ id: u64                 # unique per authority
  ├─ mint: Pubkey            # SPL token routed
  ├─ recipients: Vec<Recipient>
  │    ├─ pubkey: Pubkey
  │    ├─ bps: u16           # sum = 10,000
  │    └─ label: [u8; 32]
  ├─ total_distributed: u64  # cumulative, for analytics
  ├─ distribute_count: u64
  └─ bump: u8

Vault ATA
  owner: SplitConfig PDA
  mint: config.mint
  → Inbound token buffer; drained on each distribute call
```

---

## Getting Started

### Prerequisites

- Rust (stable)
- Solana CLI ≥ 1.18
- Anchor CLI 0.30.1
- Node.js ≥ 18 + Yarn

### Build

```bash
yarn install
anchor build
```

### Test (localnet)

```bash
anchor test
```

### Deploy

```bash
# Generate a program keypair (first time only)
solana-keygen new -o target/deploy/revenue_split_router-keypair.json

# Update declare_id! in lib.rs and [programs.localnet] in Anchor.toml with
# the public key from: solana-keygen pubkey target/deploy/revenue_split_router-keypair.json

anchor build
anchor deploy --provider.cluster devnet
```

---

## Usage Flow

```
1. Authority calls create_split
         ↓
2. Third party sends USDC to vault ATA
         ↓
3. Anyone calls distribute
         ↓
4. Tokens flow atomically to all recipient ATAs
         ↓
5. (Optional) Authority calls sweep_dust to recover rounding residual
```

---

## CPI Integration

Add the program as a dependency with the `cpi` feature:

```toml
# In your program's Cargo.toml
[dependencies]
revenue-split-router = { version = "0.1.0", features = ["cpi"] }
```

Invoke distribute from your program:

```rust
use revenue_split_router::cpi;

cpi::distribute(
    CpiContext::new_with_signer(
        ctx.accounts.split_router.to_account_info(),
        cpi::accounts::Distribute {
            payer:       ctx.accounts.payer.to_account_info(),
            split_config: ctx.accounts.config.to_account_info(),
            vault_ata:   ctx.accounts.vault.to_account_info(),
            token_program: ctx.accounts.token_program.to_account_info(),
        },
        &[&[b"split", authority.key().as_ref(), &id.to_le_bytes(), &[bump]]],
    ),
)?;
// Pass recipient ATAs via remaining_accounts on the CpiContext
```

---

## Events

| Event | Emitted on | Key fields |
|---|---|---|
| `SplitCreated` | `create_split` | config, authority, id, mint, recipient_count |
| `FundsDistributed` | `distribute` | config, total_amount, distributions[], dust |
| `RecipientsUpdated` | `update_recipients` | config, recipient_count |
| `DustSwept` | `sweep_dust` | config, destination, amount |
| `SplitClosed` | `close_split` | config, id, total_distributed |

Subscribe via the Anchor `program.addEventListener` API or parse raw logs
from `logsSubscribe` using the program's IDL.

---

## Error Codes

| Code | Name | When |
|---|---|---|
| 6000 | InvalidRecipientCount | 0 or >10 recipients |
| 6001 | InvalidBpsSum | BPS total ≠ 10,000 |
| 6002 | ZeroBps | A recipient has bps = 0 |
| 6003 | DuplicateRecipient | Same pubkey appears twice |
| 6004 | VaultEmpty | Nothing to distribute or sweep |
| 6005 | WrongRecipientCount | remaining_accounts count mismatch |
| 6006 | RecipientAtaMismatch | ATA owner/mint doesn't match |
| 6007 | ZeroTransferAmount | Vault too small for a BPS slice |
| 6008 | Unauthorized | Signer is not the authority |
| 6009 | VaultNotEmpty | Must drain vault before closing |
| 6010 | ArithmeticOverflow | u128 overflow (should never occur) |
