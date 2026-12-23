# DAIIM source code

DAIIM is a decentralized AI inference marketplace. This workspace contains the Rust
protocol implementation, a Solana Anchor program, a simulator for evaluating
marketplace behavior, and a React requester prototype.

## Getting started

### Prerequisites

- Rust and Cargo 1.89.0 (pinned in `rust-toolchain.toml`)
- Solana CLI 4.1.2
- Anchor CLI 1.2.2, managed through Anchor Version Manager (AVM)
- Surfpool for local Solana development
- Node.js and npm for the frontend

Follow the [official Solana installation guide](https://solana.com/developers/docs/intro/installation/dependencies)
for platform-specific prerequisites and toolchain installation.
The Rust simulator requires only Rust and Cargo.

### Project structure

| Path | Overview |
| --- | --- |
| [`programs/daiim`](programs/daiim) | Solana Anchor program. |
| [`crates/protocol`](crates/protocol) | Marketplace rules for tasks, providers, inference requests, prediction aggregation, reputation, and payments. |
| [`crates/sim`](crates/sim) | Simulates provider behavior and request scenarios to evaluate the protocol. |
| [`frontend`](frontend) | React requester prototype. See the [frontend README](frontend/README.md) for setup and usage. |
| [`crates/sim/scenarios`](crates/sim/scenarios) | TOML simulation configurations. |
| [`experiments`](experiments) | Protocol evaluation studies. |

### Build and test the Anchor program

From the repository root, run:

```sh
cd src
anchor build
anchor test
```

Anchor builds the program with Solana's SBF toolchain and runs the workspace tests locally.

### Build and run the simulation

Run these commands from the repository root:

```sh
cd src
cargo build -p protocol -p sim # Build both Rust crates
cargo build -p protocol       # Build only the library
cargo build -p sim            # Build only the simulator
cargo run -p sim              # Run the default scenario
cargo run -p sim -- crates/sim/scenarios/a_7_all_correct.toml  # Run a scenario file
cargo run -p sim -- crates/sim/scenarios/b_7_4_biased.toml --seed 101
cargo test -p protocol -p sim # Run the Rust crate tests
```

The default scenario is [`crates/sim/scenarios/a_7_all_correct.toml`](crates/sim/scenarios/a_7_all_correct.toml).
Copy it to define another provider setup. Set `name`, `seed`, and `rounds`; the `[task]`
kind (`linear_regression` is currently supported) and provider limits; the
`[task.ground_truth]` slope and intercept; and one `[[providers]]`
entry per provider with a unique numeric `id` and an `agent` definition, such as
`agent = { type = "fixed", slope = 2.01, intercept = 2.95 }`. The
`fixed` agent also accepts optional `noise = 0.5`, which adds a uniformly sampled
value between `-0.5` and `0.5` to each prediction. Its default is zero. Noise uses
the scenario seed and does not change the generated inputs. The number of provider
entries must fit the task limits. An optional `[protocol]`
section can set `reputation_adjustment_factor`, `baseline_reputation`,
`minimum_stake`, `commit_period`, and `reveal_period`; omitted values use protocol
defaults. A provider can set `initial_reputation` to start from a simulated
reputation history; this overrides the protocol baseline only when setting up
the scenario. The `improving` agent uses `slope` and `intercept` until the
one-based `improve_at_round`, then uses `improved_slope` and
`improved_intercept`. Its optional `noise` applies in both phases.
CLI overrides affect only that run; the source TOML file is unchanged.

A provider can set `join_at_round = 40` to register immediately before round 40
and participate from that round onward. Rounds are one-based; omitting this field
means round 1. New providers start at the protocol baseline reputation unless
`initial_reputation` is specified. At least `min_providers` must join in round 1,
the total provider count must not exceed `max_providers`, and each join round must
be within the run's rounds (including any CLI override).

The [late-joiner scenario](crates/sim/scenarios/d_7_3_late_joiners.toml) starts with four noisy
providers and adds three accurate providers in round 40:

```sh
cargo run -p sim -- crates/sim/scenarios/d_7_3_late_joiners.toml
```

Provider CSV rows and reputation chart lines begin at each provider's join round.

Each round runs acceptance, commitment, reveal, and settlement. The simulator
prints a summary and writes files under
`crates/sim/results/<scenario name>/seed-<seed>_rounds-<rounds>_factor-<factor>/`:

- `effective_scenario.toml`: the full scenario used for the run, including CLI
  overrides and resolved protocol defaults.
- `summary.csv`: settled and cancelled counts, plus mean weighted and unweighted
  median absolute and relative errors.
- `rounds.csv`: input, truth, weighted aggregate, unweighted median, their absolute
  and relative errors, and request status.
- `providers.csv`: each provider's prediction, error against truth, aggregation
  weight, reputation before and after the round, and reputation change.
- `errors.svg`, `relative_errors.svg`, `reputations.svg`, and
  `provider_error_vs_reputation.svg`: charts of those results. `errors.svg` and
  `relative_errors.svg` compare weighted and unweighted median errors; the
  provider scatter plot includes only predictions used in settlement.

The unweighted median is a reporting comparison calculated from all successfully
revealed predictions, including those from zero-reputation providers. The weighted
aggregate uses only eligible included predictions. The unweighted calculation does
not affect settlement or reputation.

Relative error is `100 × |result − truth| / |truth|` for each median. It is blank
when that result is unavailable or ground truth is zero. Each mean excludes its
blank rounds; absolute error remains available when ground truth is zero.

The `crates/sim/results/` directory is ignored by Git. Different seeds, round counts, or
reputation adjustment factors have separate directories. Repeating the same
combination overwrites its report files. When comparing scenarios, use the same
seed and parameter values so provider behavior is the main change.

The [reputation feedback study](experiments/reputation_study.md) defines paired
all-correct and shared-bias scenarios and reports their initial results.

### Time source for an on-chain implementation

The POC passes `current_time` into request instructions so the simulator can use a
deterministic clock. This value is controlled by the caller and is not a safe source
for on-chain deadline checks. A Solana implementation must read the Clock sysvar
inside the program and use that time for request creation, submissions, and phase
advancement instead of accepting a timestamp from instruction data.
