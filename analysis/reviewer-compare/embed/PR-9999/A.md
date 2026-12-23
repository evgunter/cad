HEAD ON ANY CARRIER REVIEW: PR 9999 at 97333fa729, full review (claims and style lane)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No head I could build runs past the face as trimmed, no head is shorter than on the base unit, and 12 of 14 mutants go red. The fixes are two test gaps, one cost that the PR body's figure does not describe, and four claims in the body, docs or tracker.

**The gate.** No hosted test run exists on 97333fa729: its one check run is `merge ref: success`. The body's "all local" is what the verdict rests on, and I did not re-run the suites. The unit's own 46 rows passed here on the head with my probe code compiled in and switched off.

## MAJOR
None.

## MINOR

**m1. The bounds row cannot see a path's rate read at too few places** (test gap; sure). Mutant: `FacePath::between` encloses the chart's partials at the path's two ends only, in place of the rectangle between them. All 46 rows pass. `a_paths_bounds_hold_its_every_point` subtracts the rate at the middle, so ends plus middle is exact for every chart it draws (arcs that turn one way, one crease, a bilinear wall). My row `review_a_staircase_paths_bow_holds_its_risers` (a degree-1 net of five rows, the ends and the middle each on a tread) reads a bow of 2.0 on the head for a true 0.25, and 1.5e-14 under the mutant. It also holds along one place of `u` and at both ends of the domain (claim 1's rectangle one place wide). A candidate for the suite.

**m2. Two of a face's four stops can be left out with every row green** (test gap; sure). Mutant: `path_on_face` drops the k-th arc of the walk. k = 1 and k = 3 go red (three rows and one row); k = 0 and k = 2 pass all 24 rows I ran it on. No row has a path that only those sides stop.

**m3. A head is dear on a dense net and on an analytic face beside a corner, and the body's cost line covers neither** (code and claim; sure of the numbers, cause not measured). Debug build, one head each:

| Head | Time | Cuts |
|---|---|---|
| twisted wall (4 control points), from its corner, sines 0 to 0.5 | 0.10 to 0.23 s | 77 or 78 |
| the same wall trimmed by a comb of 163 sides | 0.47 to 0.67 s | 78 |
| a flat degree-1 net of 200 rows, 4 sides | 4.1 to 5.1 s | 79 |
| sphere patch, a 1.2 µm line beside its corner, sine 5e-10, lifted 0.2 of the level | 4.7 s | not counted |
| cone with its apex, turned: a 0.5 mm arc of radius 1 from just past the patch's far corner, sine 3e-7 | 15.9 s | not counted |

On the spline rows the cuts are the same, so the cost is per cut. Over my 384 random analytic heads the mean was 0.4 to 3.1 s a head by patch (2.4 s on the sphere patch), about ten times the spline wall's. `spline_chart_placement` builds the chart's cells and the trim afresh for each station (`spline_region.rs:156-159`); I did not profile whether that is where the dense net's time goes. The body's 15 ms and 40 ms are at opt level 1 on three bodies, so my figures compare only among themselves. Not filed in the tracker.

**m4. The spline station does not ship, though the body says it does** (claim only; likely, by inspection). "What ships now is the station of a spline face placed by its chart point": no shipped ask reaches `side_of_station`'s spline arm. `by_feet` asks a side only after `cuts_in_one_piece`, which is false on a spline (`carrier_distance::reach` is `None` there, `carrier_distance.rs:47-49`), and `feet_of` needs `signed_forms`, which a spline has not. `near_region_lifted` is test-only and `path_on_face` is called only from the head, which is dead code off tests. So the change moves no shipped answer (claim 5), and the sentence should say so.

**m5. `path_on_face`'s argument rests on a premise it does not state** (doc; likely). `cell_region.rs:1191-1204` says every frontier point of the face's region of the chart maps to the trim. A cone face that holds its apex has the chart line `v = 0` as a frontier, and a sphere face its pole's line; they map to a stop only because tier 3 makes a pole or an apex in a face a vertex of it (`crates/topo/README.md:540`). The cell reading clears singular points itself (`clear_of_singular`, `cell_region.rs:431`); the path does not, and nothing at the path says why it need not. Holds today on every body past tier 3.

