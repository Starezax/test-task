use anyhow::Result;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

fn main() -> Result<()> {
    let rpc_url = std::env::var("RPC_URL")
        .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());
    let client = RpcClient::new(rpc_url);

    let pumpswap_pool = Pubkey::from_str("YourPumpSwapPoolAddressHere")
        .expect("Invalid PumpSwap address");

    let meteora_pool = Pubkey::from_str("YourMeteoraPoolAddressHere")
        .expect("Invalid Meteora address");

    println!("=== PumpSwap Pool Inspector ===\n");
    
    match client.get_account_data(&pumpswap_pool) {
        Ok(data) => {
            println!("PumpSwap Pool: {}", pumpswap_pool);
            println!("Data length: {} bytes", data.len());
            println!("First 64 bytes (hex):");
            for (i, chunk) in data.iter().take(64).enumerate() {
                if i % 16 == 0 {
                    print!("\n{:04x}: ", i);
                }
                print!("{:02x} ", chunk);
            }
            println!("\n");

            if data.len() >= 72 {
                let reserve_sol = u64::from_le_bytes(data[32..40].try_into()?);
                let reserve_token = u64::from_le_bytes(data[40..48].try_into()?);
                println!("Extracted reserves:");
                println!("  SOL: {} lamports ({:.4} SOL)", reserve_sol, reserve_sol as f64 / 1e9);
                println!("  Token: {} ({:.2})", reserve_token, reserve_token as f64 / 1e6);
            }
        }
        Err(e) => eprintln!("Error fetching PumpSwap pool: {}", e),
    }

    println!("\n=== Meteora Pool Inspector ===\n");

    match client.get_account_data(&meteora_pool) {
        Ok(data) => {
            println!("Meteora Pool: {}", meteora_pool);
            println!("Data length: {} bytes", data.len());
            println!("First 128 bytes (hex):");
            for (i, chunk) in data.iter().take(128).enumerate() {
                if i % 16 == 0 {
                    print!("\n{:04x}: ", i);
                }
                print!("{:02x} ", chunk);
            }
            println!("\n");

            println!("Note: Use Meteora SDK for proper bin parsing");
        }
        Err(e) => eprintln!("Error fetching Meteora pool: {}", e),
    }

    Ok(())
}
