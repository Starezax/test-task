use anyhow::Result;
use borsh::BorshDeserialize;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

fn main() -> Result<()> {
    let rpc_url = std::env::var("RPC_URL")
        .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());
    let client = RpcClient::new(rpc_url);

    let pool_address = "8ida4DAhywHBsH8qAaXhWYT316kaBaFLhVr3ZQc48pUf";
    let pool_pubkey = Pubkey::from_str(pool_address)?;
    let meteora_program = Pubkey::from_str("LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo")?;

    println!("Pool: {}", pool_address);
    println!("Meteora Program: {}", meteora_program);

    // Get pool data
    let pool_account = client.get_account(&pool_pubkey)?;
    println!("\nPool account size: {} bytes", pool_account.data.len());

    // Extract active_id
    let account_data = &pool_account.data[8..];
    let active_id_offset = 48 + 24 + 1 + 2 + 1;
    let active_id = i32::from_le_bytes([
        account_data[active_id_offset],
        account_data[active_id_offset + 1],
        account_data[active_id_offset + 2],
        account_data[active_id_offset + 3],
    ]);

    println!("Active bin ID: {}", active_id);

    // Extract bin_array_bitmap (at offset after several fields)
    // LbPair: parameters(48) + v_parameters(24) + bump_seed(1) + bin_step_seed(2) + pair_type(1) + 
    // active_id(4) + bin_step(2) + status(1) + require_base_factor_seed(1) + base_factor_seed(2) + 
    // activation_type(1) + padding1(5) + token_x_mint(32) + token_y_mint(32) + reserve_x(32) + reserve_y(32) + 
    // protocol_fee(16) + fee_owner(32) + reward_infos(2*96=192) + oracle(32) = 48+24+1+2+1+4+2+1+1+2+1+5+32+32+32+32+16+32+192+32 = 492
    let bitmap_offset = 492;
    
    if account_data.len() >= bitmap_offset + 128 {
        println!("\nBin array bitmap (16 x u64):");
        for i in 0..16 {
            let offset = bitmap_offset + i * 8;
            let val = u64::from_le_bytes([
                account_data[offset],
                account_data[offset + 1],
                account_data[offset + 2],
                account_data[offset + 3],
                account_data[offset + 4],
                account_data[offset + 5],
                account_data[offset + 6],
                account_data[offset + 7],
            ]);
            if val != 0 {
                println!("  bitmap[{}]: {:064b} ({})", i, val, val);
                // Find which bits are set
                for bit in 0..64 {
                    if val & (1u64 << bit) != 0 {
                        let bin_array_index = (i as i64 * 64) + bit;
                        println!("    Bit {} set -> bin_array_index {}", bit, bin_array_index);
                    }
                }
            }
        }
    } else {
        println!("Not enough data to read bitmap at offset {}", bitmap_offset);
    }

    const BINS_PER_ARRAY: i32 = 70;
    let active_bin_array_index = active_id.div_euclid(BINS_PER_ARRAY) as i64;

    println!("\nTrying to fetch bin arrays around calculated index {}...", active_bin_array_index);

    // Also try indices from bitmap
    let indices_to_try = vec![512i64, 513, 550, 600, 640, 670];

    for &bin_array_index in &indices_to_try {
        let (bin_array_pubkey, bump) = Pubkey::find_program_address(
            &[
                b"bin_array",
                pool_pubkey.as_ref(),
                &bin_array_index.to_le_bytes(),
            ],
            &meteora_program,
        );

        print!("Index {:4}: {} ", bin_array_index, bin_array_pubkey);

        match client.get_account(&bin_array_pubkey) {
            Ok(account) => {
                println!("✓ FOUND! (size: {}, bump: {})", account.data.len(), bump);
            }
            Err(_) => {
                println!("✗");
            }
        }
    }

    Ok(())
}
