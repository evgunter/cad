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

**On a tree that has them, the names that stand are compared too** (PR 10267:
`VerdictRow::standing`). Build with `--features names`; a draw lost to a name
reads `NAMES`, with both names, and `names=` counts the nominal's.

The comparison here is a copy of the kernel's. Its own cannot be called:
`VerdictVector::of` takes an `Evaluation`, which only a document's evaluation
makes, and these draws are bodies with no document. So `stage` takes the
record apart by every field, and a channel that the kernel adds stops the
build here until the rule says whether it is compared.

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

`CONTACT` is the names' own control: two blocks of one body, read by the
validation searches. Touching, they must show names (10 on 6cf1e6e438);
clear, none. The 1,600 draws hold no contact, so they show `names=0`
throughout and say nothing of what the names cost.

To run it on another tree, copy this folder into that tree's `probe/`.
