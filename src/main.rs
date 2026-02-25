mod arbitrage;
mod meteora;
mod pumpswap;
mod rpc;
mod stream;
mod transaction;

use anyhow::Result;
use arbitrage::ArbitrageCalculator;
use rpc::RpcStateClient;
use solana_sdk::signature::Keypair;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use stream::{PoolUpdate, YellowstoneStream};
use tracing::{info, warn};
use tracing_subscriber;
struct Config {
    rpc_url: String,
    yellowstone_endpoint: Option<String>,
    yellowstone_token: Option<String>,
    wallet_path: Option<String>,
    execute_trades: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            rpc_url: "https://api.mainnet-beta.solana.com".to_string(),
            yellowstone_endpoint: None,
            yellowstone_token: None,
            wallet_path: None,
            execute_trades: false,
        }
    }
}
struct App {
    config: Config,
    pumpswap_pool: Arc<Mutex<pumpswap::PumpSwapPool>>,
    meteora_pool: Arc<Mutex<meteora::MeteoraPool>>,
    arbitrage_calculator: ArbitrageCalculator,
    rpc_client: RpcStateClient,
    tx_builder: Option<transaction::TransactionBuilder>,
}

impl App {
    fn new(config: Config) -> Result<Self> {
        let rpc_client = RpcStateClient::new(config.rpc_url.clone());

        let pumpswap_pool = Arc::new(Mutex::new(pumpswap::PumpSwapPool::new(0, 0)));
        let meteora_pool = Arc::new(Mutex::new(meteora::MeteoraPool::new(0, 10, 30)));

        let arbitrage_calculator = ArbitrageCalculator::new(10_000);

        let tx_builder = if let Some(wallet_path) = &config.wallet_path {
            let wallet = Self::load_wallet(wallet_path)?;
            Some(transaction::TransactionBuilder::new(
                config.rpc_url.clone(),
                wallet,
            ))
        } else {
            None
        };
        
        Ok(Self {
            config,
            pumpswap_pool,
            meteora_pool,
            arbitrage_calculator,
            rpc_client,
            tx_builder,
        })
    }

    fn load_wallet(path: &str) -> Result<Keypair> {
        let data = std::fs::read_to_string(path)?;
        let bytes: Vec<u8> = serde_json::from_str(&data)?;
        Ok(Keypair::from_bytes(&bytes)?)
    }

    async fn initialize_state(&mut self) -> Result<()> {
        info!("Initializing pool state from RPC...");
        
        let (pumpswap, meteora) = self.rpc_client.fetch_all_pools()?;
        
        *self.pumpswap_pool.lock().unwrap() = pumpswap;
        *self.meteora_pool.lock().unwrap() = meteora;
        
        info!("Pool state initialized successfully");
        Ok(())
    }

    fn check_arbitrage(&self) -> Result<()> {
        let pumpswap = self.pumpswap_pool.lock().unwrap().clone();
        let meteora = self.meteora_pool.lock().unwrap().clone();
        
        match self.arbitrage_calculator.find_best_opportunity(&pumpswap, &meteora)? {
            Some(opportunity) => {
                info!("ARBITRAGE OPPORTUNITY FOUND!");
                let formatted = self.arbitrage_calculator.format_opportunity(&opportunity);
                println!("\n{}\n", formatted);
                
                self.write_trade_to_file(&opportunity)?;
                
                if self.config.execute_trades && opportunity.is_profitable() {
                    if let Some(_tx_builder) = &self.tx_builder {
                        info!("Executing arbitrage trade...");
                        warn!("Trade execution not yet fully integrated");
                    } else {
                        warn!("No wallet configured, cannot execute trade");
                    }
                }
            }
            None => {
                info!("No profitable arbitrage now");
            }
        }
        
        Ok(())
    }

