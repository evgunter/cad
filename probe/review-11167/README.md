# Review of PR 11167: probes (never merged)

- `crates/sweep/examples/fate_hunt.rs <family> <from> <to>`: one line per
  Boolean. New families beside PR 11156's: `plate`, `round` (prints on, in and
  flush with a plate, chained and turned), `inset` (frames whose corners stand
  inside the sides of the hole round them; reaches a ring's own edges and the
  containment fallback; `REVIEW_JIT=<m>` moves the corners), `perm`
  (`REVIEW_DOC=<wedge seed>`: that document in drawn orders). Copy it to the
  base head, run both, and compare with `diffc.py`, `ana.py` (volumes, orders)
  and `nam.py` (naming across orders).
- `REVIEW_M=<switch>[,<switch>]` in `fate.rs`: `trace`, `first`, `drawn`,
  `noowed`, `noown`, `anyend`, `flip`. Off, the tree answers as the PR's head.
- `crates/sweep/examples/fate_box.rs <doc> [±h] [wedge]`: three lumps over a
  box of one wedge's place, against four members.
- `crates/sweep/examples/fate_rows.rs`: the PR's four rows, linked alone
  (`cargo test -p sweep --example fate_rows`).
- `inset 0 1`: a body that refuses `RingHomingAmbiguous`, which
  `a-chorded-ring-on-the-run-at-every-vertex-has-no-homing-reading` asks for.

## Running `inset` again

Build with `CARGO_INCREMENTAL=0 RUST_MIN_STACK=8388608
CARGO_PROFILE_DEV_OPT_LEVEL=1`, a target directory for each tree:
`cargo build -p sweep --example fate_hunt`. On a tree without the switches
(`fate.rs` as it stands there), copy `fate_hunt.rs` alone. Then, `<b>` the
base's binary and `<h>` the head's:

    <b> inset 0 60 > 56.inset.0;  <h> inset 0 60 > 67.inset.0
    python3 diffc.py inset.0      # reads 56.<name> and 67.<name>
    python3 nam.py 67.inset.0;  python3 ana.py 67.inset.0

A mutant, on this tree (`md.py` reads `i.none` and `i.<switch>`):

    <h> inset 0 60 | LC_ALL=C sort > i.none
    REVIEW_M=noown <h> inset 0 60 | LC_ALL=C sort > i.noown
    python3 md.py noown

At 3877f5d207 against 3540e9595c, `inset 0 60` is 1,136 lines: 1,043 the same,
83 uncut there and divided here, 10 refused there and built here. `noown`
changes 39 of them: 6 refuse and 33 fall back to `uncut`.
