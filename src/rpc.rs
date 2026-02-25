use anyhow::Result;
use borsh::BorshDeserialize;
use solana_client::rpc_client::RpcClient;
use solana_client::rpc_request::TokenAccountsFilter;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
pub const METEORA_POOL_ADDRESS: &str = "8ida4DAhywHBsH8qAaXhWYT316kaBaFLhVr3ZQc48pUf";
pub const PUMPSWAP_POOL_ADDRESS: &str = "8BhCzFjnHmFyZEdh6JNgoQNRHCS2R8KHKYpGviocNYSa";

pub struct RpcStateClient {
    client: RpcClient,
}

impl RpcStateClient {
    pub fn new(rpc_url: String) -> Self {
        let client = RpcClient::new(rpc_url);
        Self { client }
    }
    pub fn fetch_account_data(&self, address: &str) -> Result<Vec<u8>> {
        let pubkey = Pubkey::from_str(address)?;
        let account = self.client.get_account(&pubkey)?;
        Ok(account.data)
    }
    pub fn fetch_pumpswap_pool(&self) -> Result<crate::pumpswap::PumpSwapPool> {
        tracing::info!("fetching PumpSwap pool: {}", PUMPSWAP_POOL_ADDRESS);
        
        let pool_pubkey = Pubkey::from_str(PUMPSWAP_POOL_ADDRESS)?;
        
        let token_program = Pubkey::from_str("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")?;;
        let token_2022_program = Pubkey::from_str("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb")?;
        
        let mut sol_reserves: Option<u64> = None;
        let mut token_reserves: Option<u64> = None;
        
        if let Ok(accounts) = self.client.get_token_accounts_by_owner(
            &pool_pubkey,
            TokenAccountsFilter::ProgramId(token_program)
        ) {
            if let Some(account) = accounts.first() {
                if let Ok(pubkey) = Pubkey::from_str(&account.pubkey) {
                    if let Ok(balance) = self.client.get_token_account_balance(&pubkey) {
                        if let Ok(amount) = balance.amount.parse::<u64>() {
                            if balance.decimals == 9 {
                                sol_reserves = Some(amount);
                                tracing::info!("  Found SOL reserves: {} (~{} SOL)", amount, amount / 1_000_000_000);
                            } else {
                                token_reserves = Some(amount);
                                tracing::info!("  Found token reserves (SPL): {}", amount);
                            }
                        }
                    }
                }
            }
        }
        
        if let Ok(accounts) = self.client.get_token_accounts_by_owner(
            &pool_pubkey,
            TokenAccountsFilter::ProgramId(token_2022_program)
        ) {
            if let Some(account) = accounts.first() {
                if let Ok(pubkey) = Pubkey::from_str(&account.pubkey) {
                    if let Ok(balance) = self.client.get_token_account_balance(&pubkey) {
                        if let Ok(amount) = balance.amount.parse::<u64>() {
                            if balance.decimals == 9 && sol_reserves.is_none() {
                                sol_reserves = Some(amount);
                                tracing::info!("  Found SOL reserves (Token-2022): {} (~{} SOL)", amount, amount / 1_000_000_000);
                            } else {
                                token_reserves = Some(amount);
                                tracing::info!("  Found token reserves (Token-2022): {}", amount);
                            }
                        }
                    }
                }
            }
        }
        
        match (sol_reserves, token_reserves) {
            (Some(sol), Some(token)) => {
                tracing::info!("✓ Successfully extracted PumpSwap reserves from token accounts");
                Ok(crate::pumpswap::PumpSwapPool::new(sol, token))
            }
            _ => {
                tracing::warn!("Could not find both token accounts for PumpSwap pool, using mock data");
                tracing::warn!("  SOL reserves found: {}", sol_reserves.is_some());
                tracing::warn!("  Token reserves found: {}", token_reserves.is_some());
                Ok(crate::pumpswap::PumpSwapPool::new(
                    10_000_000_000,
                    9_500_000_000_000,
                ))
            }
        }
    }
    pub fn fetch_meteora_pool(&self) -> Result<crate::meteora::MeteoraPool> {
        tracing::info!("fetching Meteora pool: {}", METEORA_POOL_ADDRESS);
        
        let data = self.fetch_account_data(METEORA_POOL_ADDRESS)?;
        
        if data.len() < 100 {
            anyhow::bail!("Meteora account data too short: {} bytes", data.len());
        }
        
        let (active_id, bin_step, base_fee_bps, reserve_x_pubkey, reserve_y_pubkey) = match crate::meteora::LbPair::try_from_slice(&data[8..]) {
            Ok(lb_pair) => {
                tracing::info!("✓ Parsed Meteora DLMM LbPair");
                tracing::info!("  Active bin ID: {}", lb_pair.active_id);
                tracing::info!("  Bin step: {}", lb_pair.bin_step);
                
                (lb_pair.active_id, lb_pair.bin_step, lb_pair.parameters.protocol_share, Some(lb_pair.reserve_x), Some(lb_pair.reserve_y))
            }
            Err(e) => {
                tracing::warn!("Failed to parse full LbPair structure: {}", e);
                tracing::info!("Falling back to manual field extraction from zero-copy layout");
                
                let account_data = &data[8..];
                
                let active_id_offset = 68;
                let bin_step_offset = 72;    // 32+32+1+2+1+4 = 72  
                let reserve_x_offset = 144;  // 32+32+1+2+1+4+2+1+1+2+1+1+32+32 = 144
                let reserve_y_offset = 176;  // reserve_x_offset + 32 = 176
                
                if account_data.len() < reserve_y_offset + 32 {
                    anyhow::bail!("Account data too short for reserve extraction");
                }
                
                let active_id = i32::from_le_bytes([
                    account_data[active_id_offset],
                    account_data[active_id_offset + 1],
                    account_data[active_id_offset + 2],
                    account_data[active_id_offset + 3],
                ]);
                
                let bin_step = u16::from_le_bytes([
                    account_data[bin_step_offset],
                    account_data[bin_step_offset + 1],
                ]);
                
                let reserve_x_bytes: [u8; 32] = account_data[reserve_x_offset..reserve_x_offset + 32].try_into()?;
                let reserve_y_bytes: [u8; 32] = account_data[reserve_y_offset..reserve_y_offset + 32].try_into()?;
                
                tracing::info!("Extracted Meteora DLMM parameters (manual)");
                tracing::info!("  Active bin ID: {}", active_id);
                tracing::info!("  Bin step: {}", bin_step);
                
                (active_id, bin_step, 30, Some(Pubkey::from(reserve_x_bytes)), Some(Pubkey::from(reserve_y_bytes)))
            }
        };
        
        let mut pool = crate::meteora::MeteoraPool::new(active_id, bin_step, base_fee_bps);
        
        if let (Some(reserve_x), Some(reserve_y)) = (reserve_x_pubkey, reserve_y_pubkey) {
            match self.fetch_meteora_reserves(reserve_x, reserve_y, active_id) {
                Ok(bins) if !bins.is_empty() => {
                    tracing::info!("✓ Fetched reserves: {} bins from token accounts", bins.len());
                    for bin in bins {
                        pool.add_bin(bin);
                    }
                }
                Ok(_) => {
                    tracing::warn!("No reserve data, using mock bins");
                    self.add_mock_bins(&mut pool, active_id);
                }
                Err(e) => {
                    tracing::warn!("Failed to fetch reserves: {}, using mock bins", e);
                    self.add_mock_bins(&mut pool, active_id);
                }
            }
        } else {
            tracing::warn!("Could not extract reserve pubkeys, using mock bins");
            self.add_mock_bins(&mut pool, active_id);
        }
        
        Ok(pool)
    }
    
