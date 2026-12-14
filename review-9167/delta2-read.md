# Second delta read of PR 9167 at 4e64eea8 (reviewer probes)

`delta2-instrumentation.patch` applies to 4e64eea8: `REVIEW_JET_SCALE` (the
torus jet's coordinate bounds), `REVIEW_REACH_SCALE` (the reach door's box),
`REVIEW_NET_SHIFT` (the carrier net's C' scaled by 1 + x), `REVIEW_SLACK` (the
stored-curve row's allowance), and an oracle row for the in-box meridian.
Mount `crates/geom-brep/src/review_verdicts.rs` for the band-edge probe.

Band edge, 756 f64 poses, head against main d950dab7: scale 1: 12 lost, 0
gained, 0 wrong; 0.3: 0 lost; 0.054: 0 lost, 17 gained, 0 wrong.
Reach x10, x1.01, x0.99, x0.1: the meridian row is red each time.
Net: allowance x0.5 passes, x0 gives 57 misses; shift 1e-13 gives 670 misses;
main's production under the row gives 2245.
In-box meridian's worst true distance: 2.5e-13 m at the row's offsets.
