# adashe-contracts

Rotating savings groups (Adashe/ROSCA) built with Soroban smart contracts on Stellar.

> **Status:** early development. Testnet only. Not audited.

## How it works

1. A group is deployed with a token, a fixed contribution amount and a size (2-20).
2. Members join until the group is full.
3. Each round, every member contributes the same amount.
4. Once all have paid, `payout` sends the pot to the next member in join order.
5. The cycle ends when every member has received the pot once.

## Contract functions

| Function | Description |
|---|---|
| `join(member)` | Join the group |
| `contribute(member)` | Pay into the current round |
| `payout()` | Send the pot to this round's recipient |
| `members()` / `paid()` / `round()` | Read group state |

## Development

Requires Rust with the `wasm32v1-none` target and Stellar CLI v30+.

```bash
cargo test
stellar contract build
```

## Known limitations

- If a member stops paying, funds in that round stay locked.
- No events are emitted yet.
- One group per contract deployment.

## License

MIT
