use anyhow::Result;
use borsh::{BorshDeserialize, BorshSerialize};
use solana_sdk::pubkey::Pubkey;

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct LbPair {
    pub parameters: StaticParameters,
    pub v_parameters: VariableParameters,
    pub bump_seed: [u8; 1],
    pub bin_step_seed: [u8; 2],
    pub pair_type: u8,
    pub active_id: i32,
    pub bin_step: u16,
    pub status: u8,
    pub require_base_factor_seed: u8,
    pub base_factor_seed: [u8; 2],
    pub activation_type: u8,
    pub padding1: [u8; 5],
    pub token_x_mint: Pubkey,
    pub token_y_mint: Pubkey,
    pub reserve_x: Pubkey,
    pub reserve_y: Pubkey,
    pub protocol_fee: ProtocolFee,
    pub fee_owner: Pubkey,
    pub reward_infos: [RewardInfo; 2],
    pub oracle: Pubkey,
    pub bin_array_bitmap: [u64; 16],
    pub last_updated_at: i64,
    pub whitelisted_wallet: Pubkey,
    pub pre_activation_swap_address: Pubkey,
    pub base_key: Pubkey,
    pub activation_slot: u64,
    pub pre_activation_duration: u64,
    pub padding2: [u8; 8],
}

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct StaticParameters {
    pub base_factor: u16,
    pub filter_period: u16,
    pub decay_period: u16,
    pub reduction_factor: u16,
    pub variable_fee_control: u32,
    pub max_volatility_accumulator: u32,
    pub min_bin_id: i32,
    pub max_bin_id: i32,
    pub protocol_share: u16,
    pub padding: [u8; 6],
}

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct VariableParameters {
    pub volatility_accumulator: u32,
    pub volatility_reference: u32,
    pub index_reference: i32,
    pub padding: [u8; 4],
    pub last_update_timestamp: i64,
    pub padding1: [u8; 8],
}

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct ProtocolFee {
    pub amount_x: u64,
    pub amount_y: u64,
}

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct RewardInfo {
    pub mint: Pubkey,
    pub vault: Pubkey,
    pub funder: Pubkey,
    pub reward_duration: u64,
    pub reward_duration_end: u64,
    pub reward_rate: u128,
    pub last_update_time: u64,
    pub cumulative_seconds_with_empty_liquidity_reward: u64,
}

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct BinData {
    pub amount_x: u64,
    pub amount_y: u64,
    pub price: u128,
    pub liquidity_supply: u128,
    pub reward_per_token_stored: [u128; 2],
    pub fee_amount_x_per_token_stored: u128,
    pub fee_amount_y_per_token_stored: u128,
}

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct BinArray {
    pub index: i64,
    pub version: u8,
    pub padding: [u8; 7],
    pub lb_pair: Pubkey,
    pub bins: [BinData; 70],
}

#[derive(Debug, Clone)]
pub struct Bin {
    pub id: i32,
    pub price: u128,
    pub x_amount: u64,
    pub y_amount: u64,
}

#[derive(Debug, Clone)]
pub struct MeteoraPool {
    pub active_bin_id: i32,
    pub bin_step: u16,
    pub base_fee_bps: u16,
    pub bins: Vec<Bin>,
}

impl From<LbPair> for MeteoraPool {
    fn from(pair: LbPair) -> Self {
        Self {
            active_bin_id: pair.active_id,
            bin_step: pair.bin_step,
            base_fee_bps: pair.parameters.protocol_share,
            bins: Vec::new(),
        }
    }
}

impl MeteoraPool {
    pub fn new(active_bin_id: i32, bin_step: u16, base_fee_bps: u16) -> Self {
        Self {
            active_bin_id,
            bin_step,
            base_fee_bps,
            bins: Vec::new(),
        }
    }

