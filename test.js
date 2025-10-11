// gas-calculator.js

// Fungsi convert hex ke decimal
function hexToDec(hex) {
  return parseInt(hex, 16);
}

// Fungsi convert wei ke gwei
function weiToGwei(wei) {
  return wei / 1000000000;
}

// Fungsi hitung gas price
function calculateGasPrices(baseGasPriceWei) {
  const slow = Math.floor(baseGasPriceWei * 0.8);    // 80% dari base
  const normal = baseGasPriceWei;                     // 100% dari base
  const fast = Math.floor(baseGasPriceWei * 1.2);    // 120% dari base
  
  return {
    slow: {
      wei: slow,
      gwei: weiToGwei(slow)
    },
    normal: {
      wei: normal,
      gwei: weiToGwei(normal)
    },
    fast: {
      wei: fast,
      gwei: weiToGwei(fast)
    }
  };
}

// Fungsi hitung transaction fee
function calculateFee(gasPriceWei, gasLimit = 21000) {
  const feeWei = gasPriceWei * gasLimit;
  const feeEth = feeWei / 1e18;
  
  return {
    wei: feeWei,
    eth: feeEth.toFixed(6)
  };
}

// Main function
async function main() {
  try {
    // Fetch gas price dari node
    const response = await fetch('https://rpc-data.oorthnexus.xyz', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        jsonrpc: '2.0',
        method: 'eth_gasPrice',
        params: [],
        id: 1
      })
    });
    
    const data = await response.json();
    const baseGasPriceWei = hexToDec(data.result);
    
    console.log('\n📊 Gas Price dari Node:');
    console.log('━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━');
    console.log('Base:', weiToGwei(baseGasPriceWei), 'Gwei');
    console.log('Hex:', data.result);
    
    // Hitung estimasi
    const prices = calculateGasPrices(baseGasPriceWei);
    
    console.log('\n⚡ Estimasi Gas Price:');
    console.log('━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━');
    console.log('🐢 Slow  :', prices.slow.gwei, 'Gwei');
    console.log('⚡ Normal:', prices.normal.gwei, 'Gwei');
    console.log('🚀 Fast  :', prices.fast.gwei, 'Gwei');
    
    // Hitung biaya transaksi
    console.log('\n💰 Estimasi Biaya Transfer (21000 gas):');
    console.log('━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━');
    console.log('🐢 Slow  :', calculateFee(prices.slow.wei).eth, 'OXT');
    console.log('⚡ Normal:', calculateFee(prices.normal.wei).eth, 'OXT');
    console.log('🚀 Fast  :', calculateFee(prices.fast.wei).eth, 'OXT');
    console.log('');
    
  } catch (error) {
    console.error('❌ Error:', error.message);
  }
}

// Run
main();
