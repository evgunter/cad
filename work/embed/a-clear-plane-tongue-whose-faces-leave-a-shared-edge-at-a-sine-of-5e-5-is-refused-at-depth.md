---
id: a-clear-plane-tongue-whose-faces-leave-a-shared-edge-at-a-sine-of-5e-5-is-refused-at-depth
kind: issue
title: A clear plane body whose two faces leave their shared edge at a sine of 5e-5 is refused at the depth floor (the tongue, y0 <= 1e-3)
status: closed
opened: 2026-12-06
priority: P1
cost: M
closed: 2026-12-20
---

## Finding

Measured 2026-12-06 for the EMBED program on `embed/near-locus-probe`,
and reproduced on `origin/main` at `f2c44841aa` (fixture alone, gate
profile, both scalars, `ε = 1e-9`).

The pair `A, B` of the clear tongue (`the_tongue(5·band, y0, 0.2, xt)`,
`crates/topo/src/near_run_bodies/rows.rs`, described in
`a-station-off-a-faces-trim-by-less-than-the-band-convicts-a-valid-plane-body-of-crossing.md`),
asked alone through `clearance::embedded`. The fixture's own `budgets()`
are depth 40 and 65 536 pairs.

| y0 | xt | sine(A,B) | verdict | splits |
|---|---|---|---|---|
| 1e-2 | 1.5 | 5e-6 | Embedded | 2397 |
| 1e-3 | 1.0 | 5e-5 | Refused(Budget{Depth 40}, A 7v1, B 1v1) | 19978 |
| 1e-3 | 1.05 | 5e-5 | same | 13941 |
| 1e-3 | 1.2 | 5e-5 | same | 12653 |
| 1e-4 | 1.01 | 5e-4 | same | 14152 |

The body is plane-faced and tier 3 passes it. `B`'s nearest part away
from what the pair shares is `T`, five bands over `A`, `y0` to `xt − 1`
from `S`. Its run times the sine is at least 5e-8 (five bands) in every
row: 5e-8 at `y0 = 1e-3, xt = 1`, 2.5e-6 to 1e-5 in the others.

**Not** `work/embedchart/a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents.md`'s
defect: with `clearance::cut_at` forced to the midpoint (that row's
separating probe), every reading and split count above is unchanged.
Not traced further. The raising site is the depth floor, not a
`departure` return; the cell chain that splits to it is not recorded.

Reproduction: `cargo test -p topo --lib the_clear_tongues_pair_is_read
-- --ignored --nocapture` on `embed/near-locus-probe`.

### The revolved notch turned (EMBEDCHART, 2026-12-06)

The same shape on cones: the revolved notch's control
(`crates/topo/src/revolved_notch_bodies/rows.rs`, `the_revolved_notch(clear(), pose)`),
built turned 0.7 rad about `(1, 2, 3)` through `(0.3, −0.2, 0.1)`, and
its finished mirror across a generic plane, read `P` against `T` alone:
`Refused(Budget { Depth { 40 } })` at ε 1e-9 and 1e-12, both scalars,
and `Embedded` at 1e-6. Turned, that is also the whole body's verdict. `T`
rises from `S`'s narrow rim, five bands over `P`. As built, a hundred
units out and at non-dyadic coordinates it is `Embedded`. A midpoint
`cut_at` reads the pair the same. Pinned there by
`the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`.

## 2026-12-06: not the shallow dome's root (EMBEDCHART)

The curved shallow-angle neighbour
(`work/embedchart/a-sphere-meeting-a-cylinder-at-a-shallow-angle-splits-to-the-depth-floor-at-the-circles-seam-vertex.md`)
was traced to a sphere cell wholly off its face that the face's extent
did not read missed (`Extent::Wraps` dropped `v` on a chart with
poles), not to a separator at a shallow crease. A plane face takes no
`Wraps` arm, so that fix does not reach this row, and its trace stays
to be done.

## 2026-12-06: measured on four trees, traced (embed/notch-trace-probe)

Probe branch `embed/notch-trace-probe` (`crates/topo/src/notch_trace_probe/`,
ignored rows with their run commands; `NOTCH_TRACE`/`NOTCH_TRACE_ALL` logging
in `clearance.rs`, log only). Gate profile (dev, opt-level 1), one test
thread; the tongue and the notch are scratch copies, the same on every tree.
Main read at `484053697` and `48c5d09580` (identical receipts); each branch
merged locally with main `d257156bd7`. f64 and Interval agree, and 1e-9 and
1e-12, unless noted; splits and time at f64, 1e-9.

