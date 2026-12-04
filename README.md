# rustquty-example

Example repository demonstrating how to use [rustquty](https://github.com/enrell/rustquty)
to gate pull requests on Rust code quality.

## How this repo is set up

| File | Purpose |
|------|---------|
| `.github/workflows/rustquty.yml` | Generated with `rustquty ci` — runs the quality gate on every PR and push |
| `quality/baseline.json` | Committed ratchet baseline, generated with `rustquty qa` |
| `rustquty.toml` | Absolute thresholds (complexity, size, coverage floor, clippy zero-warning policy) |
| `deny.toml` | cargo-deny license/ban policy |
| `.gitignore` | Ignores `target/` and the regenerated scan artifacts |

## Lessons baked into this setup

1. **Commit `quality/baseline.json`.** Without it every CI run bootstraps the
   baseline from itself and the gate always passes.
2. **Ignore the scan artifacts.** `quality/metricsSummary.json` and
   `quality/qualityReport.json` are rewritten on every scan; tracking them
   produces constant merge noise. Only the baseline belongs in git.
3. **Ship a `deny.toml`.** cargo-deny's default config allows *no* licenses at
   all — every crate, including MIT-licensed ones, fails the license check
   without one. Also remember the `license` field in `Cargo.toml`.
4. **Use `rustquty.toml` for complexity and size gates.** The baseline ratchets
   aggregate metrics (warnings, failures, coverage, vulnerabilities); per-function
   complexity and size are enforced against absolute thresholds instead, so normal
   growth of healthy code never fails the gate.

## The demo pull requests

- `demo/clean-improvement` — a well-tested function: the quality check **passes**
- `demo/regression` — clippy warnings, low coverage, and a deeply nested function:
  the quality check **fails** with file:line diagnostics in the job log

## Try it yourself

```bash
cargo install rustquty
rustquty qa          # scan + gate locally
rustquty ci          # generate the workflow in your own project
```
