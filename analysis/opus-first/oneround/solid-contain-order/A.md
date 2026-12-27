# Review of `oneround/solid-contain-quotients` at `41a5e69c0b62` (PR 11880), against `bc19e36a7bc0`

## VERDICT: NOT-MERGEABLE-AS-IS

The order rule is much better than main's. In 40 point-by-point comparisons, about 48,000 points, no point that main reads right is read wrong here, and none that main answers is refused. Of main's 867 wrong points beside a long blade, 264 are left.

Two things stand against it. A slow row of the unit's own suite is red at the least ε on 3 of the 7 seeds that I ran, and it is this unit's order that makes it red. And the head still answers points wrongly through two holes in what its module doc calls a proof: beside a long thin blade, to nearly a metre off it, and beside a thin ring. Both holes are on main too, and the unit closes the P0 row that the first belongs to.

"R" is the rounding reach, "Kε" ten ε. Every probe is `f64` unless it says otherwise.

## Findings

### MAJOR 1. A slow row of the unit's own suite is red at the least ε, on 3 of 7 seeds

`crates/topo/src/solid_contain/waiting_rows/on_demand_against_first_rows.rs`, `a_side_read_over_a_box_is_every_members`. DEMONSTRATED. Confidence: sure.

The row draws a fresh seed each run. My build is the head with plants behind an environment switch, none of them on, and with the `#[test]` mark dropped from other files. It passes at 1e-9 and at 1e-6 (4 seeds each), and at the least ε it is red on `0x7715046babee10e1` (the first run, seed not chosen), `0x22` and `0x55`, and green on `0x11`, `0x33`, `0x44` and `0x66`:

```
CAD_TOLERANCE_EPS=1.37e-12 CAD_FUZZ_SEED=0x22 <topo test binary> --exact \
  solid_contain::waiting_rows::on_demand_against_first::a_side_read_over_a_box_is_every_members --nocapture
cylinder Tally { rays: 120, answers: 34, .. wrong: 0, .. beside: [128, 128], otherwise: [8, 8], .. }
assertion `left == right` failed:  left: ([8, 8], [0, 0])  right: ([0, 0], [0, 0])
```

The box over a cylinder body reads `Ok(None)` with no escalation left open, and each of its members reads `Ok(Some(Out))` on the same ray (printed by a line that I added: `ray ([0.99999.., 1.07e-8, 0.2776], [4.4e-6, -8.7e-6, 0.99999..], -8.0): box Ok(None), member Some(Out)`). The box does not show an order that its members show, sums the two crossings to zero, and ends the ray without saying that it stood on an order it did not have (this step is read, not traced): `first_count_as` puts the orders it lacked on the record only with a fault. That is what the row's comment forbids ("no member beside one may refuse, or answer another side"), and what the PR body says cannot happen ("a box still answers only what each of its members does"). What it costs is a ray: the final sides that the row judged were all right (`wrong: 0`).

It comes with the new order. With the order put back to the advances for all pairs (my plant `adv-all`), `0x22` and `0x55` are green, and `0x7715046babee10e1` is green with that done for a plane against a curved carrier alone. Either means by itself (`no-along`, `only-along`) is green on `0x7715046babee10e1` too: it takes the two together. The PR body says the slow rows of `solid_contain` pass at the three ε. One run with one seed can say that. As I read the workflows, the nightly runs the slow set at the least ε, so it would be red on some nights. I did not run the row on main's own build.

### MAJOR 2. The lever leaves out the advance over the sine, and points nearly a metre outside a blade read inside it

`crates/topo/src/solid_contain/along.rs`, `OnSurfaces::lever` and the module doc's "Along the ray, where the two levers together are within the rounding reach". DEMONSTRATED. On main as well (worse there). Confidence: sure.

A plane's advance is `offset / (d·n)`, and `d·n` is itself a rounded sum, good to about `u`. So the advance is good to `(|q| + |stored|)·u/sine` **and** to `|t|·u/sine`. The lever counts the first, and takes `|t|` only by `max`, never over the sine. Where the ray's start and the carrier's stored point are near the world's origin and the crossing is far, the lever is within `R` and the place is off by tens of Kε. The `along` margin is a proof by itself, so nothing else is asked.

The probe is a blade `(0,0) (1,-w) (1,w)`, extruded 5 m to 975 m, a cavity of a block. The start is within about 8 m of the world's origin, where the blade's near end is, and the ray runs nearly along the sharp edge. The ray is the schedule's fourth, `(0.5, 0.25, 1)`, because an axis ray has `d·n` exact. Three small bricks set the axis rays aside. The start's side is read off the wedge in its own frame.

