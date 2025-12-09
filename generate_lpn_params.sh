#!/bin/bash
# generate_lpn_params.sh

mkdir -p lpn_outputs

for t in $(seq 1000 50 5000); do
    echo "Running t=$t..."
    if ! cargo run --release --bin estimator -- regular 128 $t > lpn_outputs/t_$t.rs 2>&1; then
        echo "Binary panicked at t=$t, stopping."
        rm -f lpn_outputs/t_$t.rs  # remove partial/error output
        break
    fi
done

echo "Done. Outputs saved to lpn_outputs/"