    fn write_trade_to_file(&self, opportunity: &arbitrage::ArbitrageOpportunity) -> Result<()> {
        use std::fs::OpenOptions;
        use std::io::Write;
        
        let route = match opportunity.direction {
            arbitrage::ArbitrageDirection::PumpSwapToMeteora => "PumpSwap -> Meteora",
            arbitrage::ArbitrageDirection::MeteoraeToPumpSwap => "Meteora -> PumpSwap",
        };
        
        let trade = serde_json::json!({
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "route": route,
            "input_amount": opportunity.input_amount as f64 / 1_000_000_000.0,
            "token_amount": opportunity.intermediate_tokens,
            "output_amount": opportunity.output_amount as f64 / 1_000_000_000.0,
            "gross_profit": opportunity.gross_profit as f64 / 1_000_000_000.0,
            "net_profit": opportunity.net_profit as f64 / 1_000_000_000.0,
            "tx_signature": null
        });
        
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open("arbitrage_trades.json")?;
            
        writeln!(file, "{}", trade)?;
        info!("Trade written to arbitrage_trades.json");
        
        Ok(())
    }

    fn handle_pool_update(&self, update: PoolUpdate) {
        match update {
            PoolUpdate::PumpSwap(data) => {
                info!("PumpSwap pool updated ({} bytes)", data.len());
            }
            PoolUpdate::Meteora(data) => {
                info!("Meteora pool updated ({} bytes)", data.len());
            }
        }
        
        if let Err(e) = self.check_arbitrage() {
            warn!("Error checking arbitrage: {}", e);
        }
    }

    async fn start_monitoring(&self) -> Result<()> {
        if let Some(endpoint) = &self.config.yellowstone_endpoint {
            info!("Starting Yellowstone gRPC monitoring...");
            
            let stream = YellowstoneStream::new(
                endpoint.clone(),
                self.config.yellowstone_token.clone(),
            );
            
            let mut rx = stream.start_streaming().await?;
            
            info!("Listening for pool updates...");
            
            while let Some(update) = rx.recv().await {
                self.handle_pool_update(update);
            }
        } else {
            warn!("No Yellowstone endpoint configured, using RPC polling");
            info!("Starting continuous monitoring with 10-second intervals...");
            
            let mut interval = tokio::time::interval(Duration::from_secs(10));
            loop {
                interval.tick().await;
                
                match self.rpc_client.fetch_all_pools() {
                    Ok((pumpswap, meteora)) => {
                        *self.pumpswap_pool.lock().unwrap() = pumpswap;
                        *self.meteora_pool.lock().unwrap() = meteora;
                        
                        if let Err(e) = self.check_arbitrage() {
                            warn!("Error checking arbitrage: {}", e);
                        }
                    }
                    Err(e) => {
                        warn!("Error fetching pool state: {}", e);
                    }
                }
            }
        }
        
        Ok(())
    }

    async fn run(mut self) -> Result<()> {
        self.initialize_state().await?;

        info!("Performing initial arbitrage check...");
        self.check_arbitrage()?;

        self.start_monitoring().await?;
        
        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    info!("starting bot");
    info!("monitoring PumpSwap - Meteora");
    
    let mut config = Config::default();

    if let Ok(rpc_url) = std::env::var("RPC_URL") {
        config.rpc_url = rpc_url;
    }
    if let Ok(endpoint) = std::env::var("YELLOWSTONE_ENDPOINT") {
        config.yellowstone_endpoint = Some(endpoint);
    }
    if let Ok(token) = std::env::var("YELLOWSTONE_TOKEN") {
        config.yellowstone_token = Some(token);
    }
    if let Ok(wallet_path) = std::env::var("WALLET_PATH") {
        config.wallet_path = Some(wallet_path);
    }
    if let Ok(execute) = std::env::var("EXECUTE_TRADES") {
        config.execute_trades = execute.to_lowercase() == "true";
    }
    
    info!("Configuration:");
    info!("  rpc url: {}", config.rpc_url);
    info!("  yellowstone: {}", config.yellowstone_endpoint.as_ref().unwrap_or(&"disabled".to_string()));
    info!("  execute: {}", config.execute_trades);
    
    let app = App::new(config)?;
    app.run().await?;
    
    Ok(())
}

