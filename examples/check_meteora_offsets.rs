use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

fn main() -> anyhow::Result<()> {
    let client = RpcClient::new("https://api.mainnet-beta.solana.com");
    let pool = Pubkey::from_str("8ida4DAhywHBsH8qAaXhWYT316kaBaFLhVr3ZQc48pUf")?;
    
    let data = client.get_account_data(&pool)?;
    println!("Total account size: {} bytes\n", data.len());
    
    // Skip 8-byte discriminator
    let account_data = &data[8..];
    
    println!("=== Binary Data (first 256 bytes after discriminator) ===");
    for i in (0..256).step_by(16) {
        if i >= account_data.len() {
            break;
        }
        let end = (i + 16).min(account_data.len());
        print!("{:03x}: ", i);
        for b in &account_data[i..end] {
            print!("{:02x} ", b);
        }
        println!();
    }
    
    // Test active_id at offset 68
    println!("\n=== Testing active_id at offset 68 ===");
    if account_data.len() >= 72 {
        let active_id = i32::from_le_bytes([
            account_data[68],
            account_data[69],
            account_data[70],
            account_data[71],
        ]);
        println!("active_id (i32): {}", active_id);
        println!("Raw bytes: {:02x} {:02x} {:02x} {:02x}", 
            account_data[68], account_data[69], account_data[70], account_data[71]);
    }
    
    // Test bin_step at offset 72
    println!("\n=== Testing bin_step at offset 72 ===");
    if account_data.len() >= 74 {
        let bin_step = u16::from_le_bytes([
            account_data[72],
            account_data[73],
        ]);
        println!("bin_step (u16): {}", bin_step);
        println!("Raw bytes: {:02x} {:02x}", account_data[72], account_data[73]);
    }
    
    // Test reserve pubkeys at offset 144 and 176
    println!("\n=== Testing reserve_x at offset 144 ===");
    if account_data.len() >= 176 {
        let reserve_x_bytes: [u8; 32] = account_data[144..176].try_into()?;
        let reserve_x = Pubkey::from(reserve_x_bytes);
        println!("reserve_x Pubkey: {}", reserve_x);
        
        // Check if account exists
        match client.get_account(&reserve_x) {
            Ok(acc) => println!("✓ Account exists! Owner: {}", acc.owner),
            Err(e) => println!("✗ Account not found: {}", e),
        }
    }
    
    println!("\n=== Testing reserve_y at offset 176 ===");
    if account_data.len() >= 208 {
        let reserve_y_bytes: [u8; 32] = account_data[176..208].try_into()?;
        let reserve_y = Pubkey::from(reserve_y_bytes);
        println!("reserve_y Pubkey: {}", reserve_y);
        
        // Check if account exists
        match client.get_account(&reserve_y) {
            Ok(acc) => println!("✓ Account exists! Owner: {}", acc.owner),
            Err(e) => println!("✗ Account not found: {}", e),
        }
    }
    
    // Try some alternative offsets
    println!("\n=== Testing alternative offsets for reserve_x ===");
    for offset in [140, 144, 148, 152, 156] {
        if account_data.len() >= offset + 32 {
            let reserve_bytes: [u8; 32] = account_data[offset..offset+32].try_into()?;
            let reserve = Pubkey::from(reserve_bytes);
            print!("Offset {}: {} - ", offset, reserve);
            match client.get_account(&reserve) {
                Ok(_) => println!("✓ EXISTS"),
                Err(_) => println!("✗ not found"),
            }
        }
    }
    
    Ok(())
}
