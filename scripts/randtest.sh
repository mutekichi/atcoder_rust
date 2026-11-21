#!/bin/bash
set -euo pipefail

if [ "$#" -ne 3 ]; then
    echo "Usage: $0 <abc|arc|ahc> <contest_number> <problem>" >&2
    exit 1
fi

TYPE=$1
CONTEST=$2
PROBLEM=$3

DIR="src/${TYPE}/${TYPE}${CONTEST}"
TARGET="${PROBLEM}"
NAIVE="naive"

cd "$DIR" || exit 1

PACKAGE="${TYPE}${CONTEST}"
cargo build --quiet --release -p "$PACKAGE" --bin "${NAIVE}" --bin "${TARGET}"

if [ -f gen.rs ]; then
    cargo build --quiet --release -p "$PACKAGE" --bin gen
    GENERATOR=(cargo run --quiet --release -p "$PACKAGE" --bin gen)
elif [ -f gen.py ]; then
    GENERATOR=(python3 gen.py)
else
    echo "Error: gen.rs or gen.py is required in $DIR" >&2
    exit 1
fi

while true; do
    "${GENERATOR[@]}" > input.txt
    
    cargo run --quiet --release -p "$PACKAGE" --bin "${NAIVE}" < input.txt > out_naive.txt
    cargo run --quiet --release -p "$PACKAGE" --bin "${TARGET}" < input.txt > out.txt
    
    if diff -q out.txt out_naive.txt > /dev/null; then
        echo -n "."
    else
        FIRST_DIFF_LINE=$(LC_ALL=C awk '
            BEGIN {
                for (line = 1; ; line++) {
                    expected_status = (getline expected < "out_naive.txt")
                    actual_status = (getline actual < "out.txt")
                    if (expected_status < 0 || actual_status < 0) exit 1
                    if (expected_status != actual_status || expected != actual) {
                        print line
                        exit
                    }
                    if (expected_status == 0) {
                        # diff detected only a missing final newline.
                        print line - 1
                        exit
                    }
                }
            }
        ')
        echo "Found failing test case:"
        echo "First differing line: $FIRST_DIFF_LINE"
        cat input.txt
        echo
        echo "Output diff (- Expected / + Actual):"
        diff -u -L Expected -L Actual out_naive.txt out.txt | awk '
            /^-/ { printf "\033[31m%s\033[0m\n", $0; next }
            /^\+\+\+/ { printf "\033[32m%s\033[0m\n", $0; next }
            /^\+/ { printf "\033[32m+ %s\033[0m\n", substr($0, 2); next }
            /^@@/ { printf "\033[36m%s\033[0m\n", $0; next }
            { print }
        ' || exit 1
        exit 1
    fi
done
