# AGENTS.md; healthkit

<!-- gen-agents-md v1 managed: begin (regenerate with scripts/gen-agents-md.py) -->
Generated 2026-12-09 from engineering-standards/estate.yml.

**What this is**: Liveness/readiness/startup probes.

| Registry | |
|---|---|
| area | obsv |
| status | core |
| crates.io | `healthkit` |
| site | https://healthkit.wyattau.com/ |
| docs tier | k |

**Canon**: validation ladder and invariants live in engineering-standards/
AGENTS.md; fleet rules in ~/.config/opencode/instructions/; key pattern
in the estate-keys skill. Dogfood before writing: `gh search code --owner WyattAu`.
<!-- gen-agents-md v1 managed: end -->

<!-- hand-authored: preserved on regeneration -->
## Hard rules

- (repo-specific rules; what would break if an agent ignored them?)

## Known traps

- (lessons that cost real debugging time)
<!-- end hand-authored -->

## Where the truth lives

| Concern | File |
|---|---|
| Contract, hard rules, known traps | `AGENTS.md` |
| Requirements | `REQUIREMENTS.md` |
| Crate entry point and types | `src/lib.rs`, `src/types.rs` |
| Check registry and metrics | `src/registry.rs`, `src/metrics.rs` |
| Built-in checks | `src/checks/` |
| Axum route integration | `src/axum.rs`, `tests/axum_routes.rs` |
| Facade and Prometheus tests | `tests/metrics_facade.rs`, `tests/prometheus_metrics.rs` |
| Threat model | `THREAT-MODEL.md` |
