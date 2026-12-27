# Contributing

Thanks for helping build adashe-contracts.

## Getting started

1. Pick an open issue and ask to be assigned before you start.
2. Fork the repo and create a branch from `main`.
3. Make your change and add tests.

## Before opening a PR

```bash
cargo fmt --all
cargo test
stellar contract build
```

Requires the `wasm32v1-none` target and Stellar CLI v30+.

## Pull requests

- Link the issue in the description, e.g. `Closes #1`.
- Keep each PR focused on one issue.
- Explain what changed and how you tested it.
- CI must pass.

## Stellar Wave

If an issue carries the Stellar Wave label, apply for it through the Drips Wave app.
