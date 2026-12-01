# 2026 - Rust

Std only, no crates, no shared library. Each day is one self-contained binary in `src/bin/`: its
solution, its tests and its benchmark.

## Usage

```bash
cd 2026/rust
```

### Run

```bash
cargo run --release --bin day01
```

### Tests

```bash
cargo test
```

### Benchmarks

```bash
cargo test --release -- --ignored --nocapture
```
