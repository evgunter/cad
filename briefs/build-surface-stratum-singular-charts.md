# The surface stratum on carriers whose chart has a singular point

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`).

**Branch:** `embed/near-region-singular-charts`, cut from `origin/main`. The repair is in `crates/topo/src/cell_region.rs`, which main holds in full. The body that shows it needs the rest ask wired: for that, a scratch merge of `origin/embed/rest-ask-wired` and `origin/embed/rest-head-edge-any-carrier`, never pushed.

## The defect

An unshared edge that leaves a face from a shared vertex is read as a head while it is within the level (K·ε + ε) of the face, and past that as a rest. The head's **surface stratum** covers a piece whose feet lie inside the face: it asks `near_region_lifted` whether the carrier's points near the piece are all in the face. That function answers `Undecided` at once where `chart_singular(surface)` holds. That is every torus, sphere, spindle and cone, wherever the piece is.

So an edge that leaves such a face over its interior, at a sine under about 0.91, has its head stop at the vertex's reach, still within the level. The rest then holds that stretch and is refused, on a valid body. Measured by the rest-ask lane on `a_reflex_corner_on_a_cells_side::the_coaxial_seam_is_embedded_at_f64` (`sweep::all`): a circle edge of radius 0.05 leaves a torus face (radii 1 and 0.2) at sine 0.5. It passes the level at chord 2.2e-8, and the head stops at 1.1e-8.

## What I read in the code (check it; it is a hypothesis)

- `Near`'s argument is on the **carrier**, not its chart: every ball of radius under a quarter of the carrier's reach cuts it in one disc, so the set is connected. A sphere's pole is no singular point of the sphere, and `clear_of_singular` already leaves the poles out for that reason. A ring torus's axis is farther from the torus than its reach, `min(r, R − r)`, so the quarter-reach check already excludes it. On both, the stand-down looks to cost the reading and to protect nothing in step 1.
- Step 2 is a separate matter. `placement_band` also stands down on `chart_singular`, because the point door reads a singular point through margins of its own. A station then is placed at the band, not at the trim's certified error. Say what that does to a station near the leave, whose foot stands about the level's chord from the vertex, and whether the pole or the axis itself can be the station.
- A cone's apex is a true singular point, and `carrier_distance::reach` has no reach for a cone, a spindle or a spline. A cone away from its apex does have one near the piece. `piece_farthest_from_carrier` has to read a cone too.

## Do

1. Reproduce the short head on the body above, asked alone.
2. Decide, carrier by carrier, what the stand-down protects. State the argument for each carrier you admit where the code decides it: what makes the set connected, and what makes one station speak for all of it.
3. Build the sphere and the ring torus. Show by measurement that the head reaches its leave on the body above, and on one edge leaving a sphere face over its interior.
4. **The cone:** an edge leaving a cone's face over its interior is as ordinary as the torus's. If a reach local to the piece is short to state and to decide (a bound from the piece's distance to the axis or the apex), build it in the same unit, with its argument. If it is not short, file it as a P1 row with a witness, and stop there. Spindles and splines: file, do not build, unless what you build covers them for free.

**A wrong `Inside` is a silent wrong verdict**: the head runs over a stretch where the face is not there, and that stretch is never asked as a rest. Write every row with that in mind.

## Rows and mutants

- The head reaches its leave on each carrier admitted, at `f64` and `Interval`, turned and as built.
- A piece whose nearest carrier points lie across the trim is never read `Inside`: beside a trim edge, at a reflex and a convex corner; with a sphere's pole inside the set, and with the pole a vertex of the trim; on a torus with the piece near its inner equator, and one with `R − r` so small that the quarter-reach check refuses.
- A sampled check, with counts: over random pieces read `Inside` on each carrier admitted, no sampled carrier point within the reach lies outside the face, by a membership test that shares nothing with the kernel.
- Mutants, each red on a named row: the quarter-reach check off; the piece's distance to the carrier taken as zero; one boundary stop dropped; the station placed at the wrong band, if you change that; whatever your cone argument rests on, dropped.
- `topo::all`'s fast set, and the slow rows that read a rest head. Time per body before and after on PR 9718's bodies.

## Tracker

File a row under `work/embed/` for the defect, P1, with the witness, and close it on the branch.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before any draw): a mistake is a silent wrong verdict, in one function with a short argument. Copy this line into the row.

Marker: `SURFACE STRATUM READY <head>`, at most 90 lines. Then hold the head still. If the argument fails on a sphere or a torus, stop and say so instead.
