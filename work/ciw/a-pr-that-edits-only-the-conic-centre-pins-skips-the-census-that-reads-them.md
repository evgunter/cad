---
id: a-pr-that-edits-only-the-conic-centre-pins-skips-the-census-that-reads-them
kind: issue
title: A PR that edits only scripts/gates/conic-centre-datum.counts skips the clippy census that holds it
status: open
opened: 2026-12-25
priority: P4
cost: C
---


`scripts/gates/conic-centre-datum.counts` pins, per file, the uses of the conic
centre's datum doors. What compares the pins with the code is
`scripts/conic_centre_census.py --check`, which reads clippy's diagnostics in
`ci.yml`'s clippy step, and that step runs only when `RUN_BUILD=true`.

`scripts/ci-filter.py`'s `AUX_PREFIXES` holds `scripts/gates/`, so

    echo scripts/gates/conic-centre-datum.counts | python3 scripts/ci-filter.py --files -

prints `TIER=aux` and `RUN_BUILD=false` (run on 2026-12-25). The gate
`conic-centre-reads.sh` does run, but it checks the file's shape and that no
pin rose against the base, not that a pin equals the census. So a PR that only
lowers or drops a pin is green, and the next PR whose clippy scope holds that
crate goes red on "N production use(s) ..., pinned at M" (`compare` fails on
any difference). A pin is meant to fall with the read it counts, in one PR that
builds, so a PR of pins alone should be rare.

The fix: take this one file out of the aux tier in `classify`, so that it
reaches the clippy step, with a selftest case beside the aux ones.
