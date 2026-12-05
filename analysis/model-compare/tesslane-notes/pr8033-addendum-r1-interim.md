PR 8033 addendum, INTERIM (22 min in), head 70bacbec5e. No MAJOR so far. Trending APPROVE-WITH-FIXES, with one finding against claim 4(b) that should change a tracker row before merge.

FINDING (MINOR, DEMONSTRATED): the image's piece-break cut is NOT dead, so the P4 row scheduling its deletion rests on a false premise (`tesslane/a-projected-nets-parts-are-cut-at-piece-breaks-no-row-reads`).
- Probe (local geom-brep row, my own target dir): a one-span rational arc (10°–90°) of the inner or outer equator of a thin ring torus, R = 2, minted by `chart_pcurve` on `Surface::Torus` with `RingTorus::fixture(2, r)`, asked over (0, 1).
- Head: every case answers (e.g. r = 0.001, inner, 90°: (1.657, 6619)).
- With the mutant `cuts.extend(breaks…filter(|&k| k > lo && k < hi && false))` at speed.rs:487:
  - r = 0.01: inner 90° → ThroughSingularSet.
  - r = 0.001: inner 10°/30°/60°/90° and outer 30°/60°/90° → ThroughSingularSet.
  - r ≥ 0.02 is unchanged.
- The same arcs as an unminted one-piece image refuse on the head too: 0.001 at every angle, and 0.01 at every angle except 20° and 60°, at all 101 turns.
- Mechanism: the arc lies in the core circle's plane, r off the core. Halving against the core doubles per level, spends `PART_RESTRICTIONS` (512) at about 2L/r, and the leftover box's ρ upper bound (its far corner) overshoots R, so the tube lever reads 0. The mint's piece breaks shorten the part enough to fit the budget.
- The PR's budget row (`a_net_beside_a_torus_core_circle_spends_its_budget_and_is_bounded`) offsets its arc 1e-3 in z, where the box's z gap gives the lever exactly. The in-plane case is the one that fails.
- In the mesh a torus face turns ThroughSingularSet into UnsupportedCurve. A body: an imported thin ring whose equator edges are rational NURBS quarter circles.

Also run so far:
- Turn-spread sweep: 6 arc angles × 101 turns (96 even + 5 near-axis) over sphere parallels at z = 0 to 0.9999, a cylinder, a cone, a tilted sphere circle, torus meridians at r = 0.5 to 1e-3, and torus inner parallels. 0 answered asks under the true speed; worst spread 1.262 (sphere parallel z = 0.99, θ = 179°); worst bound/true 1.579 (torus meridian r = 1e-3). The 2.0 allowance holds on everything I drew.
- A segment d = 1e-3…1e-15 off the axis: halving ends on the cap and reads exactly 2/d, sound, under 1 ms.
- Float ends: scale 1e±150 sound; weights 1e-150/1e150 and scale 1e300 refuse NetUnbounded; a weight of 1e-300 is sound.
Continuing: the mutant table, the moved cells against e9e and main (digest hook), the 1e-12 stand-downs and the hosted run, subnormal weights, the items, style.
