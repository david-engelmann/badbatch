# Remediation Plans and Compensations

`badbatch plan` builds on the exact same provenance walk as `recall` and attaches structured candidate actions beneath every reached artifact for human sign-off.

## Never auto-executes

Both `badbatch recall` and `badbatch plan` are strictly read-only analysis commands. Neither subcommand modifies files, invokes external webhooks, restarts containers, or applies compensations automatically. Carrying out an approved recall remains a separate operational act controlled by humans or external runners.

## Candidate actions by class and status

Every candidate action depends solely on the artifact's reversibility class and its verification status against `current-state`.

| Class | Status | Candidate actions (canonical order) |
| --- | --- | --- |
| `reversible` | `current` or `missing` | `rebuild-from-parents`, `remove-artifact` |
| `reversible` | `drifted` | `quarantine-artifact`, `remove-artifact` |
| `reversible-with-compensation` | `current` | `rebuild-from-parents`, `remove-artifact`, `quarantine-artifact` |
| `reversible-with-compensation` | `drifted` | `quarantine-artifact`, `remove-artifact` |
| `reversible-with-compensation` | `missing` | `none required, the artifact is already absent` |
| `irreversible` | `current` or `drifted` | `quarantine-artifact` |
| `irreversible` | `missing` | `none required, the artifact is already absent` |

## Why `drifted` restricts `rebuild-from-parents`

When an artifact has `drifted` relative to its stamped digest, a local edit or subsequent tool run already overwrote its bytes. Proposing a silent rebuild from parents would erase unrecorded work, so `badbatch` narrows candidates to `quarantine-artifact` first and `remove-artifact` second.

## When `--fixtures` supplies ranking scores

If `--fixtures <directory>` contains valid `compensation-ranking` records for an artifact that carries multiple candidates, trusted candidates with finite confidence at least `0.60` sort ahead of unscored candidates in descending `score` order (`compensation <name> score <value>`), with remaining unscored actions preserving canonical order behind them.
