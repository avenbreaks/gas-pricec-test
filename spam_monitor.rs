use ethers::{prelude::*, utils::format_units};
use std::time::Duration;
use colored::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rpc = "https://rpc-data.oorthnexus.xyz";
    let provider = Provider::<Http>::try_from(rpc)?;
    
    println!("{}", "📊 Real-time Block Monitor".bold().cyan());
    println!("{}", "Watching for your transactions...\n".dimmed());
    
    let mut last_block: u64 = 0;
    
    loop {
        if let Ok(Some(block)) = provider.get_block(BlockNumber::Latest).await {
            let block_num = block.number.unwrap().as_u64();
            
            if block_num > last_block {
                last_block = block_num;
                
                let tx_count = block.transactions.len();
                let timestamp = chrono::DateTime::from_timestamp(block.timestamp.as_u64() as i64, 0);
                
                println!(
                    "{} Block {} - {} TXs - {}",
                    "📦".bold(),
                    block_num.to_string().yellow(),
                    tx_count.to_string().cyan(),
                    timestamp.unwrap().format("%H:%M:%S").to_string().dimmed()
                );
                
                // Show gas prices in block
                if !block.transactions.is_empty() {
                    if let Some(first_tx_hash) = block.transactions.first() {
                        if let Ok(Some(tx)) = provider.get_transaction(*first_tx_hash).await {
                            if let Some(gas_price) = tx.gas_price {
                                let gwei = format_units(gas_price, "gwei")?;
                                println!("   ⛽ Gas: {} Gwei", gwei);
                            }
                        }
                    }
                }
            }
        }
        
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