| reading | main | `wedge-clears` | `near-run` | `no-run-gate` |
|---|---|---|---|---|
| turned `P`,`T` | `Depth{40}`, 4825 splits, 0.5 s | same | same | same |
| mirrored `P`,`T` | `Depth{40}`, 4835 splits, 0.6 s | same | same | same |
| turned whole | `Depth` on `P`,`T`, 37329 splits, 7.5 s | `Depth` on `P`,`T`, 5145 splits | `RunCuts{4096}` on `back`,`S` | as `near-run` |
| tongue `A`,`B`, y0 1e-2 | `Embedded`, 2397 | `Embedded`, 23 | `Embedded`, 2397 | `Embedded`, 2397 |
| y0 1e-3, xt 1 | `Depth{40}`, 19978 | `Uncertified{A, B, Edge S, Departure}`, 180 | as main | as main |
| y0 1e-3 xt 1.05, 1.2; y0 1e-4 | `Depth{40}`, 13941 / 12653 / 14152 | `Embedded`, 45 / 30 / 69 | as main | as main |
| tongue whole, those four | xt 1: `Depth` on `B`,`A`; others `Crosses(B, G)` at f64 (station-off-trim row) | `Uncertified{B, F, Departure}`; xt 1 `{B, A}` | as main | `Depth` on `B`,`A` |

At ε 1e-6 the notch's `P`,`T` is `Embedded` everywhere; the tongue's four
rows still refuse (its sine is `h/y0` and grows with ε). `no-run-gate`'s
cell chains for `P`,`T` and the tongue are bit-identical to main's.

