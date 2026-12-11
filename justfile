AOC_YEAR := env("AOC_YEAR", "2026")

# Print all commands
default:
    @echo "Advent of Code {{ AOC_YEAR }}"
    @just --list

# Scaffold the crate for a new year
new-year YEAR=AOC_YEAR:
    @cargo run -r --bin aoc_utils new-year --year {{ YEAR }}

# Create a specific day: template mod.rs, lib.rs entry, input, sample and puzzle text
new DAY:
    @cargo run -r --bin aoc_utils fetch --day {{ DAY }} --year {{ AOC_YEAR }}

# Create the day after the highest existing one (new DAY with DAY = highest + 1)
next:
    @cargo run -r --bin aoc_utils next --year {{ AOC_YEAR }}

# Download any missing puzzle inputs and samples for a year (existing files are kept)
refresh YEAR=AOC_YEAR:
    cargo run -r --bin aoc_utils refresh --year {{ YEAR }}

# Download missing inputs for every year (benches read all of them)
[private]
refresh-all:
    #!/usr/bin/env sh
    set -e
    for dir in aoc_20*; do
        cargo run -r --bin aoc_utils refresh --year "${dir#aoc_}"
    done

# Run benchmarks for the year or a specific day
bench DAY="": refresh-all
    #!/usr/bin/env sh
    if [ "{{ DAY }}" = "" ]; then
        cargo bench -- aoc_{{ AOC_YEAR }}
        # Run benches/src/main.rs to generate README.md based on benchmark results
        cargo run --bin advent-benches
    else
        # The extra space after day{{ DAY }} is needed to avoid `just bench 1` matching with 11, 12...
        cargo bench -- "aoc_{{ AOC_YEAR }} day_{{ DAY }} "
    fi

# Run tests for the year or a specific day, optionally targeting a part (1, 2, 1_sample, ...); includes a day's extra sample modules
test DAY="" TARGET="": (refresh AOC_YEAR)
    #!/usr/bin/env sh
    manifest=aoc_{{ AOC_YEAR }}/Cargo.toml
    if [ "{{ DAY }}" = "" ]; then
        cargo test -r --manifest-path "$manifest" -- --include-ignored
    elif [ "{{ TARGET }}" = "" ]; then
        cargo test -r --manifest-path "$manifest" -- --include-ignored day_{{ DAY }}:: --nocapture
    else
        # Matches both the macro tests and the extra part_N_samples modules
        cargo test -r --manifest-path "$manifest" -- --include-ignored day_{{ DAY }}::tests::part_{{ TARGET }} day_{{ DAY }}::part_{{ TARGET }}_samples --nocapture
    fi
