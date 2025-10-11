use ethers::{
    prelude::*,
    types::{TransactionRequest, U256},
    utils::format_units,
};
use std::time::{Duration, Instant};
use colored::*;

#[derive(Debug, Clone)]
struct SpamResult {
    tx_id: usize,
    gas_price_gwei: f64,
    tx_hash: H256,
    sent_at: Instant,
    confirmed_at: Option<Instant>,
    block_number: Option<u64>,
    position_in_block: Option<usize>,
}

impl SpamResult {
    fn confirmation_time(&self) -> Option<Duration> {
        self.confirmed_at.map(|confirmed| confirmed.duration_since(self.sent_at))
    }
}

fn print_separator() {
    println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".cyan());
}

fn print_header(text: &str) {
    println!("\n{}", text.bold().green());
    print_separator();
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("\n{}", "💣 Transaction Spam Test".bold().red());
    println!("{}", "Testing gas price priority with multiple transactions".dimmed());
    
    // Configuration
    let rpc_url = "https://rpc-data.oorthnexus.xyz";
    let provider = Provider::<Http>::try_from(rpc_url)?;
    
    print_header("⚙️  Configuration:");
    
    // Get from env
    let private_key = std::env::var("PRIVATE_KEY")
        .expect("❌ PRIVATE_KEY not set");
    let recipient = std::env::var("RECIPIENT_ADDRESS")
        .expect("❌ RECIPIENT_ADDRESS not set");
    
    // Spam config
    let tx_count_slow: usize = std::env::var("TX_COUNT_SLOW")
        .unwrap_or_else(|_| "5".to_string())
        .parse()
        .unwrap_or(5);
    
    let tx_count_fast: usize = std::env::var("TX_COUNT_FAST")
        .unwrap_or_else(|_| "5".to_string())
        .parse()
        .unwrap_or(5);
    
    println!("RPC URL        : {}", rpc_url);
    println!("Slow TX Count  : {}", tx_count_slow);
    println!("Fast TX Count  : {}", tx_count_fast);
    println!("Total TXs      : {}", tx_count_slow + tx_count_fast);
    
    // Setup wallet
    let wallet: LocalWallet = private_key.parse::<LocalWallet>()?
        .with_chain_id(982025u64);
    
    let client = SignerMiddleware::new(provider.clone(), wallet);
    let sender_address = client.address();
    
    println!("Sender         : {:?}", sender_address);
    println!("Recipient      : {}", recipient);
    
    // Get gas prices
    print_header("⛽ Gas Prices:");
    let base_gas_price = provider.get_gas_price().await?;
    let base_gwei = format_units(base_gas_price, "gwei")?.parse::<f64>()?;
    
    let min_gas = U256::from(500_000_000_000u64);
    let slow_gas = base_gas_price.max(min_gas);
    
    // Fix: Explicit type annotation for arithmetic
    let fast_gas = {
        let multiplied = base_gas_price.saturating_mul(U256::from(120)) / U256::from(100);
        let min_fast = min_gas.saturating_mul(U256::from(120)) / U256::from(100);
        multiplied.max(min_fast)
    };
    
    println!("Current        : {:.2} Gwei", base_gwei);
    println!("Slow (Normal)  : {} Gwei", format_units(slow_gas, "gwei")?);
    println!("Fast (Priority): {} Gwei", format_units(fast_gas, "gwei")?);
    
    // Check balance
    let balance = provider.get_balance(sender_address, None).await?;
    let balance_oxt = format_units(balance, "ether")?.parse::<f64>()?;
    
    let total_txs = tx_count_slow + tx_count_fast;
    let estimated_cost = (total_txs as f64) * 0.011; // ~0.011 OXT per tx
    
    println!("\n💰 Balance Check:");
    println!("Current Balance: {:.6} OXT", balance_oxt);
    println!("Estimated Cost : {:.6} OXT", estimated_cost);
    
    if balance_oxt < estimated_cost {
        println!("{}", "❌ Insufficient balance!".red());
        return Ok(());
    }
    
    print_header("⚠️  WARNING:");
    println!("This will send {} transactions to the network!", total_txs);
    println!("Estimated cost: ~{:.6} OXT", estimated_cost);
    println!("\nType 'yes' to continue:");
    
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    
    if input.trim().to_lowercase() != "yes" {
        println!("❌ Aborted by user");
        return Ok(());
    }
    
    // Prepare transactions
    let amount = U256::from(1000); // 1000 wei (negligible)
    let recipient_addr: Address = recipient.parse()?;
    let mut results: Vec<SpamResult> = Vec::new();
    
    print_header("🚀 Sending Transactions:");
    
    let start_time = Instant::now();
    
    // Send SLOW transactions
    println!("\n📤 Sending {} SLOW transactions...", tx_count_slow);
    for i in 0..tx_count_slow {
        let tx = TransactionRequest::new()
            .to(recipient_addr)
            .value(amount)
            .gas_price(slow_gas)
            .gas(21000);
        
        match client.send_transaction(tx, None).await {
            Ok(pending) => {
                let hash = pending.tx_hash();
                results.push(SpamResult {
                    tx_id: i,
                    gas_price_gwei: format_units(slow_gas, "gwei")?.parse()?,
                    tx_hash: hash,
                    sent_at: Instant::now(),
                    confirmed_at: None,
                    block_number: None,
                    position_in_block: None,
                });
                print!(".");
                std::io::Write::flush(&mut std::io::stdout())?;
            }
            Err(e) => {
                println!("\n❌ Error sending slow TX {}: {}", i, e);
            }
        }
        
        // Small delay to avoid nonce issues
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    
    println!(" ✅ Sent {} slow TXs", tx_count_slow);
    
    // Small gap
    tokio::time::sleep(Duration::from_millis(500)).await;
    
    // Send FAST transactions
    println!("\n📤 Sending {} FAST transactions...", tx_count_fast);
    for i in 0..tx_count_fast {
        let tx = TransactionRequest::new()
            .to(recipient_addr)
            .value(amount)
            .gas_price(fast_gas)
            .gas(21000);
        
        match client.send_transaction(tx, None).await {
            Ok(pending) => {
                let hash = pending.tx_hash();
                results.push(SpamResult {
                    tx_id: tx_count_slow + i,
                    gas_price_gwei: format_units(fast_gas, "gwei")?.parse()?,
                    tx_hash: hash,
                    sent_at: Instant::now(),
                    confirmed_at: None,
                    block_number: None,
                    position_in_block: None,
                });
                print!(".");
                std::io::Write::flush(&mut std::io::stdout())?;
            }
            Err(e) => {
                println!("\n❌ Error sending fast TX {}: {}", i, e);
            }
        }
        
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    
    println!(" ✅ Sent {} fast TXs", tx_count_fast);
    
    let send_duration = start_time.elapsed();
    println!("\n⏱️  All transactions sent in {:.2}s", send_duration.as_secs_f64());
    
    print_header("⏳ Monitoring Confirmations:");
    println!("Waiting up to 120 seconds...\n");
    
    // Monitor confirmations
    let monitor_start = Instant::now();
    let mut confirmed_count = 0;
    let mut last_update = Instant::now();
    
    while confirmed_count < results.len() && monitor_start.elapsed() < Duration::from_secs(120) {
        for result in results.iter_mut() {
            if result.confirmed_at.is_none() {
                if let Ok(Some(receipt)) = provider.get_transaction_receipt(result.tx_hash).await {
                    result.confirmed_at = Some(Instant::now());
                    result.block_number = receipt.block_number.map(|n| n.as_u64());
                    
                    // Fix: Convert U64 to usize properly
                    result.position_in_block = receipt.transaction_index.as_u64().try_into().ok();
                    
                    confirmed_count += 1;
                }
            }
        }
        
        // Print progress every 2 seconds
        if last_update.elapsed() > Duration::from_secs(2) {
            println!(
                "⏳ Confirmed: {}/{} ({:.0}%)",
                confirmed_count,
                results.len(),
                (confirmed_count as f64 / results.len() as f64) * 100.0
            );
            last_update = Instant::now();
        }
        
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    
    println!("\n✅ Final: {}/{} transactions confirmed", confirmed_count, results.len());
    
    // Analysis
    print_header("📊 Detailed Results:");
    
    // Sort by block number
    let mut sorted_results = results.clone();
    sorted_results.sort_by(|a, b| {
        match (a.block_number, b.block_number) {
            (Some(block_a), Some(block_b)) => {
                if block_a == block_b {
                    a.position_in_block.cmp(&b.position_in_block)
                } else {
                    block_a.cmp(&block_b)
                }
            }
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
    });
    
    println!("\n┌────────┬────────────┬──────────────┬──────────┬──────────┐");
    println!("│ TX ID  │ Gas Price  │ Block Number │ Position │ Time     │");
    println!("├────────┼────────────┼──────────────┼──────────┼──────────┤");
    
    for result in sorted_results.iter() {
        let block_str = result.block_number
            .map(|n| n.to_string())
            .unwrap_or_else(|| "Pending".to_string());
        
        let pos_str = result.position_in_block
            .map(|p| p.to_string())
            .unwrap_or_else(|| "-".to_string());
        
        let time_str = result.confirmation_time()
            .map(|t| format!("{:.2}s", t.as_secs_f64()))
            .unwrap_or_else(|| "-".to_string());
        
        let icon = if result.gas_price_gwei >= 600.0 { "🚀" } else { "🐢" };
        
        println!(
            "│ {} {:>4} │ {:>7.0} Gwei │ {:>12} │ {:>8} │ {:>8} │",
            icon,
            result.tx_id,
            result.gas_price_gwei,
            block_str,
            pos_str,
            time_str
        );
    }
    
    println!("└────────┴────────────┴──────────────┴──────────┴──────────┘");
    
    // Statistical Analysis
    print_header("📈 Statistical Analysis:");
    
    let slow_txs: Vec<_> = results.iter().filter(|r| r.gas_price_gwei < 600.0).collect();
    let fast_txs: Vec<_> = results.iter().filter(|r| r.gas_price_gwei >= 600.0).collect();
    
    let slow_confirmed: Vec<_> = slow_txs.iter().filter(|r| r.confirmed_at.is_some()).collect();
    let fast_confirmed: Vec<_> = fast_txs.iter().filter(|r| r.confirmed_at.is_some()).collect();
    
    println!("\nConfirmation Rates:");
    println!("  Slow: {}/{} ({:.0}%)", 
        slow_confirmed.len(), 
        slow_txs.len(),
        if slow_txs.is_empty() { 0.0 } else { (slow_confirmed.len() as f64 / slow_txs.len() as f64) * 100.0 }
    );
    println!("  Fast: {}/{} ({:.0}%)", 
        fast_confirmed.len(), 
        fast_txs.len(),
        if fast_txs.is_empty() { 0.0 } else { (fast_confirmed.len() as f64 / fast_txs.len() as f64) * 100.0 }
    );
    
    // Average confirmation time
    let slow_avg_time: f64 = if slow_confirmed.is_empty() {
        0.0
    } else {
        slow_confirmed.iter()
            .filter_map(|r| r.confirmation_time())
            .map(|d| d.as_secs_f64())
            .sum::<f64>() / slow_confirmed.len() as f64
    };
    
    let fast_avg_time: f64 = if fast_confirmed.is_empty() {
        0.0
    } else {
        fast_confirmed.iter()
            .filter_map(|r| r.confirmation_time())
            .map(|d| d.as_secs_f64())
            .sum::<f64>() / fast_confirmed.len() as f64
    };
    
    println!("\nAverage Confirmation Time:");
    println!("  Slow: {:.2}s", slow_avg_time);
    println!("  Fast: {:.2}s", fast_avg_time);
    
    if fast_avg_time > 0.0 && slow_avg_time > 0.0 {
        let speedup = ((slow_avg_time - fast_avg_time) / slow_avg_time) * 100.0;
        println!("  Speedup: {:.1}%", speedup);
    }
    
    // Block distribution
    let slow_blocks: Vec<u64> = slow_confirmed.iter()
        .filter_map(|r| r.block_number)
        .collect();
    
    let fast_blocks: Vec<u64> = fast_confirmed.iter()
        .filter_map(|r| r.block_number)
        .collect();
    
    if !slow_blocks.is_empty() && !fast_blocks.is_empty() {
        let slow_min = *slow_blocks.iter().min().unwrap();
        let slow_max = *slow_blocks.iter().max().unwrap();
        let fast_min = *fast_blocks.iter().min().unwrap();
        let fast_max = *fast_blocks.iter().max().unwrap();
        
        println!("\nBlock Range:");
        println!("  Slow: {} - {} (span: {})", slow_min, slow_max, slow_max.saturating_sub(slow_min));
        println!("  Fast: {} - {} (span: {})", fast_min, fast_max, fast_max.saturating_sub(fast_min));
    }
    
    print_header("🔍 Conclusion:");
    
    // Determine if gas price matters
    if fast_avg_time > 0.0 && slow_avg_time > 0.0 && fast_avg_time < slow_avg_time * 0.9 {
        println!("✅ {}", "Gas price SIGNIFICANTLY affects confirmation time!".green().bold());
        println!("   Fast transactions were ~{:.0}% faster", 
            ((slow_avg_time - fast_avg_time) / slow_avg_time) * 100.0
        );
        println!("\n💡 Recommendation:");
        println!("   Use 2-tier gas price system:");
        println!("   - Normal: 500 Gwei (standard speed)");
        println!("   - Fast: 600 Gwei (priority, faster confirmation)");
    } else if fast_avg_time == 0.0 || slow_avg_time == 0.0 || (fast_avg_time - slow_avg_time).abs() < 0.5 {
        println!("⚠️  {}", "Gas price does NOT significantly affect confirmation time".yellow().bold());
        println!("   Average times are similar");
        println!("\n💡 Recommendation:");
        println!("   Use single gas price:");
        println!("   - Standard: 500 Gwei (minimum required)");
        println!("   - Save users money by not offering 'Fast' option");
    } else {
        println!("🤔 {}", "Results are inconclusive".yellow().bold());
        println!("   Run test again with more transactions");
    }
    
    println!();
    
    Ok(())
}