**`P`,`T` (main and `no-run-gate`).** 2,300 undecided distance readings at
depth 36 to 40, along the whole rim `N0–N1` (θ −0.908 to −0.293): `P` cells
at `r` 0.997 to 1.005, `T` cells from the rim up, 3.4e-3 to 7.8e-3 wide;
they never shrink to a point. Box `separation` reads `[0, …]`, and
`support_separation` (`Hull::Jet::support`) −4.9e-6 to −7e-8 against the
band 1e-8 (−7.6 at the root, where `T`'s window is the whole turn). The
truth: `T` meets `P` nowhere; its rim stands 5e-8 over `P`, five bands, and
`T` rises at 45°. Decidable: the same support with the frame's legs dotted
with `n` first (the probe's `framed_separation`, logged, never read) reads
every one of the 4,826 undecided readings, the root's included, at
`≥ 5.000e-8`: the true clearance.

**What separates the poses.** As built the pair is decided before a split:
`P`'s box is `z = [0, 0]` and `T`'s starts at 5e-8, so `separation` alone
parts them. Turned or mirrored, a plane cell's box is as thick as the cell,
and the support reading that should not depend on the pose does: the cone's
partials are enclosed component by component in world coordinates, so their
dot product with a tilted `n` does not cancel (about `v·Δu²` loose: −1.2e-6
on a 1.5e-3 cell). The depth floor comes at cells 3e-3 wide because depth
counts splits of the pair, both cells, both axes: about ten halvings an axis.

**The tongue (main and `no-run-gate`).** 3,257 to 5,372 undecided distance
readings at depth 38 to 40 per row, along a line: `B`'s cells straddle its
free edge `T` (`y = y0`, `z = h`) for `x` from `xt` to 4, `A`'s end at its edge
`y = 1.2·y0`; 2e-3 to 4e-3 wide, 0 to 3 m from `S` and `S1`. `support_separation`
reads −6e-8 to +9.96e-9, under the band, because the cell's carrier runs past
`T` towards `y = 0` (at `xt = 1` it reaches the line where `B`'s plane meets
`A`'s, exactly 0). The truth: `B`'s face there is at `z ≥ h`, 5 bands over `A`.
The frame-local bound does not help (no reading clears): the cell holds `B`
only on one side of `T`. A cell `(h − band)/t = 8e-4` across clears; depth 40
stops at 2e-3, half its splits spent along `x`. The class of
`work/embedwalk/a-cell-off-its-face-beside-a-curve-is-kept-and-the-distance-split-reads-its-rectangle.md`.

**Cause.** The turned and mirrored `P`,`T`: (b), a reading loose where a
tighter bound is in reach, `Hull::Jet::support`'s world-coordinate dot
product (the same as the mirrored `S`,`P`), no tree in flight changes it, and
the true least clearance is 5 bands. The tongue: (a), `wedge-clears` reads
three of the four `Embedded` and `xt = 1` `Uncertified{Departure}` at `S`'s end
vertex `S1`, where `T` begins; under it, the distance arm reads a straddling
cell's whole rectangle. The price is set by `P`,`T`: one reading to restate
(frame order in `Hull::Jet::support`), which every curved cell's distance arm
rests on, so its audit row and the suite's fallout come with it; the tongue
rides `wedge-clears`, `xt = 1` aside.

## 2026-12-06: the revolved notch's half reads `Embedded`; the plane tongue's is not that cause (`embed/framed-support`)

The revolved notch turned and mirrored, `P` against `T` alone, at
`332c835a9d` (gate profile, one thread): `Embedded` with 0 splits at ε
1e-9 and 1e-12, both scalars, against main's `Depth{40}` at 4 825 to
4 871 splits. Cause: `T` is a cone, and its support along a direction
read each partial enclosed in world coordinates
(`a-curved-cells-support-along-a-direction-loses-its-cancellation-off-the-axes`).

The plane tongue (`the_tongue`, on `embed/near-run`) is not reached by
that fix: a plane chart's support was `⟨o, n⟩ + u·⟨u_ref, n⟩ + v·⟨v_ref, n⟩`
in both forms (its partials are constant), so the reading that refuses
it is elsewhere: the trace above puts it at a straddling cell's whole
rectangle, which `embed/wedge-clears` reaches. Not measured on this
branch, the fixture being on `embed/near-run`. What remains of this row
is the plane tongue's half.

## Re-measured (2026-12-20, EMBED measurement lane)

On `origin/main` `faae27bf1b` (near-run in), gate profile (dev,
opt-level 1). Probe: an ignored scratch row beside
`near_run_bodies/rows.rs` that builds `the_tongue(5·band, y0, 0.2, xt)`
and asks `clearance::embedded` of `A`, `B` alone and of every face, at
the fixture's `budgets()` (depth 40, 65,536 pairs). Not committed.

**(1) The witness.** `A`, `B` alone is `Embedded` in every row, at f64
and Interval, ε 1e-9, 1e-12 and 1e-6:

| y0 | xt | f64 1e-9 | Interval 1e-9 | f64 1e-12 | f64 1e-6 |
|---|---|---|---|---|---|
| 1e-2 | 1.5 | `Embedded`, 23 splits | 23 | 23 | 23 |
| 1e-3 | 1.0 | `Embedded`, 194 | 200 | 187 | 183 |
| 1e-3 | 1.05 | `Embedded`, 45 | 45 | 45 | 45 |
| 1e-3 | 1.2 | `Embedded`, 30 | 30 | 30 | 30 |
| 1e-4 | 1.01 | `Embedded`, 69 | 69 | 69 | 69 |

The other half, the revolved notch turned (`P` against `T`), is pinned
by `revolved_notch_bodies::{at_f64,at_interval}::rows::the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`,
which passes at ε 1e-9, 1e-12 and 1e-6: every pair and the whole body
`Embedded` in all four poses and the mirror.

**(2) What moved.** The plane half: `embed/wedge-clears` (PR 8359,
merged `a9b26d2807`), as this row's 2026-12-06 trace predicted for three
rows; `xt = 1`, which that branch read `Uncertified{Departure}`, now
certifies too. The notch half: `embed/framed-support` (PR 8643, the
cell's cover along a direction, `geom::Surface::cover_over`), merged
2026-12-10.

**(3) Cause.** Nothing of this row's witness refuses. The whole tongue
body still refuses, and that refusal is not this row's: `B` (1v1)
against the needle `G` (9v1) refuses `OpensWithinBand` at vertex `Tb`
(14v1), edge 20v1, in four rows at every ε and both scalars, and at
`xt = 1` `Uncertified { B, G, Edge 21v1, Departure }` at 1e-9 and
1e-12 (at 1e-6 the `xt = 1` body is `Embedded`).
`tongue_rows::*::the_control_tongue_is_never_told_it_crosses` pins the
same refusal as a known wrong one, and it stays open on EMBEDCORNER's
`the-departure-levers-a-corners-edge-sine-at-the-run-across-its-shared-edge`.

**(4) Class (a)**, closed by what landed: the witness above.

## Closed (2026-12-20, EMBED orchestrator)

Closed on the re-measure above: on main the witness reads `Embedded` at every ε and scalar measured, by what landed. Any refusal still standing in the same body is another row's, named in that section.

## 2026-12-23: the whole tongue is `Embedded` once no run gates a cell (PR 8537)

The refusal of `B`, `G` named in (3) above is removed with the lever that
its argument rested on, and `tongue_rows::*::the_control_tongue_is_embedded`
now pins the body `Embedded` (`Interval` at ε 1e-12 apart:
`the-control-tongues-pair-a-g-refuses-departure-at-interval-at-eps-1e-12`).
