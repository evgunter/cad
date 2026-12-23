# Probe: a torus face's reflex corner

Scratch only: nothing merges from this branch. On main `64e4cd14c0`, all of
it behind environment variables, so with none set the code is main's.

- `PROBE_FACT`: the carrier arm takes a projected row's zero as held,
  for ANY row, with no check that tier 3 decided it (`Curved::run_zero`).
- `PROBE_FRAME`: a convex corner of a row and an edge straight in the
  chart is read in columns along that edge (`probe_frame`). It does not
  look at the curve's copies a whole turn on.
- `PROBE_FOLD`: the stand-in used before the frame: a step under 1e-13
  reads as zero (`stays_behind`).
- `PROBE_TRACE`: one line for each small cell pair at a shared vertex.

`crates/sweep/tests/probe.rs` asks `clearance::embedded` of one boolean:
`CASE` names the tool (`b3` is the statement's bar; `s3`, `o1`, `o2`,
`off3` are the half-spaces), `OPS` a list of `sub,meet,rsub,join`.

    CASE=s3 OPS=sub PROBE_FACT=1 PROBE_FRAME=1 \
      cargo test -p sweep --test probe -- --nocapture

The `.py` files recompute the corners from the surfaces.
