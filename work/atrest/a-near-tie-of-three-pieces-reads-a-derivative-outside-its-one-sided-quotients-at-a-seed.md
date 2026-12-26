---
id: a-near-tie-of-three-pieces-reads-a-derivative-outside-its-one-sided-quotients-at-a-seed
kind: issue
title: Link::lowest_on: beside a tie of three pieces 1e-7 off, a derivative reads outside its one-sided quotients at fuzz seed 0x9905
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found by a LEVER lane, running the fast set at a fixed seed. It is red on
main's line below that lane's work (`60511be65`) as well as above it.

`crates/topo/src/link/cone_oracle.rs`,
`three_pieces_near_tied_read_their_differences_derivative`, at
`CAD_FUZZ_SEED=0x9905` and ε 1e-9: one of 240 readings `1e-7` off the
diagonal of a turned block's corner (turn 5, an interior least) reads the
derivative 0.3038. Its one-sided quotients are 0.2949 and −0.2175, so it is
outside both by 0.009. No other count is wrong.

    CAD_FUZZ_SEED=0x9905 cargo test -p topo --lib -- three_pieces_near_tied_read

Not traced: whether the derivative is another tie's, or the quotients at
steps `1e-6` and `1e-4` take in a kink that the point stands `1e-7` from. The
row pins another seed, so the gate does not meet it.

## What closing it takes

Find which, then pin this draw as its own row beside the fix.
