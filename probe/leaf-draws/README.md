# Never merge: random draws, certified by the drive's rule

1,600 random splits, unions and subtracts of prisms (seeds 1 to 4, 400 each),
each built over a box at `Sym<Interval>` and at its nominal at `f64`. The
draws are those of `review/held-line-1`.

Two columns a draw:

- `ops`: whether its operations succeed over the box;
- `leaf`: whether a drive would certify it, by `classify_replay`'s rule
  (`crates/editor-core/src/drive.rs`). In stage order, a stage's first
  escalation leaves it `OPEN`, a failure with none is `FAILED`; then every
  verdict (predicate, sign, role) has to equal the nominal's in order, or it
  `PARTS`. `all` is the same with the operands' own builds counted.

The dials are the drive's: 4096 terms, degree 128, `SymRules::shipped`,
`SymRetry::kept_atom`. `NO_RETRY=1` takes the ladder out.

    cd probe/leaf-draws && cargo build
    target/debug/leaf-draws control
    mkdir -p out; for s in 1 2 3 4; do target/debug/leaf-draws $s 400 > out/d-$s & done; wait
    python3 read.py OLD_OUT NEW_OUT

`control` is the flush block of PR 10137's second review: on main
(d87b462692) all three booleans certify, and with c911669b1b merged in all
three are open at `LoopRead::PolygonBoundary`. If it does not show that, the
rule here is wrong.

To run it on another tree, copy this folder into that tree's `probe/`.
