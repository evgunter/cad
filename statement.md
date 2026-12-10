# Design fork: shape A of the apex census — a cone cell beside a shared ruling that the walk never halves across

## The problem

`crates/topo/src/clearance.rs` walks the cell-pair tree of a body's faces and
asks `crates/topo/src/injective.rs` to certify each pair that shares a cell
(an edge, a vertex). Where a reading cannot decide a cell it answers
`Outcome::Split` with a `Refine { side, axis: Option<Axis> }` (PR 8901): the
side that failed and, where the reading knows it, the chart axis to halve.
`split_by` halves a named axis first; otherwise it picks by proxies
(`Axes::Metric`, `TURN_FLOOR`, the apex collapse rule; `LEAN` picks the side).
Today only one ground names an axis: `zero_of`'s two opposite zero sides,
which is self-limiting (it stops naming once the sides are parted).

**Shape A** (the census row `work/embedcone/the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex.md`):
a cone face and a plane through its apex sharing a ruling. A cone cell beside
the shared ruling stays 0.049 wide across the ruling (`u`) at depth 40 while
its departure sine straddles zero (`[−0.053, 0.004]`); the centred rate's
`n·Φ_uv·Δu` term is what keeps it straddling, and only halving `u` shrinks it.
Near the apex the cell is narrower across than along in metres, so the walk's
metric proxy halves `v`. Result: `Uncertified{Departure}` at the shared edge in
tests such as `a_plane_through_a_30_degree_cones_apex`, `r1_other_half_angles`,
`r1_partial_windows`, the sliver a thousandth past a graze.

## What has been measured (do not take it as a recommendation)

The row `work/embedcone/a-straddling-rate-names-the-axis-to-halve-under-a-bound-the-walk-keeps.md`
records every attempt with run ids. In short: naming the axis from the reading
when a rate straddles clears A on the census and guard rows, but every rule
tried within the reading alone either starves or regresses elsewhere — a torus
cut off its axis (named `v` halvings while `u` is never halved, `Budget(Pairs)`),
a filleted corner's ball at `Interval` (a named chain toward a sphere's pole,
where the sine straddles while the rate is signed), crossing rods turned, a
bracket's pinned refusal faces. Narrowness limits of 4×–64× either lose A or
fail the torus. Probe branches: `embedcone/rate-axis-harness`, `-fix3`,
`-fix4`, `-depth-trace`. Cost is not an issue (same-process A/B, run 48582427440).

## The question

What should decide which axis the walk halves for a cell whose reading fails
because a quantity straddles zero, so that shape A is certified and the torus,
the ball, the rods and the bracket are not starved — and which layer owns
that decision? Ownership matters: `clearance.rs` is EMBEDWALK's ground (its
open rows on thin tubes and the thin torus touch the same choice, and its
draft PR 8769 edits the same file); `injective.rs` is shared.

Constraints: an axis choice moves cost, never a verdict (soundness is not at
stake); the program's poses (as built, turned, a hundred out, mirrored,
non-dyadic) at f64 and `Interval`; the laptop is shared and overloaded, so
measure on hosted `probe.yml` (`gh workflow run probe.yml --ref <branch> -f
package=<pkg> -f filter='<expr>' [-f slow=true]`), branches under
`embedcone/fork-rate-<label>-*`, never build locally unless a tight loop is
unavoidable (then `local-scripts/with-build-slot.sh -n` and a copied target dir).
