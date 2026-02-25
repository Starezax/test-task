use anyhow::Result;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

fn main() -> Result<()> {
    let rpc_url = std::env::var("RPC_URL")
        .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());
    let client = RpcClient::new(rpc_url);

    println!("=== Pool Structure Reverse Engineer ===\n");

    let pool_str = std::env::var("POOL_ADDRESS")
        .unwrap_or_else(|_| "YourPoolAddressHere".to_string());

    if pool_str == "YourPoolAddressHere" {
        println!("⚠️  Set POOL_ADDRESS environment variable");
        println!("Example: POOL_ADDRESS=<address> cargo run --example reverse_engineer\n");
        print_structure_guide();
        return Ok(());
    }

    let pool = Pubkey::from_str(&pool_str)?;
    println!("Pool: {}\n", pool);

    let account = client.get_account(&pool)?;
    let data = &account.data;

    println!("Account owner: {}", account.owner);
    println!("Data size: {} bytes", data.len());
    println!("Lamports: {}\n", account.lamports);

    println!("=== Hex Dump (first 256 bytes) ===\n");
    
    let chunk_size = 32;
    for (chunk_num, chunk) in data.chunks(chunk_size).take(8).enumerate() {
        let offset = chunk_num * chunk_size;
        print!("{:04x}: ", offset);
        
        for byte in chunk {
            print!("{:02x} ", byte);
        }
        
        print!(" | ");
        for byte in chunk {
            if *byte >= 32 && *byte <= 126 {
                print!("{}", *byte as char);
            } else {
                print!(".");
            }
        }
        
        let annotation = match offset {
            0 => " <- Discriminator (8 bytes)",
            8 => " <- Likely first pubkey",
            40 => " <- Likely second pubkey",
            72 => " <- Start of numeric fields",
            _ => "",
        };
        println!("{}", annotation);
    }

    println!("\n=== Data Type Analysis ===\n");

    analyze_u64_fields(data);
    analyze_pubkey_fields(data);

    println!("\n=== Suggested Structure ===\n");
    suggest_structure(data.len());

    Ok(())
}

fn analyze_u64_fields(data: &[u8]) {
    println!("Potential u64 fields (non-zero values):\n");
    
    for offset in (0..data.len().saturating_sub(8)).step_by(8) {
        if let Ok(bytes) = data[offset..offset + 8].try_into() as Result<[u8; 8], _> {
            let value = u64::from_le_bytes(bytes);
            if value > 0 && value < u64::MAX / 2 {
                println!("  Offset {:3}: {:20} (as SOL: {:12.4}, as tokens: {:15.2})",
                    offset, value, value as f64 / 1e9, value as f64 / 1e6);
            }
        }
    }
    println!();
}

fn analyze_pubkey_fields(data: &[u8]) {
    println!("Potential Pubkey fields:\n");
    
    for offset in (0..data.len().saturating_sub(32)).step_by(8) {
        if let Ok(bytes) = data[offset..offset + 32].try_into() as Result<[u8; 32], _> {
            let pubkey = Pubkey::new_from_array(bytes);
            let pubkey_str = pubkey.to_string();
            
            if !pubkey_str.starts_with("1111") && !pubkey_str.contains("11111111") {
                println!("  Offset {:3}: {}", offset, pubkey_str);
            }
        }
    }
    println!();
}

fn suggest_structure(size: usize) {
    println!("Based on size ({} bytes), likely structure:", size);
    
    if size < 100 {
        println!("  Small account - possibly a simple pool:");
        println!("    0-8:   Discriminator");
        println!("    8-16:  Reserve A (u64)");
        println!("    16-24: Reserve B (u64)");
    } else if size < 300 {
        println!("  Medium account - standard AMM pool:");
        println!("    0-8:   Discriminator");
        println!("    8-40:  Token A mint (pubkey)");
        println!("    40-72: Token B mint (pubkey)");
        println!("    72-80: Reserve A (u64)");
        println!("    80-88: Reserve B (u64)");
        println!("    88+:   Fees, config, etc.");
    } else {
        println!("  Large account - complex structure (DLMM/CLMM):");
        println!("    0-8:   Discriminator");
        println!("    8+:    Multiple pubkeys and numeric fields");
        println!("    Likely uses bins/ticks for liquidity distribution");
    }
}

fn print_structure_guide() {
    println!("\n=== Pool Structure Guide ===\n");
    println!("Common Solana pool patterns:\n");
    
    println!("1. Simple Constant Product AMM:");
    println!("   - Discriminator: 8 bytes");
    println!("   - Token mints: 2 × 32 bytes");
    println!("   - Reserves: 2 × 8 bytes (u64)");
    println!("   - Fee: 2 bytes (u16 in basis points)\n");
    
    println!("2. Meteora DLMM:");
    println!("   - More complex with bin arrays");
    println!("   - Each bin has X and Y reserves");
    println!("   - Active bin tracked separately\n");
    
    println!("3. PumpSwap specific:");
    println!("   - Usually simpler structure");
    println!("   - Reserves around offset 32-48");
    println!("   - 1% fee (100 basis points) hardcoded\n");
}
