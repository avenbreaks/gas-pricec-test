use ethers::{
    prelude::*,
    types::{TransactionRequest, U256},
    utils::format_units,
};
use std::time::{Duration, Instant};
use colored::*;

// Struct untuk tracking transaction
#[derive(Debug, Clone)]
struct TestTransaction {
    speed: String,
    gas_price_gwei: f64,
    tx_hash: Option<H256>,
    sent_at: Option<Instant>,
    confirmed_at: Option<Instant>,
    block_number: Option<u64>,
}

impl TestTransaction {
    fn new(speed: &str, gas_price_gwei: f64) -> Self {
        Self {
            speed: speed.to_string(),
            gas_price_gwei,
            tx_hash: None,
            sent_at: None,
            confirmed_at: None,
            block_number: None,
        }
    }
    
    fn confirmation_time(&self) -> Option<Duration> {
        if let (Some(sent), Some(confirmed)) = (self.sent_at, self.confirmed_at) {
            Some(confirmed.duration_since(sent))
        } else {
            None
        }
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
    println!("\n{}", "🧪 Gas Price Priority Test".bold().cyan());
    println!("{}", "Testing transaction confirmation order".dimmed());
    
    // Setup
    let rpc_url = "https://rpc-data.oorthnexus.xyz";
    let provider = Provider::<Http>::try_from(rpc_url)?;
    
    // !!! PENTING: Ganti dengan private key test wallet !!!
    // Jangan gunakan wallet utama, gunakan wallet test dengan saldo kecil
    println!("\n⚠️  {}", "SETUP REQUIRED:".bold().yellow());
    println!("1. Set environment variable: PRIVATE_KEY");
    println!("2. Set environment variable: RECIPIENT_ADDRESS");
    println!("3. Ensure test wallet has enough OXT for 3 transactions");
    println!("   Estimated cost: ~0.032 OXT (0.01 * 3 + buffer)\n");
    
    let private_key = std::env::var("PRIVATE_KEY")
        .expect("❌ PRIVATE_KEY not set. Use: export PRIVATE_KEY=0x...");
    
    let recipient = std::env::var("RECIPIENT_ADDRESS")
        .expect("❌ RECIPIENT_ADDRESS not set. Use: export RECIPIENT_ADDRESS=0x...");
    
    // Create wallet
    let wallet: LocalWallet = private_key.parse::<LocalWallet>()?
        .with_chain_id(982025u64); // OorthNexus chain ID
    
    let client = SignerMiddleware::new(provider.clone(), wallet);
    let sender_address = client.address();
    
    print_header("📋 Test Configuration:");
    println!("RPC URL    : {}", rpc_url);
    println!("Chain ID   : {}", 982025);
    println!("Sender     : {:?}", sender_address);
    println!("Recipient  : {}", recipient);
    
    // Get current gas price
    print_header("⛽ Current Network Gas Price:");
    let base_gas_price = provider.get_gas_price().await?;
    let base_gwei = format_units(base_gas_price, "gwei")?;
    println!("Base Price : {} Gwei", base_gwei);
    println!("⚠️  Minimum  : 500 Gwei (enforced by node)");

    let min_gas_price = U256::from(500_000_000_000u64); // 500 Gwei
    
    // Calculate test gas prices
    let slow_gas_price = if base_gas_price < min_gas_price {
    	min_gas_price
    } else {
    	let calculated = base_gas_price * 90 / 100;
    	if calculated < min_gas_price {
    		min_gas_price
    	} else {
    		calculated
    	}
    };
    
    let normal_gas_price = if base_gas_price < min_gas_price {
    	min_gas_price
    } else {
    	base_gas_price
    };
    
    let fast_gas_price = if base_gas_price < min_gas_price {
    	min_gas_price * 120 / 100
    } else {
    	base_gas_price * 120 / 100
    };
    
    print_header("🎯 Test Gas Prices (Adjusted for Minimum):");
    println!("🐢 Slow   : {} Gwei", format_units(slow_gas_price, "gwei")?);
    println!("⚡ Normal : {} Gwei", format_units(normal_gas_price, "gwei")?);
    println!("🚀 Fast   : {} Gwei", format_units(fast_gas_price, "gwei")?);
    
    // Check balance
    let balance = provider.get_balance(sender_address, None).await?;
    let balance_oxt = format_units(balance, "ether")?;
    println!("\n💰 Wallet Balance: {} OXT", balance_oxt);
    
    if balance < U256::from(50_000_000_000_000_000u64) { // 0.05 OXT
        println!("{}", "❌ Insufficient balance! Need at least 0.05 OXT".red());
        return Ok(());
    }
    
    // Prepare transactions
    let amount = U256::from(1000); // Send 1000 wei (very small amount)
    let recipient_addr: Address = recipient.parse()?;
    
    let mut transactions = vec![
        TestTransaction::new("Slow", format_units(slow_gas_price, "gwei")?.parse()?),
        TestTransaction::new("Normal", format_units(normal_gas_price, "gwei")?.parse()?),
        TestTransaction::new("Fast", format_units(fast_gas_price, "gwei")?.parse()?),
    ];
    
    print_header("🚀 Sending Transactions:");
    println!("Amount per TX: {} wei (negligible)", amount);
    println!();
    
    // Confirm before sending
    println!("{}", "⚠️  Press Enter to send 3 test transactions...".yellow());
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    
    // Send transaction 1: Slow
    println!("📤 Sending {} transaction...", "Slow".blue());
    let tx1 = TransactionRequest::new()
        .to(recipient_addr)
        .value(amount)
        .gas_price(slow_gas_price)
        .gas(21000);
    
    let pending_tx1 = client.send_transaction(tx1, None).await?;
    transactions[0].tx_hash = Some(pending_tx1.tx_hash());
    transactions[0].sent_at = Some(Instant::now());
    println!("   Hash: {:?}", pending_tx1.tx_hash());
    
    tokio::time::sleep(Duration::from_millis(500)).await;
    
    // Send transaction 2: Normal
    println!("📤 Sending {} transaction...", "Normal".yellow());
    let tx2 = TransactionRequest::new()
        .to(recipient_addr)
        .value(amount)
        .gas_price(normal_gas_price)
        .gas(21000);
    
    let pending_tx2 = client.send_transaction(tx2, None).await?;
    transactions[1].tx_hash = Some(pending_tx2.tx_hash());
    transactions[1].sent_at = Some(Instant::now());
    println!("   Hash: {:?}", pending_tx2.tx_hash());
    
    tokio::time::sleep(Duration::from_millis(500)).await;
    
    // Send transaction 3: Fast
    println!("📤 Sending {} transaction...", "Fast".green());
    let tx3 = TransactionRequest::new()
        .to(recipient_addr)
        .value(amount)
        .gas_price(fast_gas_price)
        .gas(21000);
    
    let pending_tx3 = client.send_transaction(tx3, None).await?;
    transactions[2].tx_hash = Some(pending_tx3.tx_hash());
    transactions[2].sent_at = Some(Instant::now());
    println!("   Hash: {:?}", pending_tx3.tx_hash());
    
    print_header("⏳ Waiting for confirmations...");
    println!("This may take 10-30 seconds...\n");
    
    // Wait and track confirmations
    let mut confirmed_count = 0;
    let max_wait = Duration::from_secs(60);
    let start = Instant::now();
    
    while confirmed_count < 3 && start.elapsed() < max_wait {
        for tx in transactions.iter_mut() {
            if tx.confirmed_at.is_none() {
                if let Some(hash) = tx.tx_hash {
                    if let Ok(Some(receipt)) = provider.get_transaction_receipt(hash).await {
                        tx.confirmed_at = Some(Instant::now());
                        tx.block_number = receipt.block_number.map(|n| n.as_u64());
                        confirmed_count += 1;
                        
                        let time = tx.confirmation_time().unwrap();
                        println!(
                            "✅ {} confirmed in {:.2}s (Block: {})",
                            tx.speed.bold(),
                            time.as_secs_f64(),
                            tx.block_number.unwrap_or(0)
                        );
                    }
                }
            }
        }
        
        tokio::time::sleep(Duration::from_millis(1000)).await;
    }
    
    // Print results
    print_header("📊 Test Results:");
    
    println!("\n┌──────────┬────────────┬─────────────┬──────────────┐");
    println!("│ Speed    │ Gas Price  │ Confirm Time│ Block Number │");
    println!("├──────────┼────────────┼─────────────┼──────────────┤");
    
    for tx in transactions.iter() {
        let time_str = if let Some(time) = tx.confirmation_time() {
            format!("{:.2}s", time.as_secs_f64())
        } else {
            "Pending".to_string()
        };
        
        let block_str = tx.block_number
            .map(|n| n.to_string())
            .unwrap_or_else(|| "-".to_string());
        
        let icon = match tx.speed.as_str() {
            "Slow" => "🐢",
            "Normal" => "⚡",
            "Fast" => "🚀",
            _ => "",
        };
        
        println!(
            "│ {} {:<6} │ {:>7.2} Gwei │ {:>11} │ {:>12} │",
            icon,
            tx.speed,
            tx.gas_price_gwei,
            time_str,
            block_str
        );
    }
    
    println!("└──────────┴────────────┴─────────────┴──────────────┘\n");
    
    // Analysis
    print_header("🔍 Analysis:");
    
    // Sort by confirmation time
    let mut sorted_txs = transactions.clone();
    sorted_txs.sort_by(|a, b| {
        match (a.confirmation_time(), b.confirmation_time()) {
            (Some(t_a), Some(t_b)) => t_a.cmp(&t_b),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
    });
    
    println!("Confirmation Order:");
    for (i, tx) in sorted_txs.iter().enumerate() {
        if tx.confirmed_at.is_some() {
            println!("  {}. {} ({} Gwei)", i + 1, tx.speed, tx.gas_price_gwei);
        }
    }
    
    // Check if gas price matters
    let fast_first = sorted_txs.first().map(|t| t.speed.as_str()) == Some("Fast");
    let slow_last = sorted_txs.last().map(|t| t.speed.as_str()) == Some("Slow");
    
    println!();
    if fast_first && slow_last {
        println!("✅ {}", "Gas price DOES affect transaction priority!".green().bold());
        println!("   Higher gas price = Faster confirmation");
        println!("   Recommendation: Keep 3-tier gas price system (Slow/Normal/Fast)");
    } else if sorted_txs[0].speed == sorted_txs[1].speed && sorted_txs[1].speed == sorted_txs[2].speed {
        println!("⚠️  {}", "All transactions confirmed at same time!".yellow().bold());
        println!("   Gas price may NOT affect priority");
        println!("   Recommendation: Use single gas price option");
    } else {
        println!("🤔 {}", "Results are inconclusive".yellow().bold());
        println!("   Run test multiple times to confirm pattern");
    }
    
    // Print transaction links
    print_header("🔗 Transaction Links:");
    for tx in transactions.iter() {
        if let Some(hash) = tx.tx_hash {
            println!(
                "{} {}: https://explorer.oorthnexus.xyz/tx/{:?}",
                match tx.speed.as_str() {
                    "Slow" => "🐢",
                    "Normal" => "⚡",
                    "Fast" => "🚀",
                    _ => "",
                },
                tx.speed,
                hash
            );
        }
    }
    
    println!();
    
    Ok(())
}
