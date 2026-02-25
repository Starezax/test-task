use anyhow::Result;
use borsh::{BorshDeserialize, BorshSerialize};

pub const FEE_BPS: u64 = 100;

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct BondingCurveState {
    pub virtual_token_reserves: u64,
    pub virtual_sol_reserves: u64,
    pub real_token_reserves: u64,
    pub real_sol_reserves: u64,
    pub token_total_supply: u64,
    pub complete: bool,
}

#[derive(Debug, Clone)]
pub struct PumpSwapPool {
    pub sol_reserve: u64,
    pub token_reserve: u64,
}

impl From<BondingCurveState> for PumpSwapPool {
    fn from(state: BondingCurveState) -> Self {
        Self {
            sol_reserve: state.virtual_sol_reserves,
            token_reserve: state.virtual_token_reserves,
        }
    }
}

impl PumpSwapPool {
    pub fn new(sol_reserve: u64, token_reserve: u64) -> Self {
        Self {
            sol_reserve,
            token_reserve,
        }
    }

    pub fn estimate_sol_to_token(&self, input_amount: u64) -> Result<u64> {
        if self.sol_reserve == 0 || self.token_reserve == 0 {
            anyhow::bail!("Pool has zero reserves");
        }

        let numerator = (self.token_reserve as u128)
            .checked_mul(input_amount as u128)
            .ok_or_else(|| anyhow::anyhow!("Overflow in numerator"))?;

        let denominator = (self.sol_reserve as u128)
            .checked_add(input_amount as u128)
            .ok_or_else(|| anyhow::anyhow!("Overflow in denominator"))?;

        let output_before_fee = (numerator / denominator) as u64;

        let output_after_fee = (output_before_fee as u128)
            .checked_mul((10000 - FEE_BPS) as u128)
            .ok_or_else(|| anyhow::anyhow!("Overflow in fee calculation"))?
            / 10000;

        Ok(output_after_fee as u64)
    }
    pub fn estimate_token_to_sol(&self, input_amount: u64) -> Result<u64> {
        if self.sol_reserve == 0 || self.token_reserve == 0 {
            anyhow::bail!("Pool has zero reserves");
        }

        let numerator = (self.sol_reserve as u128)
            .checked_mul(input_amount as u128)
            .ok_or_else(|| anyhow::anyhow!("Overflow in numerator"))?;

        let denominator = (self.token_reserve as u128)
            .checked_add(input_amount as u128)
            .ok_or_else(|| anyhow::anyhow!("Overflow in denominator"))?;

        let output_before_fee = (numerator / denominator) as u64;

        let output_after_fee = (output_before_fee as u128)
            .checked_mul((10000 - FEE_BPS) as u128)
            .ok_or_else(|| anyhow::anyhow!("Overflow in fee calculation"))?
            / 10000;

        Ok(output_after_fee as u64)
    }

    pub fn update_after_swap(&mut self, sol_delta: i64, token_delta: i64) {
        self.sol_reserve = (self.sol_reserve as i64 + sol_delta) as u64;
        self.token_reserve = (self.token_reserve as i64 + token_delta) as u64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sol_to_token_swap() {
        let pool = PumpSwapPool::new(1_000_000_000, 1_000_000_000_000);
        let result = pool.estimate_sol_to_token(10_000_000).unwrap();
        println!("0.01 SOL -> {} tokens", result);
        assert!(result > 0);
    }

    #[test]
    fn test_token_to_sol_swap() {
        let pool = PumpSwapPool::new(1_000_000_000, 1_000_000_000_000);
        let result = pool.estimate_token_to_sol(10_000_000).unwrap();
        println!("{} tokens -> {}  SOL", 10_000_000, result);
        assert!(result > 0);
    }
}
