# rustquty-example

Example repository demonstrating how to use [rustquty](https://github.com/enrell/rustquty)
to gate pull requests on Rust code quality.

## How this repo is set up

1. `quality/baseline.json` — committed ratchet baseline, generated with `rustquty qa`
2. `.github/workflows/rustquty.yml` — generated with `rustquty ci`
3. `deny.toml` — cargo-deny license/ban policy (required: without it cargo-deny's
   default config rejects every license, including MIT)

On every pull request and push, the workflow installs rustquty and runs
`rustquty qa`. The check fails when the gate fails.

## Try it yourself

```bash
cargo install rustquty
rustquty qa     # scan + gate locally
```

## The demo pull requests

- `demo/clean-improvement` — a well-tested function: the quality check passes
- `demo/regression` — clippy warnings and a complex function: the quality check fails