**m6. The seam row was moved off the case that stops short, and no row holds that case** (test gap and tracker; sure). Commit `4f59b7284b` changed the row's lift off the seam from 0.5 to 0.3 of the level, with the reason in a comment (`path_rows.rs`, the seam loop). An edge that runs 0.42 to 1.0 of the level off a spline face and crosses any trim ends its head about a band before the trim, inside the band: 7 of my 240 spline heads did (lifts 0.42 to 0.83 of the level, at sines under 5e-3, none steep, six of them thousands of levels from any corner). The tracker row names the cause rightly (stops with no error are cleared at the band) but its one witness is the steep edge at a corner, which understates how often it happens.

## NOTE

- **n1. A debug assertion panics on the base unit for one head and not on this one** (pre-existing; sure): `geom-brep/src/curve_pair/on_surface.rs:968`, "a curve's seam or direction lies in its own plane", from a circle of radius 0.05 leaving the turned cone's apex at (0.25, 0), φ = π/2, on the concave side at sine 0.5. The head tree reads the same case without it. My first fuzz run met the same assertion once on the head tree before I caught panics, and the case was lost; the rerun of 384 heads met none.
- **n2. A window read through a motion** still gets no surface reading: `RegionMemo::path` answers no for a placed window, as the old reading did. The feet are searched all the same before that answer. I found no tracker row for it.
- **n3. `Region::Whole` answers yes with no stop cleared** (`clearance.rs`, `RegionMemo::path`). That is sound because a spline's places are held to its knot domain, which is the face there. By inspection only.

## The claims