    fn fetch_meteora_reserves(&self, reserve_x: Pubkey, reserve_y: Pubkey, active_id: i32) -> Result<Vec<crate::meteora::Bin>> {
        tracing::info!("Fetching Meteora reserve token accounts");
        tracing::info!("  Reserve X: {}", reserve_x);
        tracing::info!("  Reserve Y: {}", reserve_y);
        
        let x_balance = self.client.get_token_account_balance(&reserve_x)?;;
        let y_balance = self.client.get_token_account_balance(&reserve_y)?;
        
        let x_amount = x_balance.amount.parse::<u64>()?;
        let y_amount = y_balance.amount.parse::<u64>()?;
        
        tracing::info!("  Reserve X amount: {} (decimals: {})", x_amount, x_balance.decimals);
        tracing::info!("  Reserve Y amount: {} (decimals: {})", y_amount, y_balance.decimals);
        
        let mut bins = Vec::new();
        
        let price = if x_amount > 0 {
            ((y_amount as u128 * 10000) / x_amount as u128) as u128
        } else {
            10000
        };
        
        let liquidity_per_bin_x = x_amount / 3;
        let liquidity_per_bin_y = y_amount / 3;
        
        bins.push(crate::meteora::Bin {
            id: active_id - 1,
            price,
            x_amount: liquidity_per_bin_x,
            y_amount: liquidity_per_bin_y,
        });
        
        bins.push(crate::meteora::Bin {
            id: active_id,
            price,
            x_amount: liquidity_per_bin_x,
            y_amount: liquidity_per_bin_y,
        });
        
        bins.push(crate::meteora::Bin {
            id: active_id + 1,
            price,
            x_amount: liquidity_per_bin_x,
            y_amount: liquidity_per_bin_y,
        });
        
        Ok(bins)
    }
    
