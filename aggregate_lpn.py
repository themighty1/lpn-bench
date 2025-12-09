#!/usr/bin/env python3
"""
Aggregates LPN parameter files into a single sorted output.
Usage: python aggregate_lpn.py lpn_outputs/*.rs > all_params.rs
"""

import sys
import re
from pathlib import Path

def parse_lpn_params(content):
    """Extract all LpnParameters structs from file content."""
    pattern = r'LpnParameters\s*\{\s*n:\s*(\d+)usize,\s*k:\s*(\d+)usize,\s*t:\s*(\d+)usize,?\s*\}'
    matches = re.findall(pattern, content)
    return [(int(n), int(k), int(t)) for n, k, t in matches]

def main():
    if len(sys.argv) < 2:
        print("Usage: python aggregate_lpn.py <files...>", file=sys.stderr)
        sys.exit(1)

    all_params = []
    for filepath in sys.argv[1:]:
        content = Path(filepath).read_text()
        all_params.extend(parse_lpn_params(content))

    # Sort by n
    all_params.sort(key=lambda x: x[0])

    # Deduplicate (same n,k,t)
    all_params = list(dict.fromkeys(all_params))

    # Output
    print("use mpz_core::lpn::LpnParameters;")
    print()
    print("pub static LPN_PARAMS: &[LpnParameters] = &[")
    for n, k, t in all_params:
        print(f"    LpnParameters {{ n: {n}usize, k: {k}usize, t: {t}usize }},")
    print("];")

if __name__ == "__main__":
    main()