use anyhow::Result;
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    compute_budget::ComputeBudgetInstruction,
    instruction::{AccountMeta, Instruction},
    message::Message,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_program,
    transaction::VersionedTransaction,
};
use std::str::FromStr;

use crate::arbitrage::{ArbitrageDirection, ArbitrageOpportunity};
use crate::rpc::{METEORA_POOL_ADDRESS, PUMPSWAP_POOL_ADDRESS};

pub const METEORA_DLMM_PROGRAM: &str = "LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo";
pub const PUMP_FUN_PROGRAM: &str = "6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P";
pub const TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
pub const ASSOCIATED_TOKEN_PROGRAM: &str = "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL";

const METEORA_SWAP_DISCRIMINATOR: [u8; 8] = [0xf8, 0xc6, 0x9e, 0x91, 0xe1, 0x75, 0x87, 0xc8];
const PUMP_BUY_DISCRIMINATOR: [u8; 8] = [0x66, 0x06, 0x3d, 0x12, 0x01, 0xda, 0xeb, 0xea];
const PUMP_SELL_DISCRIMINATOR: [u8; 8] = [0x33, 0xe6, 0x85, 0xa4, 0x01, 0x7f, 0x83, 0xad];
pub struct TransactionBuilder {
    rpc_client: RpcClient,
    wallet: Keypair,
}

impl TransactionBuilder {
    pub fn new(rpc_url: String, wallet: Keypair) -> Self {
        let rpc_client = RpcClient::new_with_commitment(rpc_url, CommitmentConfig::confirmed());
        Self {
            rpc_client,
            wallet,
        }
    }
    pub async fn execute_arbitrage(&self, opportunity: &ArbitrageOpportunity) -> Result<String> {
        tracing::info!("Building arbitrage transaction...");
        tracing::info!("Direction: {:?}", opportunity.direction);
        tracing::info!("Input: {} lamports", opportunity.input_amount);
        tracing::info!("Expected output: {} lamports", opportunity.output_amount);

        let mut instructions = Vec::new();
        
        instructions.push(ComputeBudgetInstruction::set_compute_unit_limit(400_000));
        instructions.push(ComputeBudgetInstruction::set_compute_unit_price(5_000));
    
        let swap_instructions = self.build_arbitrage_instructions(opportunity)?;
        instructions.extend(swap_instructions);

        let recent_blockhash = self.rpc_client.get_latest_blockhash()?;
        let message = Message::new_with_blockhash(
            &instructions,
            Some(&self.wallet.pubkey()),
            &recent_blockhash,
        );
        let transaction = VersionedTransaction::try_new(
            solana_sdk::message::VersionedMessage::Legacy(message),
            &[&self.wallet],
        )?;

        tracing::info!("Sending transaction...");
        let signature = self.rpc_client.send_and_confirm_transaction(&transaction)?;

        tracing::info!("Transaction confirmed: {}", signature);

        Ok(signature.to_string())
    }
    fn build_arbitrage_instructions(
        &self,
        opportunity: &ArbitrageOpportunity,
    ) -> Result<Vec<Instruction>> {
        let mut instructions = Vec::new();

        match opportunity.direction {
            ArbitrageDirection::PumpSwapToMeteora => {
                let pumpswap_ix = self.build_pumpswap_swap_instruction(
                    opportunity.input_amount,
                    true, // SOL to Token
                )?;
                instructions.push(pumpswap_ix);
                let meteora_ix = self.build_meteora_swap_instruction(
                    opportunity.intermediate_tokens,
                    false,
                )?;
                instructions.push(meteora_ix);
            }
            ArbitrageDirection::MeteoraeToPumpSwap => {
                let meteora_ix = self.build_meteora_swap_instruction(
                    opportunity.input_amount,
                    true,
                )?;
                instructions.push(meteora_ix);
                let pumpswap_ix = self.build_pumpswap_swap_instruction(
                    opportunity.intermediate_tokens,
                    false,
                )?;
                instructions.push(pumpswap_ix);
            }
        }

        Ok(instructions)
    }
    fn build_pumpswap_swap_instruction(
        &self,
        amount: u64,
        sol_to_token: bool,
    ) -> Result<Instruction> {
        let program_id = Pubkey::from_str(PUMP_FUN_PROGRAM)?;
        let pool_pubkey = Pubkey::from_str(PUMPSWAP_POOL_ADDRESS)?;
  
        let pool_account = self.rpc_client.get_account(&pool_pubkey)?;
        
        if pool_account.data.len() < 40 {
            anyhow::bail!("Invalid pool account data");
        }
        
        let mint_bytes: [u8; 32] = pool_account.data[8..40].try_into()?;
        let mint = Pubkey::from(mint_bytes);
        
        tracing::info!("Using pump.fun mint: {}", mint);
        
        let user_token_account = spl_associated_token_account::get_associated_token_address(
            &self.wallet.pubkey(),
            &mint,
        );
        
        let global_state = Pubkey::from_str("4wTV1YmiEkRvAtNtsSGPtUrqRYQMe5SKy2uB4Jjaxnjf")?;
        let fee_recipient = Pubkey::from_str("CebN5WGQ4jvEPvsVU4EoHEpgzq1VV7AbicfhtW4xC9iM")?;
        
        let (bonding_curve_token_account, _) = Pubkey::find_program_address(
            &[b"bonding-curve", pool_pubkey.as_ref()],
            &program_id,
        );
        
        let token_program = Pubkey::from_str(TOKEN_PROGRAM)?;
        let system_program = system_program::id();
        let associated_token_program = Pubkey::from_str(ASSOCIATED_TOKEN_PROGRAM)?;
        
        let mut data = Vec::new();
        if sol_to_token {
            data.extend_from_slice(&PUMP_BUY_DISCRIMINATOR);
            data.extend_from_slice(&amount.to_le_bytes());
            let min_output = (amount * 95) / 100;
            data.extend_from_slice(&min_output.to_le_bytes());
        } else {
            data.extend_from_slice(&PUMP_SELL_DISCRIMINATOR);
            data.extend_from_slice(&amount.to_le_bytes());
            let min_output = (amount * 95) / 100;
            data.extend_from_slice(&min_output.to_le_bytes());
        }
        
        let mut accounts = vec![
            AccountMeta::new_readonly(global_state, false),
            AccountMeta::new(fee_recipient, false),
            AccountMeta::new(mint, false),
            AccountMeta::new(pool_pubkey, false),
            AccountMeta::new(bonding_curve_token_account, false),
            AccountMeta::new(user_token_account, false),
            AccountMeta::new(self.wallet.pubkey(), true),
            AccountMeta::new_readonly(system_program, false),
            AccountMeta::new_readonly(token_program, false),
        ];
        
        if sol_to_token {
            accounts.push(AccountMeta::new_readonly(associated_token_program, false));
        }
        
        tracing::info!("Built real pump.fun {} instruction", if sol_to_token { "buy" } else { "sell" });

        Ok(Instruction {
            program_id,
            accounts,
            data,
        })
    }

