use num_bigint::BigInt;
use reqwest;
use serde::{Deserialize, Serialize};
use colored::*;

// Struct untuk RPC request
#[derive(Serialize)]
struct RpcRequest {
    jsonrpc: String,
    method: String,
    params: Vec<String>,
    id: u32,
}

// Struct untuk RPC response
#[derive(Deserialize, Debug)]
struct RpcResponse {
    result: String,
}

// Struct untuk gas price result
#[derive(Debug)]
struct GasPriceResult {
    wei: BigInt,
    gwei: f64,
}

// Struct untuk fee calculation
#[derive(Debug)]
struct TransactionFee {
	#[allow(dead_code)]
    wei: BigInt,
    oxt: f64,
}

// Gas Price Calculator
struct GasPriceCalculator;

impl GasPriceCalculator {
    // Fetch gas price dari node
    async fn fetch_gas_price(rpc_url: &str) -> Result<BigInt, Box<dyn std::error::Error>> {
        let client = reqwest::Client::new();
        
        let request = RpcRequest {
            jsonrpc: "2.0".to_string(),
            method: "eth_gasPrice".to_string(),
            params: vec![],
            id: 1,
        };
        
        let response = client
            .post(rpc_url)
            .json(&request)
            .send()
            .await?
            .json::<RpcResponse>()
            .await?;
        
        // Convert hex string to BigInt
        let hex_str = response.result.trim_start_matches("0x");
        let gas_price = BigInt::parse_bytes(hex_str.as_bytes(), 16)
            .ok_or("Failed to parse hex")?;
        
        Ok(gas_price)
    }
    
    // Convert wei to gwei
    fn wei_to_gwei(wei: &BigInt) -> f64 {
        let gwei_divisor = BigInt::from(1_000_000_000u64);
        let gwei_bigint = wei / &gwei_divisor;
        gwei_bigint.to_string().parse::<f64>().unwrap_or(0.0)
    }
    
    // Calculate slow, normal, fast prices
    fn calculate_prices(base_gas_price: &BigInt) -> (GasPriceResult, GasPriceResult, GasPriceResult) {
        // Slow: 80% of base
        let slow_wei = base_gas_price * 80 / 100;
        let slow = GasPriceResult {
            gwei: Self::wei_to_gwei(&slow_wei),
            wei: slow_wei,
        };
        
        // Normal: 100% of base
        let normal_wei = base_gas_price.clone();
        let normal = GasPriceResult {
            gwei: Self::wei_to_gwei(&normal_wei),
            wei: normal_wei,
        };
        
        // Fast: 120% of base
        let fast_wei = base_gas_price * 120 / 100;
        let fast = GasPriceResult {
            gwei: Self::wei_to_gwei(&fast_wei),
            wei: fast_wei,
        };
        
        (slow, normal, fast)
    }
    
    // Calculate transaction fee
    fn calculate_fee(gas_price: &BigInt, gas_limit: u64) -> TransactionFee {
        let fee_wei = gas_price * gas_limit;
        
        // Convert to OXT (1 OXT = 10^18 wei)
        let divisor = BigInt::from(10u64).pow(18);
        let oxt = fee_wei.to_string().parse::<f64>().unwrap_or(0.0) / divisor.to_string().parse::<f64>().unwrap_or(1.0);
        
        TransactionFee {
            wei: fee_wei,
            oxt,
        }
    }
}

// Pretty print functions
fn print_separator() {
    println!("{}", "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".cyan());
}

fn print_header(text: &str) {
    println!("\n{}", text.bold().green());
    print_separator();
}

fn print_gas_price(label: &str, emoji: &str, price: &GasPriceResult) {
    println!("{} {:<8}: {:.2} Gwei", emoji, label, price.gwei);
}

fn print_fee(label: &str, emoji: &str, fee: &TransactionFee) {
    println!("{} {:<8}: {:.6} OXT", emoji, label, fee.oxt);
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rpc_url = "https://rpc-data.oorthnexus.xyz";
    
    println!("\n{}", "🚀 OorthNexus Gas Price Calculator".bold().cyan());
    println!("{}", format!("📡 RPC: {}", rpc_url).dimmed());
    
    // Fetch gas price from node
    print_header("📊 Gas Price dari Node:");
    let base_gas_price = GasPriceCalculator::fetch_gas_price(rpc_url).await?;
    let base_gwei = GasPriceCalculator::wei_to_gwei(&base_gas_price);
    
    println!("Base       : {:.2} Gwei", base_gwei);
    println!("Wei        : {}", base_gas_price);
    println!("Hex        : 0x{:x}", base_gas_price);
    
    // Calculate price options
    print_header("⚡ Estimasi Gas Price:");
    let (slow, normal, fast) = GasPriceCalculator::calculate_prices(&base_gas_price);
    
    print_gas_price("Slow", "🐢", &slow);
    print_gas_price("Normal", "⚡", &normal);
    print_gas_price("Fast", "🚀", &fast);
    
    // Calculate transaction fees (21000 gas for simple transfer)
    print_header("💰 Estimasi Biaya Transfer (21000 gas):");
    let gas_limit = 21_000u64;
    
    let slow_fee = GasPriceCalculator::calculate_fee(&slow.wei, gas_limit);
    let normal_fee = GasPriceCalculator::calculate_fee(&normal.wei, gas_limit);
    let fast_fee = GasPriceCalculator::calculate_fee(&fast.wei, gas_limit);
    
    print_fee("Slow", "🐢", &slow_fee);
    print_fee("Normal", "⚡", &normal_fee);
    print_fee("Fast", "🚀", &fast_fee);
    
    // Print comparison table
    print_header("📈 Perbandingan:");
    println!("┌──────────┬────────────┬──────────────┐");
    println!("│ Speed    │ Gas Price  │ TX Fee       │");
    println!("├──────────┼────────────┼──────────────┤");
    println!("│ 🐢 Slow  │ {:>7.2} Gwei │ {:.6} OXT │", slow.gwei, slow_fee.oxt);
    println!("│ ⚡ Normal │ {:>7.2} Gwei │ {:.6} OXT │", normal.gwei, normal_fee.oxt);
    println!("│ 🚀 Fast   │ {:>7.2} Gwei │ {:.6} OXT │", fast.gwei, fast_fee.oxt);
    println!("└──────────┴────────────┴──────────────┘\n");
    
    // Print Rust code recommendation
    print_header("💡 Rekomendasi untuk chain_evm.rs:");
    println!("Self::OorthNexus => {}_000_000_000,  // {} Gwei", base_gwei as u64, base_gwei);
    println!();
    
    Ok(())
}
