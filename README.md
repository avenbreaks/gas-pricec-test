## OorthNexus Gas Price Analysis

OorthNexus has a minimum gas price of 500 Gwei enforced by the network. Users can choose between Normal (500 Gwei) and Fast (600 Gwei) options, Fast option provides ~50% faster confirmation for 20% additional cost.

## Real-time Block Monitor
┌─────────────────────────────────┐
│ Transaction Speed               │
├─────────────────────────────────┤
│ ⚡ Normal (Recommended)         │
│    500 Gwei - ~15 seconds       │
│    Cost: 0.0105 OXT             │
├─────────────────────────────────┤
│ 🚀 Fast                         │
│    600 Gwei - ~8 seconds        │
│    Cost: 0.0126 OXT (+20%)      │
└─────────────────────────────────┘

## Test Results (15 transactions spam test)

### Performance:
- **Fast (600 Gwei)**: Average 7.73s confirmation
- **Normal (500 Gwei)**: Average 15.65s confirmation
- **Speedup**: 50.6% faster with Fast option

### Block Production:
- Block time: ~1 second
- Many empty blocks
- Gas price clearly affects inclusion priority

### Recommendation:
✅ Use 2-tier gas price system:
- **Normal**: 500 Gwei (standard speed, ~15s)
- **Fast**: 600 Gwei (priority, ~8s, 20% higher cost)

### Cost Comparison:
- Normal: 0.0105 OXT per transfer
- Fast: 0.0126 OXT per transfer
- Difference: 0.0021 OXT (20% premium for 50% faster)


## Compile 
export PRIVATE_KEY=<0xYourKeys>
export RECIPIENT_ADDRESS=<0xYourAddress>
export TX_COUNT_SLOW=10
export TX_COUNT_FAST=10

cargo build --release


