# Unit: the tour builds its frames at its own scalar

Rows: `work/scalar/the-tour-enters-computed-frame-inputs-through-from-computed.md` (P2, E), and the tour's bullet of `work/scalar/f64-data-left-lifted-when-the-built-at-t-unit-closed.md`. Both are children of the P1 `from-computed-claims-a-zero-tangent-at-a-dual`. Common brief: `briefs/implementer-common.md`. Branch `scalar/the-tour-builds-its-frames-at-its-scalar` from `origin/main` as you find it.

**What is wrong.** `demos/tour` computes a blade's, a leaf's or a spine's frame inputs at `f64` and pushes them into its scalar `S` with `S::from_computed`. The demos are written as a user would write them, and a user would never reach for that call. A dual then reads each as fixed.

**What to do.** By DL5.2's table (`crates/geom-core/README.md`): inputs derived from authored numbers are built at `S`, through the public doors. A start point and tangent read off a spine that is itself `f64` data are constants, and enter as constants do. If the façade has no door for what the scene needs, that is a finding about the façade: file it, and do not work round it.

## Done when

- `grep -rn "from_computed" demos` finds nothing in a scene;
- the tour's default walk is green, with its goldens unmoved or each move explained. A last-place move in a coordinate is expected where a product is now taken at `S`; a verdict that moves is not;
- the tour's own clippy and fmt pass (the demos are roots of their own, outside `--workspace`).

Leave the tour's other uses of `from_f64` alone unless they sit in the same expression. Your unit rows stay open: I close them.

No review lane: I read this one myself. Keep the diff small enough to read.
