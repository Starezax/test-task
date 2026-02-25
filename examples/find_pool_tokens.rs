use anyhow::Result;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

fn main() -> Result<()> {
    let rpc_url = std::env::var("RPC_URL")
        .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());
    let client = RpcClient::new(rpc_url);

    println!("=== Pool Token Finder ===\n");

    let pool_str = std::env::var("POOL_ADDRESS")
        .unwrap_or_else(|_| "YourPoolAddressHere".to_string());

    let pool = Pubkey::from_str(&pool_str)?;
    println!("Analyzing pool: {}\n", pool);

    let data = client.get_account_data(&pool)?;
    println!("Account data size: {} bytes\n", data.len());

    println!("Potential token mint addresses (32-byte pubkeys):\n");

    for offset in (0..data.len().saturating_sub(32)).step_by(8) {
        if offset + 32 > data.len() {
            break;
        }

        let potential_pubkey_bytes: [u8; 32] = data[offset..offset + 32].try_into()?;
        let potential_pubkey = Pubkey::new_from_array(potential_pubkey_bytes);

        if let Ok(account) = client.get_account(&potential_pubkey) {
            println!("Offset {:3}: {}", offset, potential_pubkey);
            
            if account.data.len() == 82 {
                println!(" Likely a token mint (82 bytes)");
                
                if let Ok(supply) = client.get_token_supply(&potential_pubkey) {
                    println!(" Supply: {} (decimals: {})", 
                        supply.amount, supply.decimals);
                }
            } else if account.data.len() == 165 {
                println!("Likely a token account (165 bytes)");
            }
            println!();
        }
    }
    Ok(())
}
