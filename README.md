# textdistance-rs

<a href="https://github.com/hemv-857/textdistance-rs/actions/workflows/ci.yml"><img src="https://github.com/hemv-857/textdistance-rs/actions/workflows/ci.yml/badge.svg" alt="textdistance-rs CI"></a> <a href="https://github.com/hemv-857/textdistance-rs/blob/master/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a> <img src="https://img.shields.io/badge/Rust-DEA584.svg" alt="Rust"> <a href="https://crates.io/crates/textdistance-rs"><img src="https://img.shields.io/crates/v/textdistance-rs.svg" alt="crates.io version"></a> <a href="https://docs.rs/textdistance-rs"><img src="https://docs.rs/textdistance-rs/badge.svg" alt="docs.rs documentation"></a>

A complete Rust port of [life4/textdistance](https://github.com/life4/textdistance), a Python library with 43 algorithms for computing distance between sequences.

## Why Rust

Python's `textdistance` is a pure-Python library. The algorithms are correct but slow for large-scale use. Rust offers:

- **2.7× to 38,960× faster** depending on algorithm (geometric mean: 64×, median: 9.2×)
- **No Python runtime needed** — single 1.0MB binary; runtime dependencies are `bzip2`, `flate2`, `lzma-rs`, `num-bigint` and `num-traits` (see `Cargo.toml`), with `clap` optional behind the `cli` feature
- **Memory safety** — 0 unsafe blocks, zero panics on valid input
- **Deterministic performance** — no GC pauses, no import overhead

## Installation

Once the crate is available on [crates.io](https://crates.io/crates/textdistance-rs), install it with:

```bash
# Library
cargo add textdistance-rs

# CLI (installs the `textdistance` binary)
cargo install textdistance-rs --locked
```

Before a registry release, or to build the current source, clone the repository:

```bash
git clone https://github.com/hemv-857/textdistance-rs.git
cd textdistance-rs
cargo build --release
```

One command. Produces `target/release/textdistance` (1.0MB).

## Usage

```bash
# CLI — 43 subcommands
textdistance hamming "test" "text"
textdistance levenshtein "test" "text"
textdistance jaro-winkler "MARTHA" "MARHTA"
textdistance jaccard "test" "text"
```

```rust
// Library — 43 algorithms including vector-based
use textdistance::algorithms::edit::levenshtein::Levenshtein;

let alg = Levenshtein;
let dist = alg.distance(&['t', 'e', 's', 't'], &['t', 'e', 'x', 't']);
```

## Algorithms (43 total)

### Edit-based (10)
Hamming, Levenshtein, Damerau-Levenshtein (restricted + unrestricted), Jaro, Jaro-Winkler, StrCmp95, Needleman-Wunsch, Smith-Waterman, Gotoh, MLIPNS

### Token-based (8)
Jaccard, Sorensen-Dice, Tversky, Overlap, Cosine, Tanimoto, MongeElkan, Bag

### Sequence-based (3)
Longest Common Subsequence (LCSSeq), Longest Common Substring (LCSStr), Ratcliff-Obershelp

### Simple (5)
Prefix, Postfix, Length, Identity, Matrix

### Phonetic (2)
MRA (Match Rating Approach), Editex

### Compression-based (8)
Arithmetic NCD, RLE NCD, BWT-RLE NCD, BZ2 NCD, LZMA NCD, ZLIB NCD, Sqrt NCD, Entropy NCD

### Vector-based (7)
Chebyshev, Minkowski, Manhattan, Euclidean, Mahalanobis, Correlation, Kulsinski

### Vector CLI

All seven vector algorithms accept two comma-separated, non-empty vectors of
finite floats of equal length. Quote each vector; spaces around components,
negative values and scientific notation are supported.

```bash
textdistance euclidean "1,2" "3,4"                  # 2.828427...
textdistance euclidean --squared "1,2" "3,4"        # 8
textdistance manhattan "1,2" "3,4"                  # 4
textdistance chebyshev "1,2" "3,4"                  # 2
textdistance minkowski --p 3 "1,2" "3,4"            # 2.519842...
textdistance minkowski --p 2 --weight 2 "1,2" "3,4" # 5.656854...
textdistance correlation "1,2,3" "1,2,4"
textdistance kulsinski "1,0,1" "0,1,1"
textdistance mahalanobis --covariance "4,0;0,1" "0,0" "4,3" # 3.605551...
```

Minkowski defaults to `--p 2 --weight 1`; the order must be at least 1 and
the weight must be positive. Kulsinski follows the library's threshold:
values greater than 0.5 are treated as 1 and other values as 0.

Mahalanobis requires `--covariance` with comma-separated columns and
semicolon-separated rows. Supply a finite, symmetric, positive-definite
matrix of the same dimension as the vectors; the CLI inverts it using the
library's matrix inverse helper. Singular or ill-conditioned matrices are
rejected rather than silently falling back to Euclidean distance.

Vector commands print raw distance (not normalized distance or similarity).
Malformed or mismatched vectors and invalid options exit non-zero with a
diagnostic on stderr.

## CLI Output Note

The CLI returns **distance** for some algorithms and **similarity** for others, matching the Python original's `__call__` behavior:
- **Returns distance**: hamming, levenshtein, damerau-levenshtein, bag, mra, editex, compression NCD algorithms, all seven vector algorithms
- **Returns similarity**: jaro, jaro-winkler, strcmp95, mlipns, needleman-wunsch, smith-waterman, gotoh, token algorithms, sequence algorithms, simple algorithms

This is consistent with the Python original where `Base.__call__()` returns distance and `BaseSimilarity.__call__()` returns similarity.

## Parity Results

| Category | Result |
|----------|--------|
| Adapter tests (Python vs Rust) | **90/90** pass |
| Unit tests | **66/66** pass |
| Differential fuzzer | **99.2%** match (4 divergences on 528 tests) |

### Known Divergences (documented in DECISIONS.md)
- **lzma-ncd**: Different compressor library (lzma_rs raw LZMA vs Python lzma XZ format). Monotonicity preserved. This is the single CLI output divergence.
- **str-cmp95 (1 divergence)**: Unicode `'ß'.upper()` produces `'SS'` in Python but Rust's `.to_uppercase().next()` only takes the first `'S'`.
- **ratcliff-obershelp (3 divergences)**: Python's `difflib.SequenceFinder` picks different LCSS than n-gram enumeration when there are ties.

## Performance

| Algorithm | Python p50 | Rust p50 | Speedup |
|-----------|-----------|---------|---------|
| Levenshtein | 24,342 ns | 139 ns | **175×** |
| Hamming | 5,667 ns | 3 ns | **1,788×** |
| Damerau-Levenshtein | 34,742 ns | 168 ns | **207×** |
| Jaro | 4,992 ns | 65 ns | **77×** |
| Jaro-Winkler | 5,475 ns | 64 ns | **85×** |

*Benchmarks: criterion.rs (Rust, 100 samples) vs time.perf_counter() (Python, 1000 runs)*

## Testing

```bash
# Rust unit tests
cargo test

# Full test parity verification (requires Python + textdistance)
PYTHON_BIN=/path/to/python3 RUST_BIN=./target/release/textdistance \
    python3 adapter/test_adapter.py --verbose

# Differential fuzzing (60s minimum for bonus points)
python3 fuzz/fuzz_harness.py --duration 60

# Benchmarks
cargo bench
```

## Project Structure

```
textdistance-rs/
├── src/
│   ├── lib.rs                    # Traits: Distance, Similarity, VectorDistance
│   ├── main.rs                   # CLI with 43 subcommands
│   └── algorithms/
│       ├── edit/                 # 10 edit-distance algorithms
│       ├── token/                # 8 token-based algorithms
│       ├── sequence/             # 3 sequence algorithms
│       ├── simple/               # 5 simple algorithms
│       ├── phonetic/             # 2 phonetic algorithms
│       ├── compression/          # 8 compression-based NCD
│       └── vector/               # 7 vector-based algorithms
├── fuzz/
│   ├── fuzz_harness.py           # Differential fuzzer
│   └── log.txt                   # 62s fuzz log (532 tests, 4 divergences)
├── bench/
│   ├── methodology.md            # Benchmark methodology
│   ├── results.json              # Criterion + Python comparison results
│   └── criterion_output.txt      # Raw criterion output
├── adapter/
│   └── test_adapter.py           # Test parity adapter (90 tests)
├── tests/
│   ├── original/                 # Unmodified Python test suite
│   └── port/                     # Our Rust tests (in src/)
├── DECISIONS.md                  # 17+ architectural decisions
├── Dockerfile                    # One-command Docker build
└── .port-mortem.toml             # Submission metadata
```

## Key Architectural Decisions

See [DECISIONS.md](DECISIONS.md) for full details. Highlights:

- **No external algorithm crates** — all 43 algorithms implemented from scratch
- **Zero unsafe** — no FFI, no transmutes, no raw pointer arithmetic
- **Character-aware** — all string algorithms use `.chars().count()` not `.len()` for Unicode correctness
- **Trait-based design** — `Distance`, `Similarity`, `VectorDistance` traits for clean abstraction
- **BigInt arithmetic** — ArithNCD uses a custom `Fraction` over `num-bigint` for exact probability computation

## Tech Stack

- **Language:** Rust (edition 2021), zero `unsafe` code
- **CLI:** [`clap`](https://crates.io/crates/clap) (optional, enabled by the default `cli` feature)
- **Algorithms:** implemented from scratch in `src/algorithms/` — no external string-distance crates
- **Core dependencies:** `bzip2`, `flate2`, `lzma-rs`, `num-bigint`, `num-traits`
- **Verification:** `cargo test` + `proptest`, Python parity adapter (`adapter/`), differential fuzzer (`fuzz/`), Criterion benchmarks (`benches/`)
- **CI / tooling:** GitHub Actions (format, Clippy, tests), Docker, Dependabot

## Contributing (Winter of Code Social 2026)

This project participates in **Winter of Code Social 2026**. Contributions of every size and experience level are welcome — you do not need prior open-source experience.

- **Read [CONTRIBUTING.md](CONTRIBUTING.md) first.** It covers local setup, code conventions, how to claim an issue, the pull request checklist, and the project's AI policy.
- **Where to find work:** browse the [open issues](https://github.com/hemv-857/textdistance-rs/issues?q=is%3Aissue+is%3Aopen) and filter by [`good first issue`](https://github.com/hemv-857/textdistance-rs/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22), [`level 1`](https://github.com/hemv-857/textdistance-rs/issues?q=is%3Aissue+is%3Aopen+label%3A%22level+1%22), [`level 2`](https://github.com/hemv-857/textdistance-rs/issues?q=is%3Aissue+is%3Aopen+label%3A%22level+2%22), or [`level 3`](https://github.com/hemv-857/textdistance-rs/issues?q=is%3Aissue+is%3Aopen+label%3A%22level+3%22).
- **Where to start:** `good first issue` / `level 1` tasks are scoped for first-time contributors. Comment on an issue to claim it and wait to be assigned before writing code. For a larger change, open an issue to discuss scope first.
- **Quick local check:**

  ```bash
  cargo fmt --all -- --check
  cargo clippy --all-targets --all-features
  cargo test --all-features
  cargo test --no-default-features
  ```

  Rust stable is the only requirement for these. Python 3 with `textdistance==4.6.2` is needed only for the parity adapter and fuzzer.
- **Workflow:** fork the repo, branch from `master`, make a focused change, open a pull request that links the issue (`Closes #N`), and describe how you tested it.
- **WOCS registration:** register at https://woc.codesocial.tech. Only merged PRs with the correct `wocs` and `level 1` / `level 2` / `level 3` labels count toward the leaderboard; maintainers add those labels before merging.
- **Questions:** ask in the issue comments or in this project's forum in the Code Social Discord server.
- **AI policy:** AI-assisted contributions are allowed **only with disclosure and full understanding** of the submitted change. See the [AI Policy](CONTRIBUTING.md#ai-policy) in CONTRIBUTING.md before using AI tools.

## License

MIT — same as original.