1. **Held.** Derived: with `D = c − p` and `E` its difference from the segment between its ends, `E = (1 − λ)∫G − λ∫G` for `G = D′ − k`, so `|E| ≤ 2λ(1 − λ)·L·sup|G| ≤ ½L·sup|G|`. The code is that, with `L` folded into `turns`. It asks only absolute continuity, so a crease and a jump at a knot are covered where the enclosure is a hull over the cells, which `rect_jet` is. Pressed by the staircase row (m1), by the author's bounds row, and by the fuzzes below. A fitted surface goes through `Surface::jet` at intervals, which hulls across cells; read, not run.
2. **Held.** Every `Foot::off` is computed at the place it is stored with, for the same `t` (`foot_at`), the seam's twin included. Mutant "twin taken with no distance" goes red.
3. **Held, with m5's premise.** A seam, a slit and a strut are no stops and the face lies on both sides of each. A spline's trim in the chart is the derived pcurves and its stops are the edges in space, cleared at the band; I did not bound how far the two may differ, so **could not tell** for a spline face whose pcurve lies more than the band from its edge. A closed surface with no trim and a face with a hole: by inspection only (every loop's edges are stops).
4. **Held.** The bow is the same bound with `c` a point. The chord of two near ends is the hull of both, which holds the segment. Mutants "bow dropped" and "bow halved" go red.
5. **Held; the body's sentence is not (m4).** A spline station is decided at the band it is given, in the chart, so on its own sheet; the author's second-sheet row goes red when it is read in space.
6. **Held.** Each lead is cleared by its own bow and shares an end with the path. Mutants "no lead" and "lead not cleared" go red.
7. **Held.** A twin is kept only with its own distance within the level, so two places that are not one point cost length alone. A piece across a seam is cut until the middle reading takes it.
8. **Held.** The middle's foot is the same point as `s.mid`, and the reach is from the piece's enclosure.
9. **Held on my grid.** 2,100 heads on both trees (sphere, torus and cone patches, the pole and the apex, patches across the chart's seam, starts 3e-8 beside a trim, the concave side, lines as built and circles turned): none shorter, 71 longer, 2,028 the same. The base ends 14 of them inside the band over the face, the head none.
10. **Partly.** The steep edge at a spline's corner is filed with the right cause, but see m6. The spindle sheet and the collapsed side are disclosed as having no face row. The motion case is not filed (n2).
11. **Held.** `within_by_surface`, `station_near`, `RegionAsk::Near` and `head_of` have no reader left; only closed tracker rows name them.
12. **12 of 14 red.** The author's six all go red. Mine: bow halved, lesser end, lead not cleared, station `Inside` when undecided, level at 12ε (16 rows) and twin with no distance go red; the rate at the ends alone (m1) and one stop left out (m2) survive.
13. **A dear head found** (m3).
14. **Not all true**: m4 (body), m5 (doc), m6 (tracker). The body's counts of rows (10 corners, 7 sines, 2 poses) are right.

## Style
Questions exercised: Q1 (prose and data greps over the three touched files), Q2, Q3 (by mutants), Q4, Q5, Q6, Q7. Q8 only for `part_distance.rs` and `cell_region.rs`.

- **★ One bound, three spellings** (`part_distance.rs:1836-1840`, `:1910-1911`, `cell_region.rs:1127-1129`): "the ends plus half the turn" is written out in `farthest_from_edge`, `path_beside` and `FacePath::between`, each with its own "rate less the rate at the middle", and two comments say "the argument is `farthest_from_edge`'s". The comment is the only thing joining them. Sure.
- The whole head is dead code off tests: twelve `expect(dead_code, "read by the rest ask, wired … in a follow-up")` in `part_distance.rs`. The follow-up is scheduled (`work/embed/the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band.md`, dispatched), so this is worth mentioning only: every cost and soundness figure here is of code no ask runs. Sure.
- **★ The cell reading and the path reading differ on singular points** (`cell_region.rs:185` against `:1207`), with no sentence at either saying why (m5). Likely one of several: I would look at `near_is_free` too.
- `FOOT_STEPS` (`part_distance.rs:1661`) is documented for a search along an edge and is now also the chart search's count (`:1465`). Sure.
- `LEADS = 8` (`cell_region.rs:1175`): a constant no row varies, with a seven-line reason. Mutant "no lead" goes red, but nothing tells 8 from 3. Likely.
- `chart_place` knows that only a torus wraps in `v` (`part_distance.rs:1471-1473`); that reads as a fact about `angle_periods` kept at its caller. Likely.
- `near_region_lifted` (`cell_region.rs:967`) is now test-only: the rows place a set through a composition no production reader makes. Likely.
- `Feet::across` tries one axis at a time (`part_distance.rs:1395`); a chart closed both ways has a corner twin it never tries. Costs length only. Unsure.
- `piece_within` searches the feet before it knows the window is read through a motion (n2). Sure.
- The doc of `path_on_face` is longer than its body, and its last sentence ("an analytic chart is one-to-one off its singular points") is repeated at `side_of_station` (`:1201`, `:1250`). Likely.

## Spec deviations
Reported by the author: no face row for a spindle sheet or a collapsed side; the steep edge at a spline corner. Not reported: m3's cost, m6's wider shape, n2.

## Rubric
- Idiom and structure: 4. The feet, the path and the placement are cleanly apart and nothing rests on a guess; the bound is spelled three times.
- Test quality: 4. Every author mutant reds and the rows check against closed forms; two of my mutants survive.
- Doc and comment honesty: 3. The derivations are right, but the body claims a shipped change that nothing reaches, and the central argument leans on an unstated tier-3 rule.

## What I executed
- A before and after grid of 2,100 heads on the base unit (9f57c4e773) and the head, diffed.
- A fuzz of 240 heads on four trims of the twisted wall, 55 crossing the trim, each checked along its length against the closed form of the face as trimmed: none of positive length past the level. My oracle first flagged 88; all were heads of length zero, which claim nothing.
- A fuzz of 384 heads on eight analytic patches (a sphere's, one to its pole, a torus's, two on a fat torus, a cone's, two with its apex), as built and turned, a third of them against the rest of the carrier, 47 crossing the trim: none past the level, and none ending inside the band. My oracle flagged 14, all beside a corner: its search lost a minimum next to a side's end. Replayed with that fixed, all 14 end at 1.0000 of the level.
- The author's six mutants and eight of mine, each over the unit's 46 rows; the stop mutant for each of four arcs; the staircase row with and without its mutant; a cost probe.
- Read only: claims 3 (trim stored twice), 8 and 11, `Region::Whole`, the fitted-surface arm.
- Probes are on `(probe branch)`. Wall clock: about 2 h 05 min by the container's clock.
