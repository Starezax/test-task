import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { ArbitrageVerify } from "../target/types/arbitrage_verify";
import { expect } from "chai";

describe("arbitrage-verify", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.ArbitrageVerify as Program<ArbitrageVerify>;

  it("Verifies PumpSwap swap calculation", async () => {
    const reserveIn = new anchor.BN(1_000_000_000_000);
    const reserveOut = new anchor.BN(100_000_000_000_000);
    const amountIn = new anchor.BN(10_000_000);
    const feeBps = 100; // 1%

    const result = await program.methods
      .verifyPumpswapSwap(reserveIn, reserveOut, amountIn, feeBps)
      .accounts({
        user: provider.wallet.publicKey,
      })
      .rpc();

    console.log("PumpSwap verification tx:", result);
  });

  it("Verifies Meteora bin swap calculation", async () => {
    const binReserveX = new anchor.BN(500_000_000_000);
    const binReserveY = new anchor.BN(50_000_000_000_000);
    const amountIn = new anchor.BN(10_000_000);
    const feeBps = 30;

    const result = await program.methods
      .verifyMeteoraBinSwap(binReserveX, binReserveY, amountIn, feeBps)
      .accounts({
        user: provider.wallet.publicKey,
      })
      .rpc();

    console.log("Meteora verification tx:", result);
  });

  it("Verifies arbitrage opportunity - profitable case", async () => {
    // Setup: Price discrepancy between DEXes
    const pumpSolReserve = new anchor.BN(1_000_000_000_000);
    const pumpTokenReserve = new anchor.BN(100_000_000_000_000);
    const pumpFeeBps = 100;

    const meteoraSolReserve = new anchor.BN(950_000_000_000);
    const meteoraTokenReserve = new anchor.BN(100_000_000_000_000);
    const meteoraFeeBps = 30; // 0.3%

    const amountIn = new anchor.BN(10_000_000);
    const transactionFee = new anchor.BN(10_000); 

    const result = await program.methods
      .verifyArbitrage(
        pumpSolReserve,
        pumpTokenReserve,
        pumpFeeBps,
        meteoraSolReserve,
        meteoraTokenReserve,
        meteoraFeeBps,
        amountIn,
        transactionFee
      )
      .accounts({
        user: provider.wallet.publicKey,
      })
      .rpc();

    console.log("Arbitrage verification tx:", result);
  });

  it("Verifies arbitrage opportunity - unprofitable case", async () => {

    const pumpSolReserve = new anchor.BN(1_000_000_000_000);
    const pumpTokenReserve = new anchor.BN(100_000_000_000_000);
    const pumpFeeBps = 100;

    const meteoraSolReserve = new anchor.BN(1_000_000_000_000);
    const meteoraTokenReserve = new anchor.BN(100_000_000_000_000);
    const meteoraFeeBps = 30;

    const amountIn = new anchor.BN(10_000_000);
    const transactionFee = new anchor.BN(10_000);

    const result = await program.methods
      .verifyArbitrage(
        pumpSolReserve,
        pumpTokenReserve,
        pumpFeeBps,
        meteoraSolReserve,
        meteoraTokenReserve,
        meteoraFeeBps,
        amountIn,
        transactionFee
      )
      .accounts({
        user: provider.wallet.publicKey,
      })
      .rpc();

    console.log("Arbitrage verification tx (unprofitable):", result);
  });

  it("Rejects invalid reserves", async () => {
    try {
      await program.methods
        .verifyPumpswapSwap(
          new anchor.BN(0),
          new anchor.BN(100_000_000),
          new anchor.BN(10_000_000),
          100
        )
        .accounts({
          user: provider.wallet.publicKey,
        })
        .rpc();
      
      expect.fail("Should have thrown error for invalid reserves");
    } catch (err: any) {
      expect(err.toString()).to.include("InvalidReserves");
    }
  });

  it("Rejects invalid fee", async () => {
    try {
      await program.methods
        .verifyPumpswapSwap(
          new anchor.BN(1_000_000_000),
          new anchor.BN(100_000_000),
          new anchor.BN(10_000_000),
          10001 // Invalid: > 10000 bps
        )
        .accounts({
          user: provider.wallet.publicKey,
        })
        .rpc();
      
      expect.fail("Should have thrown error for invalid fee");
    } catch (err: any) {
      expect(err.toString()).to.include("InvalidFee");
    }
  });

  it("Tests with real mainnet pool values", async () => {
    const pumpSolReserve = new anchor.BN(179_000_000_000);
    const pumpTokenReserve = new anchor.BN(173_000_000_000_000);
    const pumpFeeBps = 100;

    const meteoraSolReserve = new anchor.BN(100_000_000_000);
    const meteoraTokenReserve = new anchor.BN(100_000_000_000_000);
    const meteoraFeeBps = 30;

    const amountIn = new anchor.BN(10_000_000);
    const transactionFee = new anchor.BN(10_000);

    const result = await program.methods
      .verifyArbitrage(
        pumpSolReserve,
        pumpTokenReserve,
        pumpFeeBps,
        meteoraSolReserve,
        meteoraTokenReserve,
        meteoraFeeBps,
        amountIn,
        transactionFee
      )
      .accounts({
        user: provider.wallet.publicKey,
      })
      .rpc();

    console.log("Real mainnet values verification tx:", result);
  });
});