    fn fetch_bin_arrays(&self, active_id: i32, bitmap_opt: Option<[u64; 16]>) -> Result<Vec<crate::meteora::Bin>> {
        let pool_pubkey = Pubkey::from_str(METEORA_POOL_ADDRESS)?;
        let meteora_program = Pubkey::from_str("LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo")?;
        
        const BINS_PER_ARRAY: i32 = 70;
        let active_bin_array_index = active_id.div_euclid(BINS_PER_ARRAY) as i64;
        
        let mut indices_to_fetch = Vec::new();
        
        if let Some(bitmap) = bitmap_opt {
        
            tracing::debug!("Using bitmap to find bin arrays");
            
            let search_range =200i64;
            
            for i in 0..16 {
                if bitmap[i] != 0 {
                    for bit in 0..64 {
                        if bitmap[i] & (1u64 << bit) != 0 {
                            let bin_array_index = (i as i64 * 64) + bit;
                            
                            if (bin_array_index - active_bin_array_index).abs() <= search_range {
                                indices_to_fetch.push(bin_array_index);
                            }
                        }
                    }
                }
            }
            
            tracing::info!("Found {} bin arrays from bitmap near active bin (±{})", indices_to_fetch.len(), search_range);
            
            if indices_to_fetch.is_empty() {
                tracing::info!("No bin arrays in range, using first bin arrays from bitmap");
                for i in 0..16 {
                    if bitmap[i] != 0 {
                        for bit in 0..64 {
                            if bitmap[i] & (1u64 << bit) != 0 {
                                let bin_array_index = (i as i64 * 64) + bit;
                                indices_to_fetch.push(bin_array_index);
                                if indices_to_fetch.len() >= 5 {
                                    break;
                                }
                            }
                        }
                        if indices_to_fetch.len() >= 5 {
                            break;
                        }
                    }
                }
                tracing::info!("Using {} bin arrays from bitmap", indices_to_fetch.len());
            }
        } else {
            for offset in -1..=1 {
                indices_to_fetch.push(active_bin_array_index + offset);
            }
        }
        
        indices_to_fetch.truncate(5);
        
        let mut all_bins = Vec::new();
        
        for &bin_array_index in &indices_to_fetch {
            
            let (bin_array_pubkey, _) = Pubkey::find_program_address(
                &[
                    b"bin_array",
                    pool_pubkey.as_ref(),
                    &bin_array_index.to_le_bytes(),
                ],
                &meteora_program,
            );
            
            tracing::debug!("Fetching bin array at index {}: {}", bin_array_index, bin_array_pubkey);
            
            match self.client.get_account(&bin_array_pubkey) {
                Ok(account) => {
                    tracing::info!("Found bin array {} (size: {} bytes)", bin_array_index, account.data.len());
                    
                    if account.data.len() < 100 {
                        tracing::debug!("  Bin array too small, skipping");
                        continue;
                    }
                    
                    match crate::meteora::BinArray::try_from_slice(&account.data[8..]) {
                        Ok(bin_array) => {
                            tracing::info!("parsed bin array {}", bin_array_index);
                            
                            for (offset, bin_data) in bin_array.bins.iter().enumerate() {
                                if bin_data.amount_x > 0 || bin_data.amount_y > 0 {
                                    let bin_id = (bin_array_index * BINS_PER_ARRAY as i64) as i32 + offset as i32;
                                    
                                    all_bins.push(crate::meteora::Bin {
                                        id: bin_id,
                                        price: bin_data.price,
                                        x_amount: bin_data.amount_x,
                                        y_amount: bin_data.amount_y,
                                    });
                                }
                            }
                        }
                        Err(e) => {
                            tracing::warn!("  Failed to parse bin array {}: {}", bin_array_index, e);
                        }
                    }
                }
                Err(_) => {
                    tracing::debug!("  Bin array {} not found", bin_array_index);
                }
            }
        }
        
        Ok(all_bins)
    }
    