| ε | crossing out to | lean of the ray | points | main wrong | head wrong | right on main, wrong here |
|---|---|---|---|---|---|---|
| least | 750 m | 1e-4 to 1e-2 | 1,500 | 225 | 106 | 0 |
| least | 750 m | 1e-7 to 1e-3 | 1,726 | 301 | 44 | 0 |
| least | 300 m | 1e-4 to 1e-2 | 2,000 | 179 | 91 | 0 |
| least | 200 m | 1e-5 to 1e-1 | 1,457 | 77 | 11 | 0 |
| least | 50 m | 1e-5 to 1e-1 | 2,945 | 77 | 4 | 0 |
| least | 5 m | 1e-5 to 1e-1 | 3,212 | 0 | 0 | 0 |
| 1e-9 | 750 m | 1e-7 to 1e-3 | 1,724 | 8 | 8 | 0 |
| 1e-9 | 750 m (1e-4 to 1e-2), 200 m, 50 m, 5 m | as above | 9,118 | 0 | 0 | 0 |

At 1e-9 the eight stand 0.16 mm to 0.3 mm off the blade (the six that were printed), which is over 100,000 ε. On the schedule's fifth ray, at a lean of 1e-7 to 1e-3, none of 1,281 was wrong at either ε.

```
CAD_TOLERANCE_EPS=1.37e-12 ./all blade 1 700 750 3 1 3e-5 1e4 1e-4 1e-2 8
WRONG Out: outside 8.537e-1 m, w 1.758e-7, lean 2.496e-3, t 565.4, q [1.109.., -0.872.., -0.103..]
  the cut of a 5.00e-2 m block, corner 1 at q, is lost with no refusal
cuts asked 8, lost 8, refused by a door 0
eps 1.37e-12 len 750 ray 3 guard true: 700 read (700 inside), wrong 53, refused 0
```

**At all eight of the points where I asked for Booleans, one was wrong with no refusal**: of the eight 5 cm blocks with a corner at the point, each clear inside the host, one is subtracted and changes nothing. That is the defect of the P0 row that this PR closes.

What does it, on the same draws: with the advances taken out (`no-along`) every line that I ran (750 m and 200 m, both ε) falls to 0; with the advances alone (`only-along`) the counts are the head's; with `|t|` added into the lever's sum, over the sine, they fall to 0. All 182 rows that I ran under those plants are green under each of the three.

### MAJOR 3. A torus's root is placed off its crossing by more than Kε, so points in and beside a thin ring read wrong

`crates/geom-brep/src/quartic.rs`, `depressed_quartic_roots`' rung 2 (not changed here), as read by `along.rs` (`order`), `torus_ray.rs` (module doc: "good to the quartic's rounding over the slope") and `solid_contain.rs` (`reach_reading`: "the root's own residual being zero"). DEMONSTRATED. On main as well, point for point. Confidence: sure.

Where `q̂/lever²` is in the band's zero the quartic is solved with `q̂` *set* to zero. Its doc says that the root error is "bounded by the band itself". It is about `ε·R/(8r)` over the sine. `line_torus_roots` against the crossing found by bisection, R = 1.5 m, at `f64` and at a point `Interval`:

| R/r | root off by, at the least ε and 1e-9 | the `Interval` enclosure |
|---|---|---|
| 3 | 0.6 ε | misses the crossing |
| 30 | 5.6 ε | misses it |
| 100 | 18.7 ε | misses it |
| 300 | 56 ε | misses it |

No charge covers this and no lever speaks of it, and it is the same at every ε. At R/r about 300 and a ray within an ε or so of square to the axis:

- **one plain ring and a point 12 ε to 60 ε off its outer side**, read on the first ray: 95 of 600 wrong at the least ε, 69 of 600 at 1e-9. `WRONG Out: R 4.7875 r 9.069e-3 .. elevation -35.5 eps`;
- **a point deep in a ring-shaped cavity** (0.4 mm in the one shown), a second cavity 12 ε to 60 ε clear of it: 62 of 400 wrong at the least ε, 40 of 400 at 1e-9. The entry into the second is ordered before the exit from the first. `WRONG In: R 1.7583 r 4.701e-3 gap 12.6 eps, .. 299192733 eps inside`. All 62 come from the advances: with them taken out, 0 of 400. With the root's place wrong the plain ring is not cured by that (95 of 600 still), since there the root is told from the ray's own start.