    pub fn add_bin(&mut self, bin: Bin) {
        self.bins.push(bin);
    }
    fn get_active_bin(&self) -> Option<&Bin> {
        self.bins.iter().find(|b| b.id == self.active_bin_id)
    }

    pub fn estimate_sol_to_token(&self, mut input_amount: u64) -> Result<u64> {
        let mut total_output = 0u64;
        let current_bin_id = self.active_bin_id;

        let mut sorted_bins = self.bins.clone();
        sorted_bins.sort_by_key(|b| b.id);

        for bin in sorted_bins.iter().filter(|b| b.id >= current_bin_id) {
            if input_amount == 0 {
                break;
            }

            let bin_capacity = bin.y_amount;
            let amount_to_use = input_amount.min(bin_capacity);

            if amount_to_use > 0 && bin.y_amount > 0 {
                let numerator = (bin.x_amount as u128)
                    .checked_mul(amount_to_use as u128)
                    .ok_or_else(|| anyhow::anyhow!("Overflow in bin calculation"))?;

                let denominator = (bin.y_amount as u128)
                    .checked_add(amount_to_use as u128)
                    .ok_or_else(|| anyhow::anyhow!("Overflow in denominator"))?;

                let output = (numerator / denominator) as u64;

                let output_after_fee = (output as u128)
                    .checked_mul(10000 - self.base_fee_bps as u128)
                    .ok_or_else(|| anyhow::anyhow!("Fee calculation overflow"))?
                    / 10000;

                total_output += output_after_fee as u64;
                input_amount -= amount_to_use;
            }
        }

        if input_amount > 0 {
            anyhow::bail!("Insufficient liquidity to complete swap");
        }

        Ok(total_output)
    }

    pub fn estimate_token_to_sol(&self, mut input_amount: u64) -> Result<u64> {
        let mut total_output = 0u64;
        let current_bin_id = self.active_bin_id;
        let mut sorted_bins = self.bins.clone();
        sorted_bins.sort_by_key(|b| std::cmp::Reverse(b.id));

        for bin in sorted_bins.iter().filter(|b| b.id <= current_bin_id) {
            if input_amount == 0 {
                break;
            }
            let bin_capacity = bin.x_amount;
            let amount_to_use = input_amount.min(bin_capacity);

            if amount_to_use > 0 && bin.x_amount > 0 {
                let numerator = (bin.y_amount as u128)
                    .checked_mul(amount_to_use as u128)
                    .ok_or_else(|| anyhow::anyhow!("Overflow in bin calculation"))?;

                let denominator = (bin.x_amount as u128)
                    .checked_add(amount_to_use as u128)
                    .ok_or_else(|| anyhow::anyhow!("Overflow in denominator"))?;

                let output = (numerator / denominator) as u64;
                let output_after_fee = (output as u128)
                    .checked_mul(10000 - self.base_fee_bps as u128)
                    .ok_or_else(|| anyhow::anyhow!("Fee calculation overflow"))?
                    / 10000;

                total_output += output_after_fee as u64;
                input_amount -= amount_to_use;
            }
        }

        if input_amount > 0 {
            anyhow::bail!("Insufficient liquidity to complete swap");
        }

        Ok(total_output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meteora_swap() {
        let mut pool = MeteoraPool::new(0, 10, 30);
        pool.add_bin(Bin {
            id: -1,
            price: 9900,
            x_amount: 500_000_000, 
            y_amount: 500_000_000,
        });
        pool.add_bin(Bin {
            id: 0,
            price: 10000,
            x_amount: 1_000_000_000,
            y_amount: 1_000_000_000,
        });
        pool.add_bin(Bin {
            id: 1,
            price: 10100,
            x_amount: 500_000_000,
            y_amount: 500_000_000,
        });

        let result = pool.estimate_sol_to_token(10_000_000).unwrap(); // 0.01 SOL
        println!("Meteora: 0.01 SOL -> {} tokens", result);
        assert!(result > 0);
    }
}
