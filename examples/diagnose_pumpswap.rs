use anyhow::Result;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

fn calculate_swap(reserve_in: u64, reserve_out: u64, amount_in: u64, fee_bps: u64) -> Result<u64> {
    let amount_in_with_fee = amount_in
        .checked_mul(10000 - fee_bps)
        .ok_or_else(|| anyhow::anyhow!("Overflow in fee calculation"))?;

    let numerator = reserve_out
        .checked_mul(amount_in_with_fee)
        .ok_or_else(|| anyhow::anyhow!("Overflow in numerator"))?;

    let denominator = reserve_in
        .checked_mul(10000)
        .ok_or_else(|| anyhow::anyhow!("Overflow in denominator"))?
        .checked_add(amount_in_with_fee)
        .ok_or_else(|| anyhow::anyhow!("Overflow in denominator sum"))?;

    Ok(numerator / denominator)
}

fn main() -> Result<()> {
    let rpc_url = std::env::var("RPC_URL")
        .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());
    let client = RpcClient::new(rpc_url);

    println!("=== PumpSwap Pool Diagnostics ===\n");

    let pool_str = std::env::var("PUMPSWAP_POOL")
        .unwrap_or_else(|_| "YourPoolAddressHere".to_string());
    
    println!("Pool address: {}", pool_str);
    
    if pool_str == "YourPoolAddressHere" {
        println!("\n⚠️  Set PUMPSWAP_POOL environment variable to a real pool address");
        println!("Example: PUMPSWAP_POOL=<address> cargo run --example diagnose_pumpswap\n");
        
        println!("Running with example values:\n");
        test_swap_math();
        return Ok(());
    }

    let pool = Pubkey::from_str(&pool_str)?;
    let data = client.get_account_data(&pool)?;

    println!("Account data size: {} bytes\n", data.len());

    let offsets_to_try = vec![
        (32, 40, "Standard offset"),
        (40, 48, "Alternative offset"),
        (64, 72, "After discriminator + pubkeys"),
    ];

    for (sol_offset, token_offset, description) in offsets_to_try {
        if data.len() >= token_offset + 8 {
            let reserve_sol = u64::from_le_bytes(data[sol_offset..sol_offset + 8].try_into()?);
            let reserve_token = u64::from_le_bytes(data[token_offset..token_offset + 8].try_into()?);
            
            println!("Trying {} (offsets {}, {}):", description, sol_offset, token_offset);
            println!("  Reserve SOL: {} ({:.4} SOL)", reserve_sol, reserve_sol as f64 / 1e9);
            println!("  Reserve Token: {} ({:.2} tokens)", reserve_token, reserve_token as f64 / 1e6);
            
            let amount_in = 10_000_000;
            if let Ok(output) = calculate_swap(reserve_sol, reserve_token, amount_in, 100) {
                println!("  Test swap (0.01 SOL): {} tokens out ({:.6})", 
                    output, output as f64 / 1e6);
            }
            println!();
        }
    }

    test_swap_math();

    Ok(())
}

fn test_swap_math() {
    println!("=== Testing Swap Math ===\n");

    let test_cases = vec![
        (1_000_000_000_000, 100_000_000_000_000, 10_000_000, "Small pool"),
        (10_000_000_000_000, 1_000_000_000_000_000, 10_000_000, "Medium pool"),
        (100_000_000_000_000, 10_000_000_000_000_000, 10_000_000, "Large pool"),
    ];

    for (reserve_sol, reserve_token, amount_in, description) in test_cases {
        println!("{}: ", description);
        println!("  Reserves: {:.2} SOL, {:.2} tokens", 
            reserve_sol as f64 / 1e9, reserve_token as f64 / 1e6);
        
        match calculate_swap(reserve_sol, reserve_token, amount_in, 100) {
            Ok(output) => {
                let price_impact = (output as f64 / reserve_token as f64) * 100.0;
                println!("  Input: 0.01 SOL → Output: {:.6} tokens", output as f64 / 1e6);
                println!("  Price impact: {:.4}%", price_impact);
            }
            Err(e) => println!("  Error: {}", e),
        }
        println!();
    }
}
