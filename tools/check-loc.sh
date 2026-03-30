#!/usr/bin/env bash
# LOC enforcement for the OpenTimeline workspace.
# Limits mirror OpenApiGateway: 400 .rs, 150 main.rs, 100 lib.rs/mod.rs, 200 build.rs

set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
NC='\033[0m'

EXIT_CODE=0

check_file() {
    local file="$1"
    local limit="$2"
    local lines
    lines=$(wc -l < "$file")

    if [ "$lines" -gt "$limit" ]; then
        echo -e "${RED}FAIL${NC} $file: $lines lines (limit: $limit)"
        EXIT_CODE=1
    fi
}

echo "Checking Rust LOC limits..."

for file in $(find services libs -name '*.rs' -type f 2>/dev/null); do
    base=$(basename "$file")
    case "$base" in
        main.rs)
            check_file "$file" 150
            ;;
        lib.rs|mod.rs)
            check_file "$file" 100
            ;;
        build.rs)
            check_file "$file" 200
            ;;
        *)
            check_file "$file" 400
            ;;
    esac
done

if [ "$EXIT_CODE" -eq 0 ]; then
    echo -e "${GREEN}All files within LOC limits.${NC}"
fi

exit $EXIT_CODE
