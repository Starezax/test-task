# Arbitrage Verification Program

An on-chain Solana program (smart contract) that verifies arbitrage calculations for PumpSwap and Meteora DLMM protocols.

## Overview

This Anchor program provides three main instructions:

1. **verify_pumpswap_swap** - Verifies constant product AMM calculations for PumpSwap
2. **verify_meteora_bin_swap** - Verifies DLMM bin swap calculations for Meteora
3. **verify_arbitrage** - Verifies complete arbitrage opportunities across both DEXes

## Features

- ✅ Integer arithmetic only (no floating point)
- ✅ Overflow protection with checked math
- ✅ Input validation (reserves, amounts, fees)
- ✅ Gas-efficient on-chain calculations
- ✅ Comprehensive error handling
- ✅ Matches off-chain client calculations exactly

## Program ID

```
Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS
```

(This will be replaced with actual deployed address)

## Building

```bash
anchor build
```

## Testing

```bash
# Install dependencies
yarn install

# Run tests
anchor test
```

## Deploying

### Localnet
```bash
anchor deploy
```

### Devnet
```bash
anchor deploy --provider.cluster devnet
```

### Mainnet
```bash
anchor deploy --provider.cluster mainnet
```

## Instructions

### 1. verify_pumpswap_swap

Verifies a PumpSwap constant product AMM swap calculation.

**Accounts:**
- `user` - Signer (pays for transaction)

**Arguments:**
- `reserve_in: u64` - Input token reserve
- `reserve_out: u64` - Output token reserve
- `amount_in: u64` - Input amount
- `fee_bps: u16` - Fee in basis points (e.g., 100 = 1%)

**Returns:** `u64` - Output amount after fees

**Example:**
```typescript
const output = await program.methods
  .verifyPumpswapSwap(
    new BN(1_000_000_000_000),  // 1000 SOL reserve
    new BN(100_000_000_000_000), // 100M token reserve
    new BN(10_000_000),          // 0.01 SOL input
    100                          // 1% fee
  )
  .accounts({ user: wallet.publicKey })
  .rpc();
```

### 2. verify_meteora_bin_swap

Verifies a Meteora DLMM single bin swap calculation.

**Accounts:**
- `user` - Signer (pays for transaction)

**Arguments:**
- `bin_reserve_x: u64` - Bin X token reserve
- `bin_reserve_y: u64` - Bin Y token reserve
- `amount_in: u64` - Input amount
- `fee_bps: u16` - Fee in basis points

**Returns:** `u64` - Output amount after fees

### 3. verify_arbitrage

Verifies a complete arbitrage opportunity across both DEXes.

**Accounts:**
- `user` - Signer (pays for transaction)

**Arguments:**
- `pump_sol_reserve: u64` - PumpSwap SOL reserve
- `pump_token_reserve: u64` - PumpSwap token reserve
- `pump_fee_bps: u16` - PumpSwap fee
- `meteora_sol_reserve: u64` - Meteora SOL reserve
- `meteora_token_reserve: u64` - Meteora token reserve
- `meteora_fee_bps: u16` - Meteora fee
- `amount_in: u64` - Trade size
- `transaction_fee: u64` - Estimated transaction fee

**Returns:** `ArbitrageResult`
```rust
pub struct ArbitrageResult {
    pub is_profitable: bool,
    pub net_profit: u64,
    pub direction: u8, // 1 = PumpSwap->Meteora, 2 = Meteora->PumpSwap
}
```

**Example:**
```typescript
const result = await program.methods
  .verifyArbitrage(
    pumpSolReserve,
    pumpTokenReserve,
    100, // 1% fee
    meteoraSolReserve,
    meteoraTokenReserve,
    30, // 0.3% fee
    new BN(10_000_000), // 0.01 SOL
    new BN(10_000)      // 10,000 lamports tx fee
  )
  .accounts({ user: wallet.publicKey })
  .rpc();

console.log("Profitable:", result.isProfitable);
console.log("Net profit:", result.netProfit.toString(), "lamports");
console.log("Best direction:", result.direction);
```

## Error Codes

| Code | Name | Description |
|------|------|-------------|
| 6000 | InvalidReserves | Reserve amounts must be > 0 |
| 6001 | InvalidAmount | Input amount must be > 0 |
| 6002 | InvalidFee | Fee must be <= 10000 bps (100%) |
| 6003 | Overflow | Arithmetic overflow in calculation |

## Algorithm

### Constant Product Formula

```
output = (reserve_out × amount_in) / (reserve_in + amount_in)
output_after_fee = output × (10000 - fee_bps) / 10000
```

### Arbitrage Verification

1. Calculate Direction 1: Buy on PumpSwap → Sell on Meteora
   - Swap SOL → Tokens on PumpSwap
   - Swap Tokens → SOL on Meteora
   - Calculate profit = final_sol - initial_sol - tx_fee

2. Calculate Direction 2: Buy on Meteora → Sell on PumpSwap
   - Swap SOL → Tokens on Meteora
   - Swap Tokens → SOL on PumpSwap
   - Calculate profit = final_sol - initial_sol - tx_fee

3. Return most profitable direction

## Gas Costs

Approximate costs on mainnet:
- `verify_pumpswap_swap`: ~1,500 compute units
- `verify_meteora_bin_swap`: ~1,500 compute units
- `verify_arbitrage`: ~3,000 compute units

## Integration with Off-Chain Bot

This program can be used to:

1. **Verify calculations** - Ensure your off-chain bot's math matches on-chain
2. **Proof of calculation** - Provide on-chain proof that a trade was profitable
3. **Third-party verification** - Allow others to verify your arbitrage logic
4. **Audit trail** - Program logs provide permanent record of calculations

## Testing with Real Data

The test suite includes tests with real mainnet pool values:
- PumpSwap: ~179 SOL + ~173T tokens (from actual deserialization)
- Meteora: Realistic bin reserves

Run `anchor test` to verify calculations match real-world data.

## Security

- ✅ All arithmetic uses checked operations
- ✅ Input validation on all parameters
- ✅ No authority or admin keys required
- ✅ Stateless (no stored state)
- ✅ Gas-limited to prevent DoS

## License

This program is part of the arbitrage bot test task implementation.

## Resources

- [Anchor Framework](https://www.anchor-lang.com/)
- [Solana Program Library](https://spl.solana.com/)
- [PumpSwap Documentation](https://docs.pump.fun/)
- [Meteora DLMM Documentation](https://docs.meteora.ag/)
