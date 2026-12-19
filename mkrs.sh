#!/bin/bash
# USAGE: ./mkrs.sh [contest_number] (category)
# Categories: abc (default), arc, ahc, awc

NUMBER=$1
CATEGORY=${2:-abc}
PREFIX="${CATEGORY}${NUMBER}"
TARGET_DIR="./src/${CATEGORY}/${PREFIX}"
TEMPLATE="./template.rs"

if [[ "$CATEGORY" != "abc" && "$CATEGORY" != "arc" && "$CATEGORY" != "ahc" && "$CATEGORY" != "awc" ]]; then
    echo "Error: Category must be abc, arc, ahc, or awc."
    exit 1
fi

mkdir -p "$TARGET_DIR"

if [ "$CATEGORY" == "abc" ]; then
    PROBLEMS="a b c d e f g h"
elif [ "$CATEGORY" == "arc" ]; then
    PROBLEMS="a b c d e f g h"
elif [ "$CATEGORY" == "ahc" ]; then
    PROBLEMS="a"
elif [ "$CATEGORY" == "awc" ]; then
    PROBLEMS="a b c d e f"
fi

LOCAL_CARGO="${TARGET_DIR}/Cargo.toml"
if [ ! -f "$LOCAL_CARGO" ]; then
    cat > "$LOCAL_CARGO" <<EOL
[package]
name = "$PREFIX"
version = "0.1.0"
edition = "2024"

[dependencies]
proconio = { workspace = true }
itertools = { workspace = true }
superslice = { workspace = true }
num-integer = { workspace = true }
rand = { workspace = true }
memoise = { workspace = true }

EOL

    for PROBLEM in $PROBLEMS; do
        cat >> "$LOCAL_CARGO" <<EOL
[[bin]]
name = "$PROBLEM"
path = "${PROBLEM}.rs"

EOL
    done

    cat >> "$LOCAL_CARGO" <<EOL
[[bin]]
name = "naive"
path = "naive.rs"
EOL
fi

for PROBLEM in $PROBLEMS; do
    FILE_PATH="${TARGET_DIR}/${PROBLEM}.rs"
    if [ ! -f "$FILE_PATH" ]; then
        cp "$TEMPLATE" "$FILE_PATH"
    fi
done

if [ ! -f "${TARGET_DIR}/gen.rs" ]; then
    cp "./scripts/templates/gen.rs" "${TARGET_DIR}/gen.rs"
fi

if ! grep -Eq '^path *= *"gen.rs"' "$LOCAL_CARGO"; then
    cat >> "$LOCAL_CARGO" <<'EOL'

[[bin]]
name = "gen"
path = "gen.rs"
EOL
fi

if [ ! -f "${TARGET_DIR}/naive.rs" ]; then
    cp "$TEMPLATE" "${TARGET_DIR}/naive.rs"
fi

echo "Setup completed for workspace member: $PREFIX"
