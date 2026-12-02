<img src="./.assets/christmas_ferris.png" width="164">

# Advent of Code in Rust

Solutions for multiple [Advent of Code](https://adventofcode.com/) years in one crate.
Based on [Felix Spöttel's Rust template](https://github.com/fspoettel/advent-of-code-rust).

<!--- advent_readme_stars table --->

<!--- benchmarking table 2025 --->
## Benchmarks 2025

| Day | Part 1 | Part 2 |
| :---: | :---: | :---:  |
| [Day 1](./src/bin/2025-01.rs) | `116.9µs` | `129.2µs` |
| [Day 2](./src/bin/2025-02.rs) | `213.2ms` | `475.6ms` |
| [Day 3](./src/bin/2025-03.rs) | `132.7µs` | `147.3µs` |
| [Day 4](./src/bin/2025-04.rs) | `1.3ms` | `27.7ms` |
| [Day 5](./src/bin/2025-05.rs) | `188.1µs` | `78.5µs` |
| [Day 6](./src/bin/2025-06.rs) | `145.1µs` | `855.8µs` |

**Total: 719.59ms**
<!--- benchmarking table 2025 --->

---

## Setup

Install Rust with the `rustfmt` and `clippy` components. CI uses a digest-pinned Rust 1.100.1 image.
Install [cargo-nextest](https://nexte.st/) using the version in [mise.toml](./mise.toml):

```sh
mise trust
mise install
```

Without mise:

```sh
cargo install cargo-nextest --version 0.9.152 --locked
```

Run the commands below from the repository root.

## Years and files

Every day is an automatically discovered Cargo binary with a year-qualified name:

```text
src/bin/2025-01.rs
src/bin/2026-01.rs
data/examples/2025/01.txt
data/examples/2026/01.txt
data/inputs/2025/01.txt
data/inputs/2026/01.txt
data/puzzles/2025/01.md
data/puzzles/2026/01.md
data/timings/2025.json
data/timings/2026.json
```

Inputs, puzzle descriptions, and timing caches are ignored by Git. Examples are committed.
Do not move old solutions out of Cargo's flat binary directory when starting another year.

Commands use `--year` when provided; otherwise they use `AOC_YEAR`, whose repository
default is set in [.cargo/config.toml](./.cargo/config.toml). Invalid years and unknown
arguments are errors.

The solution declaration fixes the year independently of environment variables:

```rust
advent_of_code::solution!(2026, 1);
```

This creates `YEAR` and `DAY` constants. The optional third argument, `1` or `2`,
runs only that part. Input reads and submissions use the declared year, including
when running the binary directly. Examples use the same constants:

```rust
let input = advent_of_code::template::read_file("examples", YEAR, DAY)?;
```

For separate part examples, use `read_file_part("examples", YEAR, DAY, 2)` and
`data/examples/<year>/01-2.txt`. Both helpers return an I/O result with the path
included in file errors.

## Commands

### Scaffold

```sh
cargo scaffold 1 --year 2026
cargo scaffold 1 --year 2026 --download
```

Scaffolding creates the year-qualified binary, input, and example files.
It refuses to replace an existing solution unless `--overwrite` is supplied.
**Existing inputs and examples are always preserved**, even with `--overwrite`.

### Run

```sh
cargo solve 1 --year 2025
cargo solve 1 --year 2026 --release
cargo all --year 2025 --release
```

Missing local input is an error. A failing child process also fails the command.

### Benchmark

```sh
cargo time 1 --year 2025 --store
cargo time --year 2026 --all --store
```

Without a day or `--all`, only days not fully benchmarked for the selected year
are run. `--store` updates that year's timing cache and README table without
changing other years. Malformed or unreadable caches are errors, not empty results.
These timings are rough estimates, not scientific benchmarks.

### Download, read, and submit

These commands require [aoc-cli](https://github.com/scarvalhojr/aoc-cli/) and its
locally configured Advent of Code session:

```sh
cargo install aoc-cli --version 0.12.0
cargo download 1 --year 2025
cargo read 1 --year 2025
cargo solve 1 --year 2025 --submit 1
```

Downloads overwrite that year's input and description, never another year's files.
Keep the session outside the repository; never commit it.

`cargo today` scaffolds, downloads, and reads the current day. It always selects
both year and day from the clock in Advent of Code's UTC-5 timezone, rather than
the configured year. It is available December 1-25.

### Tests and linting

```sh
cargo nextest run --locked --all-features --no-fail-fast
cargo nextest run --locked --all-features --bin 2025-01
cargo nextest run --locked --all-features -E 'binary(/^2025-/)'
cargo fmt
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features -- -D warnings
```

Full checks can fail while a puzzle is unfinished; no tests are skipped to make them green.
Template tests run normally, without a feature gate. Documentation tests remain
disabled as in the original template; nextest does not run doctests.

[CI](./.github/workflows/ci.yml) runs fmt, Clippy, and nextest as three independent
matrix jobs in one workflow. A failing check does not cancel the others.
Actions are pinned, checkout does not persist credentials, and dependency caches
are separated by check. No coverage, Sonar, database, or deployment steps are needed.

### Heap profiling

```sh
cargo solve 1 --year 2025 --dhat
```

This writes the ignored `dhat-heap.json` report. Use a local DHAT viewer to inspect it.

## Migration from the single-year template

Rename binaries to `<year>-<day>.rs`, add the year to `solution!`, and pass `YEAR`
to example-reading helpers. Move data into its owning year's directory. The
existing 2025 examples and 2026 example are already migrated.

Ignored inputs and descriptions are local files, not recoverable from Git.
Preserve them when moving them to their owning year, or download them explicitly.
The existing local 2026 input and description were moved without changing their contents.

If you have an old `data/timings.json`, move it to `data/timings/<year>.json` only
after identifying its year. The new runner does not load the unscoped cache.

The optional [stars workflow](./.github/workflows/readme-stars.yml) still shows
one selected year's progress. It is controlled by `AOC_ENABLED` and the existing
GitHub secrets `AOC_YEAR`, `AOC_USER_ID`, and `AOC_SESSION`; its year is independent
of the local Cargo default.
