# Unit: a dual keeps its spline's value view

Row: `work/scalar/a-foot-on-a-spline-at-a-dual-bounds-the-carriers-speed-afresh.md` (P2, E), which you filed. Common brief: `briefs/implementer-common.md`. Branch `scalar/a-dual-holds-its-value-view` from `origin/main` as you find it: PR 9957 is in it (`4ec07272f03`).

**What is wrong.** Since PR 9203 a foot at a dual searches on the carrier's value view, which is a new copy for each foot. Its memos start empty, so each foot bounds the net's speed again, and covers the net again where a bracket is posed: 2 to 88 ms a foot, growing with the net, where it took 3 to 4 µs before.

**What to do.** Your row's first fix: the spline holds its projection, filled on first read on the terms of its other memos. Look first at who else projects a carrier at a dual, because the same copy may be paid elsewhere (`value_view` and `Real::view` callers).

## Done when

- many feet on one spline at a dual take the restrictions, and read the speed bound, that one foot does: counted and not timed, for the clamped and the periodic spline. Red without the hold;
- a curve that a move, an edit or a reversal builds starts with none;
- `f64` and `Interval`, whose view borrows, pay nothing: no field that they fill, and no copy;
- your table is measured again, against `78165e506`'s column. If a dual's foot is still far from it, say what is left.

No review lane: I read this one myself.
