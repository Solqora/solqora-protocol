# Solqora Protocol

Solana programs for Solqora. Deposit USDC, stake QORA, get API discounts.

## Programs

### `solqora`

```
programs/solqora/src/
    lib.rs       - entrypoint
    deposit.rs   - accept USDC, credit user
    token.rs     - QORA mint and burn
    staking.rs   - stake QORA for discount tiers
    state.rs     - PDA account layouts
```

### Deposit flow

1. User sends USDC to Solqora vault
2. `deposit` instruction credits user balance in program state
3. Solqora Core reads on-chain balance, unlocks API access

### Staking tiers

| QORA staked | Discount |
|-------------|----------|
| 100         | 3%       |
| 1,000       | 5%       |
| 10,000      | 7%       |
| 50,000      | 10%      |
| 100,000     | 12%      |

Discount applies to all model pricing in Solqora Core.

## Build

```bash
anchor build
```

## Deploy (devnet)

```bash
anchor deploy --provider.cluster devnet
```

## Prerequisites

Solana CLI 1.18+, Anchor 0.30+, Rust 1.75+.

## License

MIT