Main and the head are wrong at the same number of points, and at none that the other reads right. At R/r about 100, 1 of 300 was wrong at each of the two ε. At R/r about 30 none of 1,200 was, nor any with the ray turned farther off square. At 1e-6 none was, and some were refused. I have no Boolean that a ring gets wrong: I asked for some, and my check of them was too weak to say either way. The spec row asked for the root's slack to be a length over its incidence. The unit takes the charge out and says that none is needed.

### MINOR 1. Either half of the order can be deleted, and the climb turned over for any curved carrier, with every row green

`along.rs` rows, `near_parallel_rows.rs`, `near_parallel_block_rows.rs`. DEMONSTRATED. Confidence: sure. I ran 182 rows of `solid_contain`, the walk, the side reader, the blocks and the families at the least ε under each plant (the table under C10). These are green on all of them:

- the off-surface reading taken out, advances alone (`only-along`);
- the advances taken out, the surfaces alone (`no-along`);
- the climb's sign turned for a sphere, a cylinder, a cone, or a torus;
- the stretch's ends left out;
- the order of two *curved* crossings put back to the advances (`adv-curved`);
- the torus's count at the turns not held to the ladder's (`torus-uncounted`);
- a waiting place's runs left out (`wait-no-runs`).

Two of them answer wrongly, and the 182 rows are green under both at 1e-9 too. With a cylinder's climb turned, 337 of 2,562 points beside a two-arc prism's edge read wrong at 1e-9. With `adv-curved`, 9 of 2,743 do, as on main; the head reads all of them right. The others I drew few points for, and saw none wrong. No row draws a pair of curved carriers, nor counts which of the two means showed an order: the `shown > 100` floor is met by the advances alone.

### MINOR 2. No fast row catches any plant of the order

`.config/nextest.toml` lists all seven new rows on the slow set. DEMONSTRATED for the 182 rows above. Every wrong-answering plant of the order (one reading for both, the least in place of the greatest, the levers left out or asked alone, the lengths from the ray's origin, the advances back) is caught by slow rows only. As I read `ci.yml`, a PR runs a slow row only where it adds or edits it, so one that breaks the order from another file learns of it at night.

### MINOR 3. The rows cannot draw the two poses that are wrong

`along.rs`, `rows::pose`; `near_parallel_rows.rs`, `past_a_wedges_edge`. BY-INSPECTION. Confidence: sure. The exact row pairs a shallow curved root with a plane met at a sine over 0.2, and never two shallow ones. Its tori have R/r of 1.1 to 4. The wedge row turns the ray onto `SCHEDULE[0]`, the x axis, where `d·n` is exact, and the edge is passed within 2 m. The body's "0 wrong" tables rest on the same draw.

### MINOR 4. The family that holds the reach does not draw a long reach

`crates/topo/src/admission_family_rows.rs`, `the_ray_reach_reads_its_exact_pose`. BY-INSPECTION. Confidence: likely. The spec's table is of a carrier of 1 mm to 10 m read up to 900 m off. The row now keeps the passage within the carrier's own size, and on the torus "the way to the root is held within about one" tube radius. So the case that opened the row is out of the family, and the comment argues that it needs no holding.

### NOTE 1. `reach_reading` takes the root to lie on the carrier

`solid_contain.rs`, `reach_reading`. BY-INSPECTION. Confidence: likely. Main added a tilt for a root read off its carrier. That is gone, and by MAJOR 3 a torus's root can stand tens of ε off. I built no body where a reach reads wrongly for it.

### NOTE 2. Refusals

In those 40 comparisons the refusals are the same, point for point. Two cones met near a rim are refused at over 60% of points at 1e-9, on main as here.

## The claims

- **C1. Falsified.** MAJOR 2 and 3. *Right on main, wrong here*: none found in any point-by-point draw. Between two arcs, and an arc and a plane, main is wrong at 23 of 7,309 points at 1e-9 and the head at none.
- **C2. Falsified** as a proof: the levers' condition is not complete for a plane (MAJOR 2), a wall's `d⊥` has the same shape (read only), and a torus's place is not a quotient's rounding at all (MAJOR 3). *Both off the surfaces, or no order* stands (executed: each half alone goes red). `past`'s most and least stand (read only).
- **C2b. Stands** (read only). The diff takes charges out and adds none. `rounding_reach_width` is a width off the band.
- **C3. Stands** (read only) for a wall, a sphere and a cone. The ends exchanged go red; the ends left out do not (MINOR 1).
- **C4. Stands** (read only), given a true order. A sum's missing orders are not on the record where the count answers, which is MAJOR 1.
- **C5. Stands** (read only): a spline's root, and a cone's with no side read. Filed.
- **C6. Falsified** for the root's place (MAJOR 3). The count at the turns stands (read, and the unit's rows run).
- **C7. Stands** (read only) for a root on its carrier; see NOTE 1 and MINOR 4. The bend left out is caught by two fast rows.
- **C8. Stands** (executed) for answers: no point that main answers is refused. Rays set aside per point, and time, I did not measure: my two builds were at different levels of optimisation.
- **C9. Falsified** as written: a box with nothing open reads other than its members (MAJOR 1), and the certified enclosure of a torus's root misses the crossing (MAJOR 3). I saw no box with a wrong final side.
- **C10. Mostly stands** for the slow rows, falsified for the fast ones:

