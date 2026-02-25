# Solana Arbitrage Bot

Real-time arbitrage detection between PumpSwap and Meteora DLMM DEXs on Solana, finding opportunities for fixed-size trades (0.01 SOL).

### What Was Built

**Core Trading Logic:**
- Full PumpSwap constant product AMM swap estimation (SOL <-> Token)
- Complete Meteora DLMM multi-bin swap estimation with proper liquidity distribution
- Bi-directional arbitrage calculation for fixed 0.01 SOL trade size
- Net profit calculation including transaction fees

**Data Pipeline:**
- RPC-based pool state initialization fetching real on-chain reserves
- Live monitoring via 10-second RPC polling (Yellowstone gRPC infrastructure prepared, but not launched as i dont have endpoint)
- Reverse-engineered Meteora DLMM zero-copy layout to extract reserve token accounts
- Direct token balance fetching for accurate liquidity data

**Execution & Notifications:**
- Versioned transaction builder for atomic two-leg swaps
- Instruction construction for both PumpSwap and Meteora protocols
- Python Telegram notifier with detailed trade information and Solscan links
- Anchor on-chain program for swap verification(written test for it)

### Technical Challenges Solved

1. **Meteora DLMM Zero-Copy Layout**: Meteora stores liquidity across 70-bin arrays in separate accounts using `bytemuck` zero-copy serialization (not Borsh like usual, that was the hard part). Solution i came up with: Downloaded official IDL, calculated exact byte offsets (active_id@68, bin_step@72, reserve_x@144, reserve_y@176), and extracted reserve token account Pubkeys directly.

2. **Swap Direction Logic**: Initial implementation had inverted capacity checks (checking X reserves when selling Y). Fixed by ensuring SOL to token swaps check Y-side capacity and token to SOL check X-side capacity.

3. **Integer Arithmetic**: All calculations use `u128` for intermediate values with `checked_mul/checked_add` to prevent math overflow.

## Quick Start

```bash
cargo build --release
cargo run --release

anchor build

python3 telegram_notifier.py
```


### Configuration

Create `.env`:
```env

RPC_URL=https://api.mainnet-beta.solana.com

# Yellowstone gRPC Configuration
YELLOWSTONE_ENDPOINT=
YELLOWSTONE_TOKEN=

# Wallet Configuration (required for executing trades)
# Path to your Solana wallet JSON file
WALLET_PATH=

# Set to "true" to actually execute trades, "false" for monitoring only
EXECUTE_TRADES=true

# Telegram Bot Configuration
TELEGRAM_BOT_TOKEN=
TELEGRAM_CHAT_ID=

# Trades output file (used by Telegram notifier)
TRADES_FILE=arbitrage_trades.json

```

## Task Completion Status

Implementation checklist for Simple Arbitrage Bot task requirements:

### Completed Tasks

1. **PumpSwap Math** - Constant product AMM with integer arithmetic (`src/pumpswap.rs`)
2. **Meteora DLMM Math** - Multi-bin swap with zero-copy parsing (`src/meteora.rs`)
3. **Arbitrage Math** - Fixed 0.01 SOL size, net profit after fees (`src/arbitrage.rs`)
4. **State Initialization** - RPC pool fetching with real reserves (`src/rpc.rs`)
5. **Yellowstone Updates** - RPC polling working, gRPC prepared, cant launch as dont have acces to gRPC (`src/stream.rs`, `src/main.rs`)
6. **Transaction Building** - Versioned transactions with proper instructions (`src/transaction.rs`)
7. **Solana Program** - Anchor verification program with tests (`programs/arbitrage-verify/`)
8. **Telegram Notifier (25)**

### Implementation Details

**Core Components:**
- `src/main.rs` - Application entry point, monitoring loop, configuration
- `src/rpc.rs` - Pool state fetching, Meteora zero-copy parsing, reserve extraction  
- `src/pumpswap.rs` - PumpSwap constant product AMM swap estimation
- `src/meteora.rs` - Meteora DLMM multi-bin liquidity traversal
- `src/arbitrage.rs` - Bi-directional arbitrage detection and profit calculation
- `src/transaction.rs` - Versioned transaction builder for on-chain execution
- `src/stream.rs` - Yellowstone gRPC infrastructure (with RPC polling fallback)
- `telegram_notifier.py` - Python notification service with Telegram Bot API


## Anchor Program

On-chain verification of swap calculations and arbitrage profitability:

```bash
anchor build

# Run TypeScript integration tests (recommended)
anchor test

```

## Requirements

- Rust 1.70+
- Node.js 20.18+
- Solana CLI 3.0+
- Anchor CLI 0.32+ (optional)
- Python 3.8+ (for Telegram notifier)
