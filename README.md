# adashe-contracts

Rotating savings groups (Adashe/ROSCA) built with Soroban smart contracts on Stellar.

> **Status:** early development. Testnet only. Not audited.

## Testnet deployment

Contract ID: `CC3FRWTLQ32C4DYUXVEL3RICCPEJXEUXT5FTQQHVV7G5OZ5MI7BJA6ZI`

Demo group: 3 members, 10 XLM per round, 7-day period.

[View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CC3FRWTLQ32C4DYUXVEL3RICCPEJXEUXT5FTQQHVV7G5OZ5MI7BJA6ZI)

## How it works

1. A group is deployed with a token, contribution amount, size (2-20) and round period in seconds.
2. Members join until the group is full, which starts the first round.
3. Each round, every member contributes before the deadline.
4. Once all have paid, `payout` sends the pot to the next member in join order and starts a new round.
5. If the deadline passes before all have paid, the group stops and payers of that round can claim a refund.

## Contract functions

| Function | Description |
|---|---|
| `join(member)` | Join the group |
| `contribute(member)` | Pay into the current round |
| `payout()` | Send the pot to this round's recipient |
| `refund(member)` | Reclaim a payment after a missed deadline |
| `members()` / `paid()` / `round()` / `deadline()` | Read group state |

## Development

Requires Rust with the `wasm32v1-none` target and Stellar CLI v30+.

```bash
cargo test
stellar contract build
```

## Known limitations

- Refunds cover the current round only. A member who already received the pot can still stop paying.
- No events are emitted yet.
- One group per contract deployment.

## License

MIT