    fn build_meteora_swap_instruction(
        &self,
        amount: u64,
        sol_to_token: bool,
    ) -> Result<Instruction> {
        let program_id = Pubkey::from_str(METEORA_DLMM_PROGRAM)?;
        let pool_pubkey = Pubkey::from_str(METEORA_POOL_ADDRESS)?;
        
        let pool_account = self.rpc_client.get_account(&pool_pubkey)?;
        
        if pool_account.data.len() < 100 {
            anyhow::bail!("Invalid Meteora pool account data");
        }

        // Discriminator (8) + token_x_mint (32) + token_y_mint (32) +
        let token_x_mint_bytes: [u8; 32] = pool_account.data[8..40].try_into()?;
        let token_y_mint_bytes: [u8; 32] = pool_account.data[40..72].try_into()?;
        
        let token_x_mint = Pubkey::from(token_x_mint_bytes);
        let token_y_mint = Pubkey::from(token_y_mint_bytes);
        
        tracing::info!("Meteora token X: {}", token_x_mint);
        tracing::info!("Meteora token Y: {}", token_y_mint);
        
        let (reserve_x, _) = Pubkey::find_program_address(
            &[b"reserve_x", pool_pubkey.as_ref()],
            &program_id,
        );
        
        let (reserve_y, _) = Pubkey::find_program_address(
            &[b"reserve_y", pool_pubkey.as_ref()],
            &program_id,
        );
        
        let user_token_x = spl_associated_token_account::get_associated_token_address(
            &self.wallet.pubkey(),
            &token_x_mint,
        );
        
        let user_token_y = spl_associated_token_account::get_associated_token_address(
            &self.wallet.pubkey(),
            &token_y_mint,
        );
        
        let (bin_array_bitmap_extension, _) = Pubkey::find_program_address(
            &[b"bitmap", pool_pubkey.as_ref()],
            &program_id,
        );
        
        let token_program = Pubkey::from_str(TOKEN_PROGRAM)?;
        let event_authority = Pubkey::from_str("9tiP8yZcekzfGzFJvkFVd3LLC4H8wR9ahEelS8jwNmo8")?;
        
        let mut data = Vec::new();
        data.extend_from_slice(&METEORA_SWAP_DISCRIMINATOR);
        data.extend_from_slice(&amount.to_le_bytes());
        
        let min_output = (amount * 95) / 100;
        data.extend_from_slice(&min_output.to_le_bytes());
        
        let accounts = vec![
            AccountMeta::new(pool_pubkey, false),
            AccountMeta::new_readonly(bin_array_bitmap_extension, false),
            AccountMeta::new(reserve_x, false),
            AccountMeta::new(reserve_y, false),
            AccountMeta::new(token_x_mint, false),
            AccountMeta::new(token_y_mint, false),
            AccountMeta::new_readonly(self.wallet.pubkey(), true),
            AccountMeta::new(user_token_x, false),
            AccountMeta::new(user_token_y, false),
            AccountMeta::new_readonly(token_program, false),
            AccountMeta::new_readonly(event_authority, false),
            AccountMeta::new_readonly(program_id, false),
        ];
        
        tracing::info!("Built real Meteora DLMM {} instruction", 
            if sol_to_token { "SOL->Token" } else { "Token->SOL" });

        Ok(Instruction {
            program_id,
            accounts,
            data,
        })
    }

    pub fn get_balance(&self) -> Result<u64> {
        let balance = self.rpc_client.get_balance(&self.wallet.pubkey())?;
        Ok(balance)
    }
}

pub fn simulate_transaction(
    _rpc_client: &RpcClient,
    _transaction: &VersionedTransaction,
) -> Result<()> {
    tracing::info!("Transaction simulation not implemented yet");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn test_build_transaction() {
        println!("Transaction building requires integration testing");
    }
}
