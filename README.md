# StakePot Smart Contract

No-loss prize pool smart contract for Casper Network built with Odra framework.

## Overview

StakePot is a decentralized savings protocol where:
- Users deposit CSPR and receive cPOT tokens (tickets)
- Deposited CSPR is delegated to validators for staking rewards
- Weekly draws distribute accumulated staking rewards to one lucky winner
- Users can withdraw their principal at any time (after unbonding period)
- Squad feature allows groups to share bonus rewards

## Features

### Core Functions
- **Deposit**: Deposit CSPR to get cPOT tickets (1:1 ratio)
- **Withdraw**: Request withdrawal (14-day unbonding) and claim
- **Prize Draw**: Weekly automated draw using VRF randomness

### Squad System
- Create squads (max 5 members)
- Join via invite codes
- 5% bonus distributed to squad members when one wins

## Contract Structure

```
src/
├── lib.rs          # Module exports
├── stakepot.rs     # Main contract logic
├── cpot_token.rs   # cPOT ticket token
├── types.rs        # Data structures
├── events.rs       # Event definitions
└── errors.rs       # Error types
```

## Building

```bash
# Install Odra
cargo install odra-cli

# Build contracts
odra build

# Run tests
cargo test
```

## Deployment

```bash
# Deploy to testnet
odra deploy --network testnet

# Deploy to mainnet  
odra deploy --network mainnet
```

## Contract Addresses (Testnet)

- StakePot: `hash-xxx...`
- cPOT Token: `hash-xxx...`

## Security

- Non-custodial: Users maintain control of their funds
- Audited: [Link to audit report]
- Time-locked withdrawals: 14-day unbonding period

## License

MIT
# stakepot-contract
