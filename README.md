# LPN Parameter Benchmarking Tool

This tool benchmarks LPN (Learning Parity with Noise) parameters for the Ferret OT extension protocol and selects the most performant configurations.

## Overview

The Ferret protocol uses LPN parameters `(n, k, t)` where:
- `n` - number of samples (output size)
- `k` - length of the secret
- `t` - Hamming weight of the noise vector

Different parameter combinations offer different throughput performance while maintaining the same security level (128-bit). This tool:

1. Generates candidate LPN parameters using the `lpn-estimator` crate
2. Benchmarks each parameter set to measure throughput
3. Selects the best performing parameters for each target `n` value

## Prerequisites

- Rust toolchain
- Python 3
- The `mpz` repository cloned at the same directory level as this repo

## Usage

### Step 1: Generate Candidate LPN Parameters

Navigate to the `mpz/crates/lpn-estimator` directory and run the parameter generation script:

```bash
cd ../mpz/crates/lpn-estimator
./generate_lpn_params.sh
```

This script runs the LPN estimator for various values of `t` (noise weight) from 1000 to 5000 in increments of 50, generating parameters that satisfy 128-bit security for regular LPN. Output files are saved to `lpn_outputs/`.

### Step 2: Aggregate Parameters

Still in the `lpn-estimator` directory, aggregate all generated parameter files:

```bash
python3 aggregate_lpn.py lpn_outputs/*.rs > all_params.rs
```

This combines all parameter sets into a single file, sorted by `n` and deduplicated.

### Step 3: Copy Parameters to Benchmark Tool

Copy the contents of `all_params.rs` into `lpn-bench/src/params.rs`:

```bash
cp all_params.rs ../../lpn-bench/src/params.rs
```

> **Note:** The `params.rs` file in this repository already contains pre-generated parameters, so you can skip steps 1-3 if you just want to run the benchmarks.

### Step 4: Run Benchmarks

From the `lpn-bench` directory:

```bash
cargo run --release
```

This benchmarks each parameter set and saves results to `results.json`. The benchmark:
- Runs each parameter set for at least 10 seconds
- Performs 2 warmup iterations before timing
- Saves results incrementally (safe to interrupt and resume)
- Skips already-benchmarked parameters

### Step 5: Select Best Parameters

After benchmarking completes (or partially completes), run the selection script:

```bash
python3 select_best_params.py
```

This script:
- Loads benchmark results from `results.json`
- Selects the best performing parameters for target `n` values:
  - Starting at 256,000
  - 300K to 1M in 100K increments
  - 1M to 2M in 200K increments
  - 2M to 32M in 500K increments
- Outputs `regular.rs` with the selected parameters

### Step 6: Update mpz

Replace the Ferret config file with the optimized parameters:

```bash
cp regular.rs ../mpz/crates/ot-core/src/ferret/config/regular.rs
```

## File Descriptions

| File | Description |
|------|-------------|
| `src/main.rs` | Benchmark runner - measures throughput for each parameter set |
| `src/params.rs` | Input parameters to benchmark (generated from lpn-estimator) |
| `select_best_params.py` | Selects best performing parameters for target `n` values |
| `aggregate_lpn.py` | Combines multiple lpn-estimator outputs into one file |
| `generate_lpn_params.sh` | Generates LPN parameters for various `t` values |
| `results.json` | Benchmark results (throughput for each parameter set) |
| `regular.rs` | Output file with selected optimal parameters |

## Notes

- Benchmarks use `IdealRCOT` for COT generation, isolating the LPN computation performance
- Parameters must satisfy: `n` divisible by `t` and `n/t` is a power of 2 (required for regular LPN)
- The selection algorithm prefers higher throughput within a 15% tolerance of target `n` values
