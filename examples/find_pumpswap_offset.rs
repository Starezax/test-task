use anyhow::Result;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

fn main() -> Result<()> {
    let rpc_url = std::env::var("RPC_URL")
        .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());
    let client = RpcClient::new(rpc_url);

    let pool_address = std::env::var("PUMPSWAP_POOL")
        .expect("Set PUMPSWAP_POOL environment variable");
    let pool = Pubkey::from_str(&pool_address)?;

    println!("Analyzing PumpSwap pool: {}\n", pool);

    let data = client.get_account_data(&pool)?;
    println!("Total data length: {} bytes\n", data.len());

    println!("Scanning for potential reserve values (u64):\n");
    
    for offset in 0..data.len().saturating_sub(8) {
        let value = u64::from_le_bytes(data[offset..offset + 8].try_into()?);
        
        if value > 1_000_000_000 && value < 1_000_000_000_000_000 {
            let sol_value = value as f64 / 1e9;
            println!("Offset {:3}: {:20} ({:12.4} SOL or {:12.2} tokens)", 
                offset, value, sol_value, value as f64 / 1e6);
        }
    }

    println!("\n=== Memory layout hints ===");
    println!("Common patterns:");
    println!("  - Discriminator: 8 bytes at offset 0");
    println!("  - Pubkeys: 32 bytes each");
    println!("  - u64 values: 8 bytes (reserves, fees, etc.)");
    println!("  - PumpSwap typically has reserves around offset 32-48");

    Ok(())
}