| plant, at the least ε | caught by |
|---|---|
| one reading for both: off the later | `an_order_that_is_shown..`, `a_ray_counts_a_steep_exit..` (slow; also at 1e-9) |
| off the earlier | `an_order_that_is_shown..` (slow; also at 1e-9) |
| the least in place of the greatest | both of the first line (slow) |
| the levers left out | those two, the wedge's points, the wedge's block (slow; all but the block at 1e-9) |
| the earlier's lever alone | `an_order_that_is_shown..` (slow) |
| the later's lever alone | both of the first line (slow) |
| lengths from the ray's origin | the wedge's points (slow; at the least ε only) |
| the stretch's ends exchanged | `an_order_that_is_shown..` (slow) |
| the stretch's ends left out | **none** |
| the climb turned for a plane | 36 rows, many fast |
| for a sphere, a cone, a torus, each | **none** |
| for a cylinder | **none**, and it answers wrongly |
| the advances back for two planes | the wedge's points and block (slow) |
| for a plane against a curved carrier | both of the first line (slow) |
| for two curved carriers | **none**, and it answers wrongly |
| a pair of a torus's crossings dropped | `a_crossing_lies_between_the_turns..` (slow) |
| the bend left out | `the_ray_reach_reads_its_exact_pose`, `a_root_whose_reach_margin_lies_in_band..` (fast) |

- **C11. Falsified** in part. Stale: `solid_contain.rs:4581` "the count orders by advance anyway"; `ray_walk.rs:42` lists the 3-D sweep under "the closest crossing"; `quartic.rs:345` "bounded by the band itself"; `work/inside/no-row-reads-the-reach-margins-tilt.md`, open, asks for a row on the tilt and the rounding terms that this PR deletes; `two-ray-roots-with-no-side-read..` says that `along.rs` "divides by no incidence", and its first means does. Siblings that order two places along a path by quotients: `Crossings::closest`, asked by `region::side_at_closest_as` for the sphere, torus and ruled regions (with a reach allowance; not probed), and `chart_region`'s `CrossOrder` (filed, `the-clip-walk-orders-two-crossings-on-an-edge-by-quotients-by-their-sines`). The first I found no row for.

## Spec deviations

- *"its slack is a length over that incidence"* (the torus and reach row): not built, and the charge is out. **Reported** ("It needs no charge"), on a premise that is false for a thin tube.
- *"a root is placed only at an incidence decided off zero"*: replaced by the side at the turns. **Reported.**
- *"the rise is held"*: held, on poses kept near the carrier's size. The narrowing is in the row's comment, and **SILENT** in the body.
- *"a pair in band sets the ray aside"* (the order row): summed instead. **Reported**, and an improvement.
- *"with nothing divided by the incidence"*: the first means divides by it. **Reported** in the body; the new tracker row still says otherwise.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. Items 1, 2, 3 and 16 matter most.

