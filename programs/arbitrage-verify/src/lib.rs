use anchor_lang::prelude::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod arbitrage_verify {
    use super::*;
    pub fn verify_pumpswap_swap(
        _ctx: Context<VerifySwap>,
        reserve_in: u64,
        reserve_out: u64,
        amount_in: u64,
        fee_bps: u16,
    ) -> Result<u64> {
        require!(reserve_in > 0, ArbitrageError::InvalidReserves);
        require!(reserve_out > 0, ArbitrageError::InvalidReserves);
        require!(amount_in > 0, ArbitrageError::InvalidAmount);
        require!(fee_bps <= 10000, ArbitrageError::InvalidFee);
        let numerator = (reserve_out as u128)
            .checked_mul(amount_in as u128)
            .ok_or(ArbitrageError::Overflow)?;
        
        let denominator = (reserve_in as u128)
            .checked_add(amount_in as u128)
            .ok_or(ArbitrageError::Overflow)?;
        
        let output_before_fee = (numerator / denominator) as u64;
        
        let output_with_fee = (output_before_fee as u128)
            .checked_mul((10000 - fee_bps) as u128)
            .ok_or(ArbitrageError::Overflow)?;
        
        let final_output = (output_with_fee / 10000) as u64;
        
        msg!("PumpSwap: {} in -> {} out (fee: {} bps)", amount_in, final_output, fee_bps);
        
        Ok(final_output)
    }
    pub fn verify_meteora_bin_swap(
        _ctx: Context<VerifySwap>,
        bin_reserve_x: u64,
        bin_reserve_y: u64,
        amount_in: u64,
        fee_bps: u16,
    ) -> Result<u64> {
        require!(bin_reserve_x > 0, ArbitrageError::InvalidReserves);
        require!(bin_reserve_y > 0, ArbitrageError::InvalidReserves);
        require!(amount_in > 0, ArbitrageError::InvalidAmount);
        require!(fee_bps <= 10000, ArbitrageError::InvalidFee);
        let numerator = (bin_reserve_y as u128)
            .checked_mul(amount_in as u128)
            .ok_or(ArbitrageError::Overflow)?;
        
        let denominator = (bin_reserve_x as u128)
            .checked_add(amount_in as u128)
            .ok_or(ArbitrageError::Overflow)?;
        
        let output_before_fee = (numerator / denominator) as u64;
        
        let output_with_fee = (output_before_fee as u128)
            .checked_mul((10000 - fee_bps) as u128)
            .ok_or(ArbitrageError::Overflow)?;
        
        let final_output = (output_with_fee / 10000) as u64;
        
        msg!("Meteora Bin: {} in -> {} out (fee: {} bps)", amount_in, final_output, fee_bps);
        
        Ok(final_output)
    }
    pub fn verify_arbitrage(
        _ctx: Context<VerifyArbitrage>,

        pump_sol_reserve: u64,
        pump_token_reserve: u64,
        pump_fee_bps: u16,
 
        meteora_sol_reserve: u64,
        meteora_token_reserve: u64,
        meteora_fee_bps: u16,
        amount_in: u64,
        transaction_fee: u64,
    ) -> Result<ArbitrageResult> {
        require!(pump_sol_reserve > 0, ArbitrageError::InvalidReserves);
        require!(pump_token_reserve > 0, ArbitrageError::InvalidReserves);
        require!(meteora_sol_reserve > 0, ArbitrageError::InvalidReserves);
        require!(meteora_token_reserve > 0, ArbitrageError::InvalidReserves);
        require!(amount_in > 0, ArbitrageError::InvalidAmount);

        let tokens_from_pump = calculate_swap(
            pump_sol_reserve,
            pump_token_reserve,
            amount_in,
            pump_fee_bps,
        )?;
        
        let sol_from_meteora = calculate_swap(
            meteora_token_reserve,
            meteora_sol_reserve,
            tokens_from_pump,
            meteora_fee_bps,
        )?;
        
        let profit_direction1 = if sol_from_meteora > amount_in + transaction_fee {
            sol_from_meteora - amount_in - transaction_fee
        } else {
            0
        };

        let tokens_from_meteora = calculate_swap(
            meteora_sol_reserve,
            meteora_token_reserve,
            amount_in,
            meteora_fee_bps,
        )?;
        
        let sol_from_pump = calculate_swap(
            pump_token_reserve,
            pump_sol_reserve,
            tokens_from_meteora,
            pump_fee_bps,
        )?;
        
        let profit_direction2 = if sol_from_pump > amount_in + transaction_fee {
            sol_from_pump - amount_in - transaction_fee
        } else {
            0
        };

        let (is_profitable, net_profit, best_direction) = if profit_direction1 >= profit_direction2 {
            (profit_direction1 > 0, profit_direction1, 1)
        } else {
            (profit_direction2 > 0, profit_direction2, 2)
        };

        msg!(
            "Arbitrage: Direction {} profitable, net profit: {} lamports",
            best_direction,
            net_profit
        );

        Ok(ArbitrageResult {
            is_profitable,
            net_profit,
            direction: best_direction,
        })
    }
}

fn calculate_swap(
    reserve_in: u64,
    reserve_out: u64,
    amount_in: u64,
    fee_bps: u16,
) -> Result<u64> {
    let numerator = (reserve_out as u128)
        .checked_mul(amount_in as u128)
        .ok_or(ArbitrageError::Overflow)?;
    
    let denominator = (reserve_in as u128)
        .checked_add(amount_in as u128)
        .ok_or(ArbitrageError::Overflow)?;
    
    let output_before_fee = (numerator / denominator) as u64;
    
    let output_with_fee = (output_before_fee as u128)
        .checked_mul((10000 - fee_bps) as u128)
        .ok_or(ArbitrageError::Overflow)?;
    
    Ok((output_with_fee / 10000) as u64)
}

#[derive(Accounts)]
pub struct VerifySwap<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
}

#[derive(Accounts)]
pub struct VerifyArbitrage<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct ArbitrageResult {
    pub is_profitable: bool,
    pub net_profit: u64,
    pub direction: u8,
}

#[error_code]
pub enum ArbitrageError {
    #[msg("Invalid reserve amounts")]
    InvalidReserves,
    #[msg("Invalid input amount")]
    InvalidAmount,
    #[msg("Invalid fee (must be <= 10000 bps)")]
    InvalidFee,
    #[msg("Arithmetic overflow")]
    Overflow,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pumpswap_calculation() {
        let reserve_sol = 1_000_000_000_000;
        let reserve_token = 100_000_000_000_000;
        let amount_in = 10_000_000;
        let fee_bps = 100;

        let result = calculate_swap(reserve_sol, reserve_token, amount_in, fee_bps);
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert!(output > 0);
        assert!(output < amount_in * 100);
    }

    #[test]
    fn test_meteora_calculation() {
        let bin_x = 500_000_000_000;
        let bin_y = 50_000_000_000_000;
        let amount_in = 10_000_000;
        let fee_bps = 30;

        let result = calculate_swap(bin_x, bin_y, amount_in, fee_bps);
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert!(output > 0);
    }
}
