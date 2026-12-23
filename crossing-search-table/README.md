# What the crossing search's closing table was measured with

Scratch, never for main. Cut from `67171dd702` (`embed/crossing-search-ends`).

- **The plate**: `crates/sweep/tests/review_notch_over_a_box.rs`, `verdict(tip, lo, hi, pairs)`.
  A profile extruded by `sweep::extrude` at `Sym<Interval>`. The file is
  `round-hole-measure/instrument4.patch`'s (`embed/round-hole-notch-measure`), unchanged.
- **The probe**: `csearch_env`, appended to that file. 65,536 pairs.
- **The cap**: `cap.py GB SECONDS COMMAND...` (address space; prints peak RSS).

The table's "now" column is this branch. Its "main" column was read at `cf43dad81f`:
the same two test files over that commit's `crates/topo`. On that build the
probe also opened a `k_stats::Bracket` round the ask and printed its log's counts.

    . crossing-search-table/env.sh    # sets CARGO_TARGET_DIR: change it to your own
    cargo test -p sweep --test all --no-run
    cd crates/sweep
    TIP=Right LO=0.45 HI=0.55 python3 ../../crossing-search-table/cap.py 10 280 \
        <the built all-* binary> csearch_env --nocapture

`TIP` is `Down`, `Corner` or `Right`. The cap was 10 GB for main's
`Right [0.45, 0.55]`, 3.5 GB for main's other four, 6 GB for the "now" column.
