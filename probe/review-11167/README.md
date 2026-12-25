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