1. **A proof in a module doc stands where a check should** (Q2, Q5). `crates/topo/src/solid_contain/along.rs:1-58`. The page says "Either means is a proof by itself", and each lemma has a hole (MAJOR 2 and 3). The two lemmas are premises about other modules (what `d·n`, a wall's `d⊥`, `line_torus_roots` and the trig of a cone are good to), and nothing ties the premise to those modules. `quartic.rs:345` carried the wrong bound for its own reasons, and this page took it over. The class: a rounding argument that quotes a neighbour's accuracy in prose. I would look at every "good to" in `solid_contain`. **sure**
2. **The lever's list of lengths is kept by hand** (Q1, Q2). `along.rs:143-168`. It names what a root "is read from", for five kinds, in one formula, far from the five solvers that read it. A solver that comes to read another length changes nothing here. The elliptic cylinder that main has gained is the next one. **sure**
3. **One loop is written three times** (Q1). `solid_contain.rs:4559-4564`, `4603-4608`, `5704-5706`: `charts = [Negative, Positive]`, zipped with the roots and with `halves(ts)`, and pushed with an `Ordered` side. The test's `two` closure in `along.rs` is a fourth. The cone's is the same without the charts. **sure**
4. **The row's reading of the walk is a copy of the walk** (Q1, Q3). `along.rs`, `rows::orders`, matches on kind, calls each solver, zips charts and halves and builds runs, as `carrier_roots` does. A change to the walk's own wiring (a chart exchanged there, a run left off) does not reach the exact row. **likely**
5. **`BySpans` is a test-only twin of the production fallback** (Q1, Q7). `ray_walk.rs:328` against `along.rs`, `OnSurfaces::past`'s `unwrap_or_else` and `past_place`'s. Three spellings of `far − near`, and the walk's own rows test the one that production never uses by that name. `OnRay` has one production implementor. **sure**
6. **`Held` is a tuple struct over two parallel slices with a hand-written `Clone` and `Copy`** (Q7). `ray_walk.rs:688-704`. `spans` and `ahead` were already two vectors indexed together, and this pairs them up at each read. **likely**
7. **`past_all` returns a bare `[most, least]`** (Q7), `along.rs:171`. Its two callers take one end each, and one negates it. Which end is which is told only by the doc. Exchanged, both types still check. **sure**
8. **`(chart, ends)`, `(t, slack)`, `(None, (None, None))`** (Q7). `solid_contain.rs`, `carrier_roots`' `push` and `push_at`: four positional arguments, two of them nested pairs of options. The spline arm and the apex arm each spell the empty case out. **likely**
9. **Two cubic solvers in one file** (Q1). `quartic.rs`, `depressed_quartic_turns` beside `cubic_largest_real_root`. One is on plain `f64` and drops a near-double pair, the other generic. The page does not say why the second could not serve the first. **unsure**
10. **"In order" is held by a sort on middles and a zip** (Q2, Q7). `torus_ray.rs`, `TorusRay::crossings`: roots sorted by `middle`, `NaN` where it has none, then zipped with the changes. That the k-th root lies between the k-th pair of turns is said, and nothing checks it. MAJOR 3's root offset is the case where it could matter. **likely**
11. **`halves` answers `(None, None)` twice where a middle is missing** (Q5), `along.rs:96-107`. Two unbounded stretches on one carrier say the opposite of what the doc promises (a stretch "that holds no other crossing"). Perhaps never reached; the comment does not say. **unsure**
12. **`slack` has outlived its name** (Q4, Q5). `solid_contain.rs`, `RayHit::slack`: it was the rounding charge that ordered crossings. It is now what a pair's gap is read less, for two kinds, and still widens the span at each offer. The two uses share one field and two docs. **likely**
13. **Stale prose** (Q4): `solid_contain.rs:4581`; `ray_walk.rs:42-44`; `quartic.rs:345`; `work/inside/no-row-reads-the-reach-margins-tilt.md`. `work/inside/a-rays-root-rounding-..` got a dated note, and its body still describes the charge that is gone. The class: tracker rows that name a term by its old line. **sure**
14. **The module docs grow by an argument a unit** (Q8). `ray_walk.rs`, `first_count_as`' doc is now about seventy lines, of which "What a sum hides is no side" is a proof by cases, and `first_cluster`'s argues over what happens where `before` is not transitive. Nobody can check the page against the loop in one reading. **likely**
15. **Row names say the hope** (Q3, Q5). `an_order_that_is_shown_is_the_exact_one` holds one steep plane beside one curved carrier. `a_ray_past_a_thin_wedges_edge_does_not_order_its_faces_by_rounding` holds the x axis. **sure**
16. **`shown > 100` and `advances > 0`** (Q3), `along.rs:574-577`: floors that say that something was read, not by which means. With either means deleted they still pass (MINOR 1). **sure**
17. **Measured numbers with no register** (Q6). The body's tables (points, blocks, pairs) and "9,600 crossings lay in their stretch" come from draws that are not in the tree at that depth. **likely**
18. **Seconds in `nextest.toml`'s comment** (Q6), "local, opt 0": as the file does elsewhere, and nothing takes them again. **unsure**
19. **The PR body closes the P0 row** (Q6) while its own limits leave spline pairs to their spans. The follow-up is filed, so this is only a remark that the title of the closed row is wider than the cure. **unsure**

## Rubric

- **Idiom and structure: 3.** One trait, one module and one type carry the order, and the walk stays generic. Three copies of one loop, a hand-kept list of lengths, and bare pairs of options.
- **Test quality: 2.** Exact arithmetic is used, and the wrong orders the author knew of are held. But half of the mechanism can be deleted with every row green, the poses drawn leave out the two that fail, everything is on the slow set, and one slow row is red by seed.
- **Doc and comment honesty: 3.** The docs are frank about what is argued and the limits are listed. "A proof by itself", "It needs no charge" and "a box still answers only what each of its members does" are false.

## What was executed, and what was only read

**Executed**
- Points at `f64`, main and head on the same draw, compared point by point: 28,516 beside blades, 5,506 in and beside thin rings, and 14,142 beside two-faced thin edges (arc and plane, arc and arc, cone and plane, cone and cone, arc and cone, two arcs extruded, arc and chord). 40 comparisons, at the least ε and 1e-9, on the first, fourth and fifth rays. At 1e-6 eight more, on counts alone, all equal.
- The same thin edges on the head alone, 6,000 and 1,500 draws a kind, bodies out to 300 m, both ε: 0 wrong.
- An early draw of mine put some starts outside my own host block and counted 28 to 34 right answers as wrong at 200 m. The numbers here are from the draw put right.
- 64 Booleans at 8 points read wrong at the least ε (8 lost the cut). Those beside thin rings are not counted, their check being too weak.
- `line_torus_roots` at `f64` and `Interval`, five ratios at three ε. At 1e-6, R/r 100 and 300 give no root (a refusal).
- 182 rows of the unit's area at the least ε and 1e-9, green with no plant, and 24 plants at the least ε and 11 at 1e-9. The rows came from a build that drops the `#[test]` mark from other files of `topo`, to fit in memory. Three slow rows were left out of the plants' runs.
- `a_side_read_over_a_box_is_every_members`: 7 seeds at the least ε, 4 each at 1e-9 and 1e-6.

**Only read**: the diff in full; C2b, C3, C4, C5, C7; every item of C11; the reach. **Not run**: sweep's and geom-brep's sets, any gate, clippy, a merge with today's main, the time of a query.

## Rows worth keeping

Run at the frozen head as a program over the release library, and not as tests. The blade is red at the least ε (23 of 298 wrong, the farthest 0.99 m off) and green at 1e-9. The ring is red at both (120 of 480). Neither was run at 1e-6, where the blade's fixture does not build. The first belongs in `topo` and the second in `sweep`. The helpers are at the end.

```rust
use geom_core::{Point2, Tol, UnitVec3};
use topo::{SolidContainment, point_in_solid};

#[test]
fn a_point_far_down_a_thin_blades_edge_is_outside_it() {
    let tol = Tol::witness();
    let (mut read, mut wrong) = (0, vec![]);
    for i in 0..300 {
        // The blade `|y| <= w x`, `x <= 1`, its edge along z; the ray leans off it.
        let turn = std::f64::consts::TAU * f64::from(i) / 300.0;
        let w = 1e-7 * 1.5_f64.powi(i % 7);
        let lean = 2e-4 * 2.0_f64.powi(i % 5);
        let d = unit([turn.cos() * lean, turn.sin() * lean, 1.0]);
        let (h, t) = (800.0, 300.0 + 40.0 * f64::from(i % 11));
        let beside = mul(unit(cross(d, [0.0, 0.0, 1.0])), 1e-9 * f64::from(1 + i % 13));
        let q = sub(add([0.0, 0.0, t], beside), mul(d, t));
        // How far `q` is off the blade, read in the blade's own frame.
        let off = [-q[2], (q[1] - w * q[0]) / w.hypot(1.0), (-q[1] - w * q[0]) / w.hypot(1.0)]
            .into_iter().fold(f64::NEG_INFINITY, f64::max);
        if off < 1e-3 { continue; }
        // `d` is laid along the schedule's fourth ray: an axis ray's `d.n` is exact.
        let pose = Pose::taking(d, unit(SCHEDULE[3]), turn * 7.0, [0.03, -0.05, 0.02]);
        let blade = prism(&[(0.0, 0.0), (1.0, -1.0), (1.0, 1.0)], (0.0, h), (1.0, w), pose, tol);
        let mut cavities = guards(pose.at(q), tol);
        cavities.push(blade);
        let body = host([-9.0; 3], [500.0, 400.0, 900.0], cavities, tol);
        read += 1;
        let side = point_in_solid(&body, p3(pose.at(q)), band(), tol);
        if !matches!(side, Ok(SolidContainment::In) | Err(_)) { wrong.push((off, w, lean, t)); }
    }
    assert!(wrong.is_empty(), "{} of {read}, {wrong:?}", wrong.len());
}

#[test]
fn a_point_beside_a_thin_ring_reads_its_side() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let (mut read, mut wrong) = (0, 0);
    for i in 0..120 {
        let (big, r) = (1.5, 1.5 / 300.0);
        let height = r * (0.3 + 0.05 * f64::from(i % 12));
        // Under the band's zero for the quartic's odd term.
        let lean = eps / 8.0 * 0.9 / height;
        let ring = sweep::test_support::revolved_about_y(
            vec![(Point2::new(big - r, 0.0), 1.0), (Point2::new(big + r, 0.0), 1.0)], sweep::Revolution::Full, tol);
        let (axis, out) = ([lean, 0.0, 1.0], [1.0, 0.0, -lean]);
        let turn = geom_core::RigidMotion::squared_about_stated(p3([0.0; 3]), UnitVec3::along(v3(out)), v3(cross(axis, out)));
        let ring = topo::transform_rigid(&ring, &turn).expect("rigid");
        // The ring's outer side on the x-ray at `height`, by bisection.
        let off = |x: f64| (x - big).hypot(height + lean * x) - r;
        let (mut lo, mut hi) = (big, big + 2.0 * r);
        for _ in 0..200 { let mid = 0.5 * (lo + hi); if off(mid) > 0.0 { hi = mid } else { lo = mid } }
        for bands in [-30.0, -20.0, 20.0, 30.0] {
            let x = lo + bands * eps * r / (lo - big);
            let truth = if bands > 0.0 { SolidContainment::Out } else { SolidContainment::In };
            read += 1;
            let q = p3([height * lean + x, 0.0, height]);
            match point_in_solid(&ring, q, band(), tol) { Ok(side) if side != truth => wrong += 1, _ => {} }
        }
    }
    assert_eq!(wrong, 0, "of {read}");
}
```

The helpers:

```rust
use geom_core::{Band, Point3, Tol, Vec3};
use topo::construction::{Construct, FaceSurface};
use topo::test_support::{FaceGeometry, prism_ops, prism_z};
use topo::Body;
pub type V = [f64; 3];
pub fn dot(a: V, b: V) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn add(a: V, b: V) -> V { [a[0]+b[0],a[1]+b[1],a[2]+b[2]] }
pub fn sub(a: V, b: V) -> V { [a[0]-b[0],a[1]-b[1],a[2]-b[2]] }
pub fn mul(a: V, s: f64) -> V { [a[0]*s,a[1]*s,a[2]*s] }
pub fn cross(a: V, b: V) -> V { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn norm(a: V) -> f64 { dot(a,a).sqrt() }
pub fn unit(a: V) -> V { mul(a, 1.0/norm(a)) }
pub fn basis(d: V) -> (V, V) {
    let h = if d[0].abs() < 0.6 { [1.0,0.0,0.0] } else { [0.0,1.0,0.0] };
    let a = unit(cross(d, h)); (a, cross(d, a))
}
pub fn p3(a: V) -> Point3<f64> { Point3::new(a[0],a[1],a[2]) }
pub fn v3(a: V) -> Vec3<f64> { Vec3::new(a[0],a[1],a[2]) }
pub const SCHEDULE: [V; 16] = [
    [1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0],[0.5,0.25,1.0],[1.0,0.5,0.25],[0.25,1.0,0.5],
    [-0.5,1.0,0.125],[0.125,-0.5,1.0],[1.0,0.125,-0.5],[0.75,-1.0,0.375],[0.375,0.75,-1.0],
    [-1.0,0.375,0.75],[0.625,0.9375,0.3125],[0.3125,-0.625,0.9375],[0.9375,0.3125,-0.625],[-0.75,-0.25,1.0]];
/// Columns: the images of the local axes.
#[derive(Clone, Copy, Debug)]
pub struct Pose { pub c: [V; 3], pub o: V }
impl Pose {
    pub fn vec(&self, p: V) -> V { add(add(mul(self.c[0],p[0]), mul(self.c[1],p[1])), mul(self.c[2],p[2])) }
    pub fn at(&self, p: V) -> V { add(self.vec(p), self.o) }
    /// Turns local unit `d` onto world unit `w`, `roll` about it.
    pub fn taking(d: V, w: V, roll: f64, o: V) -> Pose {
        let (a, b) = basis(d); let (x, y) = basis(w);
        let (s, c) = roll.sin_cos();
        let (x, y) = (add(mul(x,c), mul(y,s)), add(mul(x,-s), mul(y,c)));
        let col = |i: usize| add(add(mul(x, a[i]), mul(y, b[i])), mul(w, d[i]));
        Pose { c: [col(0), col(1), col(2)], o }
    }
}
/// A prism over a CCW profile through `pose`, its planes about chosen corners of theirs.
/// `foot(local face origin candidates)` picks the stored origin.
pub fn prism(profile: &[(f64,f64)], z: (f64,f64), scale: (f64,f64), pose: Pose, tol: Tol) -> Body<f64> {
    let real: Vec<(f64,f64)> = profile.iter().map(|&(x,y)| (x*scale.0, y*scale.1)).collect();
    // unscaled combinatorics, scaled places
    let mut body = Body::<f64>::new();
    let ops = prism_ops(&mut body, profile, z, |x,y,zz| p3(pose.at([x*scale.0, y*scale.1, zz])), FaceGeometry::Declined, tol);
    let n = real.len();
    let mut set = |f, o: V, nrm: V, u: V| {
        let frame = geom::Frame::new(p3(o), v3(nrm), v3(u));
        body.set_face_surface(f, FaceSurface::New { surface: geom::Surface::Plane { frame }, sense: geom_brep::FaceSense::ALONG }).expect("plane");
    };
    for i in 0..n {
        let (a, b) = (real[i], real[(i+1)%n]);
        let e = unit([b.0-a.0, b.1-a.1, 0.0]);
        let nrm = pose.vec([e[1], -e[0], 0.0]);
        // The corner nearest the world's origin stands for the face.
        let cands = [[a.0,a.1,z.0],[b.0,b.1,z.0],[a.0,a.1,z.1],[b.0,b.1,z.1]].map(|c| pose.at(c));
        let o = cands.into_iter().min_by(|a,b| norm(*a).total_cmp(&norm(*b))).unwrap();
        set(ops.sides[i].face, o, unit(nrm), unit(pose.vec([0.0,0.0,1.0])));
    }
    let a = [real[0].0, real[0].1, z.0];
    set(ops.bottom.face, pose.at(a), unit(pose.vec([0.0,0.0,-1.0])), unit(pose.vec([1.0,0.0,0.0])));
    let a = [real[0].0, real[0].1, z.1];
    set(ops.seed.face, pose.at(a), unit(pose.vec([0.0,0.0,1.0])), unit(pose.vec([1.0,0.0,0.0])));
    body
}
pub fn brick(lo: V, hi: V, tol: Tol) -> Body<f64> {
    prism_z::<f64>(&[(lo[0],lo[1]),(hi[0],lo[1]),(hi[0],hi[1]),(lo[0],hi[1])], lo[2], hi[2], tol).body
}
pub fn band() -> Band { Band::linear(Tol::witness()).unwrap() }

/// One solid: a block with each of `tools` a cavity of it.
pub fn host(lo: V, hi: V, tools: Vec<Body<f64>>, tol: Tol) -> Body<f64> {
    let mut body = brick(lo, hi, tol);
    topo::test_support::describe_as_intersections(&mut body, tol);
    let solid = body.solids().next().unwrap().0;
    for mut tool in tools {
        let flat = tool.faces().all(|(_, f)| matches!(tool.get_surface(f.surface), Ok(geom::Surface::Plane { .. })));
        if flat { topo::test_support::describe_as_intersections(&mut tool, tol); }
        let evidence = topo::VoidEvidence { shells: tool.shells().map(|(s, _)| (s, topo::VoidContainment::Probed(topo::SolidContainment::In))).collect() };
        topo::insert_void(&mut body, solid, tool, &evidence).unwrap();
    }
    body
}
/// Three small bricks, each with an edge on one of the axis rays from `q`.
pub fn guards(q: V, tol: Tol) -> Vec<Body<f64>> {
    (0..3).map(|k| { let (mut lo, mut hi) = (sub(q,[0.05;3]), q); lo[k] = q[k] + 0.3; hi[k] = q[k] + 0.35; brick(lo, hi, tol) }).collect()
}
```

