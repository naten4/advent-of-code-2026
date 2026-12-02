#!/bin/sh
# Usage: ./new_day.sh 1   -> creates src/bin/day01.rs and inputs/day01.txt
set -e
DAY=$(printf "day%02d" "$1")
[ -f "src/bin/$DAY.rs" ] && { echo "src/bin/$DAY.rs already exists"; exit 1; }
sed "s/DAY/$DAY/g" template.rs > "src/bin/$DAY.rs"
touch "inputs/$DAY.txt"
echo "Created src/bin/$DAY.rs and inputs/$DAY.txt"
echo "Run:  cargo run --bin $DAY"
echo "Test: cargo test --bin $DAY"