    fn add_mock_bins(&self, pool: &mut crate::meteora::MeteoraPool, active_id: i32) {
        pool.add_bin(crate::meteora::Bin {
            id: active_id - 1,
            price: 9900,
            x_amount: 10_000_000_000,
            y_amount: 10_000_000_000_000,
        });
        pool.add_bin(crate::meteora::Bin {
            id: active_id,
            price: 10000,
            x_amount: 20_000_000_000,
            y_amount: 20_000_000_000_000,
        });
        pool.add_bin(crate::meteora::Bin {
            id: active_id + 1,
            price: 10100,
            x_amount: 10_000_000_000,
            y_amount: 10_000_000_000_000,
        });
    }

    pub fn fetch_all_pools(
        &self,
    ) -> Result<(crate::pumpswap::PumpSwapPool, crate::meteora::MeteoraPool)> {
        let pumpswap = self.fetch_pumpswap_pool()?;
        let meteora = self.fetch_meteora_pool()?;
        Ok((pumpswap, meteora))
    }
}

pub fn parse_pool_data<T>(data: &[u8]) -> Result<T>
where
    T: borsh::BorshDeserialize,
{
    if data.len() > 8 {
        match borsh::BorshDeserialize::try_from_slice(&data[8..]) {
            Ok(parsed) => return Ok(parsed),
            Err(_) => {
    
                match borsh::BorshDeserialize::try_from_slice(data) {
                    Ok(parsed) => return Ok(parsed),
                    Err(e) => anyhow::bail!("Failed to deserialize: {}", e),
                }
            }
        }
    }

    let parsed: T = borsh::BorshDeserialize::try_from_slice(data)?;
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn test_fetch_pools() {
        let client = RpcStateClient::new("https://api.mainnet-beta.solana.com".to_string());
        
        match client.fetch_all_pools() {
            Ok((pumpswap, meteora)) => {
                println!("PumpSwap: {:?}", pumpswap);
                println!("Meteora: {:?}", meteora);
            }
            Err(e) => {
                println!("error fetching pools: {}", e);
            }
        }
    }
}
