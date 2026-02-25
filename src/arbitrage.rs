use crate::meteora::MeteoraPool;
use crate::pumpswap::PumpSwapPool;
use anyhow::Result;

pub const ARBITRAGE_SIZE: u64 = 10_000_000;

#[derive(Debug, Clone)]
pub enum ArbitrageDirection {
    PumpSwapToMeteora,
    MeteoraeToPumpSwap,
}

#[derive(Debug, Clone)]
pub struct ArbitrageOpportunity {
    pub direction: ArbitrageDirection,
    pub input_amount: u64,
    pub intermediate_tokens: u64,
    pub output_amount: u64,
    pub gross_profit: i64,
    pub net_profit: i64,
}

impl ArbitrageOpportunity {
    pub fn is_profitable(&self) -> bool {
        self.net_profit > 0
    }
}

pub struct ArbitrageCalculator {
    pub tx_fee_lamports: u64,
}

impl ArbitrageCalculator {
    pub fn new(tx_fee_lamports: u64) -> Self {
        Self { tx_fee_lamports }
    }
    pub fn calculate_pumpswap_to_meteora(
        &self,
        pumpswap: &PumpSwapPool,
        meteora: &MeteoraPool,
    ) -> Result<ArbitrageOpportunity> {
        let input_sol = ARBITRAGE_SIZE;
        let tokens_bought = pumpswap.estimate_sol_to_token(input_sol)?;
        let sol_received = meteora.estimate_token_to_sol(tokens_bought)?;
        let gross_profit = sol_received as i64 - input_sol as i64;
        let net_profit = gross_profit - self.tx_fee_lamports as i64;

        Ok(ArbitrageOpportunity {
            direction: ArbitrageDirection::PumpSwapToMeteora,
            input_amount: input_sol,
            intermediate_tokens: tokens_bought,
            output_amount: sol_received,
            gross_profit,
            net_profit,
        })
    }
    pub fn calculate_meteora_to_pumpswap(
        &self,
        meteora: &MeteoraPool,
        pumpswap: &PumpSwapPool,
    ) -> Result<ArbitrageOpportunity> {
        let input_sol = ARBITRAGE_SIZE;
        let tokens_bought = meteora.estimate_sol_to_token(input_sol)?;
        let sol_received = pumpswap.estimate_token_to_sol(tokens_bought)?;
        let gross_profit = sol_received as i64 - input_sol as i64;
        let net_profit = gross_profit - self.tx_fee_lamports as i64;

        Ok(ArbitrageOpportunity {
            direction: ArbitrageDirection::MeteoraeToPumpSwap,
            input_amount: input_sol,
            intermediate_tokens: tokens_bought,
            output_amount: sol_received,
            gross_profit,
            net_profit,
        })
    }
    pub fn find_best_opportunity(
        &self,
        pumpswap: &PumpSwapPool,
        meteora: &MeteoraPool,
    ) -> Result<Option<ArbitrageOpportunity>> {
        let opp1 = self.calculate_pumpswap_to_meteora(pumpswap, meteora)?;
        let opp2 = self.calculate_meteora_to_pumpswap(meteora, pumpswap)?;
        let best = if opp1.net_profit > opp2.net_profit {
            opp1
        } else {
            opp2
        };

        if best.is_profitable() {
            Ok(Some(best))
        } else {
            Ok(None)
        }
    }

    pub fn format_opportunity(&self, opp: &ArbitrageOpportunity) -> String {
        let sol_to_lamports = |lamports: u64| lamports as f64 / 1_000_000_000.0;

        match opp.direction {
            ArbitrageDirection::PumpSwapToMeteora => {
                format!(
                    "PumpSwap: {} SOL - {} token \nMeteora: {} token - {} SOL\n proffit: {} SOL",
                    sol_to_lamports(opp.input_amount),
                    opp.intermediate_tokens,
                    opp.intermediate_tokens,
                    sol_to_lamports(opp.output_amount),
                    sol_to_lamports(opp.net_profit.max(0) as u64),
                )
            }
            ArbitrageDirection::MeteoraeToPumpSwap => {
                format!(
                    "Meteora : {} SOL - {} token \nPumpSwap: {} → {} SOL\n proffit: {} SOL",
                    sol_to_lamports(opp.input_amount),
                    opp.intermediate_tokens,
                    opp.intermediate_tokens,
                    sol_to_lamports(opp.output_amount),
                    sol_to_lamports(opp.net_profit.max(0) as u64),
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meteora::{Bin, MeteoraPool};
    use crate::pumpswap::PumpSwapPool;

    #[test]
    fn test_arbitrage_calculation() {
        let pumpswap = PumpSwapPool::new(10_000_000_000, 10_000_000_000_000); // 10 SOL, 10M tokens
        
        let mut meteora = MeteoraPool::new(0, 10, 30);
        meteora.add_bin(Bin {
            id: 0,
            price: 10000,
            x_amount: 10_000_000_000,
            y_amount: 11_000_000_000,
        });

        let calculator = ArbitrageCalculator::new(5000);
        
        let opportunity = calculator.find_best_opportunity(&pumpswap, &meteora).unwrap();
        
        if let Some(opp) = opportunity {
            println!("found arbitrage:");
            println!("{}", calculator.format_opportunity(&opp));
            assert!(opp.input_amount == ARBITRAGE_SIZE);
        } else {
            println!("no profitable arbitrage found");
        }
    }
}
