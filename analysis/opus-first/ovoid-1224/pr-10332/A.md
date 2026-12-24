# Review of PR 10332 (a meeting says whether it crosses or touches)

Frozen head `108c4161c`, against `0e1abbc94e`. The probes and `review/mutants.patch` are on this branch only.

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 6 MINOR, 6 NOTE.

The kind itself held against everything I tried. What needs fixing is around it: one residue of the same class that the PR does not name, two production call sites that no row holds, and a side reading that goes wrong on features the size of the band.

## MAJOR

None.

## MINOR

**M1. A fourth residue, unfiled: the witness search reads an edge's midpoint by its tangents, inside a kiss's arc.** DEMONSTRATED. `crates/topo/src/census.rs:15927`, `shared_interior_witness` (the `middles` probes, `curve.mid_point()` with `FaceContainment::OnEdge`) through `meets_at` (`:16259`) to `cones_meet`.
- Input: the PR's own frame. The upper half of the unit circle, and an arc of radius `r` (0.05, 0.4, 2.0) that kisses it from outside, spanning 2.4 rad, so no vertex and no other cut is near the touch. The second arc's middle stands `k·δ` from the touch, `δ` being where the two are `0.9ε` apart.
- Result: `face_interiors_meet` is `Ok(true)` for `k = ±0.5` and `±1`, and `Ok(false)` for `k = 0` and `±3`, at all three radii and in both orders. The faces share nothing.
- Consequence: `aligned` face pairs go to `out.overlap` on this answer (`census.rs`, `FoundPair`), so a valid pair of kissing faces can be read as overlapping.
- Neither filed ATREST row covers it. `a-pieces-midpoint-...` needs another cut close by and names other functions; `an-edge-that-stops-...` needs a vertex in the arc, and its done-when would pass with this still wrong.
- The probe and `meets_at` are not in the diff, so main has it too (BY-INSPECTION; I did not build main). The PR neither makes nor mends it, but its body says that three places stay open and that all are filed. File it, at the priority of its P0 sibling, and correct the count. Probe: `probe_midpoint_in_the_arc`.

**M2. No row holds either production call site.** DEMONSTRATED. I put each reader back to its old reading, handing on the point alone with no meeting:
- pass 5′ (`census.rs:7383`, `pair_curved_edge_edge`, `let spot = Spot::of_edges((a, b), &met)`): mutant 20;
- the witness search (`census.rs:15955`, `shared_interior_witness`, `let spot = Spot::of_edges((ea, eb), &m)`): mutant 21.

Both survive topo's fast lib set (4896 passed) and its integration set (1137 passed). The rows build a `Spot` by hand and call `in_overlap_closure` and `materials_meet`, which sit under the two readers. The spec's done-when asks for a row "for each reader above". So either reader can silently return to the defect that this PR fixes.

**M3. `touch_shares` (`census.rs:2686`) is not held in the other order of the edges, nor on its guards.** DEMONSTRATED, by mutants that survive the `census` and `ring_path` fast rows (mutant 12 the whole fast lib set):
- 12: `first_in_second` ignored. Nothing covers the larger face handed second, where a nested pair would read as a kiss and give a false finding.
- 14: the `at_x`/`at_y` guard removed. 15: a seam edge answers `false`. 16: the witness site hands over the two edges swapped. 17: the two ends' disagreement ignored.

The code is right in each case by my reading, and the swapped order was right in my population. Only the rows are missing.

**M4. An arc past a quarter turn of a small circle reads the wrong side.** DEMONSTRATED. `curve_pair/pose.rs:1928` (`line_conic`) and `:2541` (`coplanar_circles`) (arc ends at `2e`, `e` the escalation), read by `touch_shares`. A circle of radius `r < 2e` has turned past 90° where it stands `2e` off, so its inward side there points at the other edge.
- `r = 1.2e` kissing the unit circle, small face first: `touch_shares` says `Ok(true)` and `in_overlap_closure` `Some(true)`, for faces that share nothing. The old reading refused in that order (and was itself wrong in the other).
- For a line and a circle the wrong side reads past `e` up to about `r = 4e/3` (at `1.2e` it is `1.33e`, on the wrong side).
- From there to `4e` one order or both refuse as in band. That includes nested pairs that answered `Ok(true)` before (`r` from `1.5e` to `3.8e`).
- The features are 12 to 40 µm at `e = 1e-5`, so it is not blocking. But it breaks "on the right sides" of claim 4 without a word. Probes: `probe_small_pieces`, `probe_arc_ends_small_radius`.

**M5. Two texts promise a definite margin that is not there.** `docs/predicate-dimension-audit.md:708`, the `TouchSide` row: "a length of twice the band's escalation by the arc's construction, so its sign is definite". What is decided is `2e·cos φ`, with `φ` the edge's turn. DEMONSTRATED below `e` for circles with `r < 4e`, and for the tip of an ellipse of 1.0 m by 4.9 mm (`0.96e`), by 4.0 mm (`0.82e`) and by 2.4 mm (`0.53e`). An ellipse's sign stays right, so such a kiss refuses. `touch_shares`' "both ends answer alike" rests on the same premise.

**M6. The PR understates the verdict that moves** (its body; `curve_pair/walk.rs:613`, `crosses`). DEMONSTRATED. On the old rows' cubic (`K = 100`, band `(1e-3, 1e-2)`) the slope `6e-3` does read `Ok(None)`, as the PR predicts, for the ruling and the iso piece. So does every slope that I tried up to `2.0`, a crossing at 63°. The criterion is about `g² > 8K(σ + e)` on a curvature *bound*, so what is lost depends on the bound, and is not "a sine between the two readings". The body should say so. At the default band the loss is small (claim 8).

## NOTE

- **N1.** `curve_pair/pose.rs:2551` (`beside`). A touch's arc can be on another turn than the meeting's own parameter. DEMONSTRATED: 148 of 914 touches, for example `on_a.t = 0.540` with ends at `6.821` and `6.826`. Today's readers only evaluate, so nothing breaks. PLANAR's reader may compare an end with a span or with the hit, and `TouchArc`'s doc does not warn it.
- **N2.** `curve_pair/kind.rs`. `MeetingKind::swapped` for a touch has no row (mutant 5 survives). The two callers never read a swapped touch, so it is dead today and will first matter to a new one.
- **N3.** `curve_pair/kind.rs`. `MeetingKind::Crossing` says "all the way out of the band, either side". A span may end inside the band just past the meeting. The kind is still a crossing of the carriers, and the next edge's own meeting balances the parity. BY-INSPECTION.
- **N4.** `curve_pair/pose.rs:2966`. `Range::arc_level` picks its side by the sign of `lo + hi`, and `Range::roots` gives one place twice where the level is not reached. Both ends are then one point, across the circle. The gap still holds. BY-INSPECTION.
- **N5.** `crates/geom-brep/README.md:383`. The clause says the crossing "is decided once, with the meeting". It does not say that the answer may be undecided, which is the one a caller must handle.
- **N6.** A spline and the circle it stands for part here: a chord of a circle whose sagitta is past `e` is a crossing by the pose, while the same chord of a spline needs about `4e`. BY-INSPECTION for the circle, DEMONSTRATED for the spline.

## The claims

| # | Result | What I ran |
|---|---|---|
| 1 | **Held** | 4,000 random cubics (knots of multiplicity 1 to 3, rational, slowed at one end) against lines and circles, ε 1e-9 to 1e-5, read at 31,994 in-band pairs along the stretch: 1,228 said crossing, and none was a touch by sampling. I also checked the bound by hand: with the basin proved over `r`, an in-band path from the pair cannot reach a parallel pair. A sine of 0, NaN or an infinite curvature proves nothing and gives `false` (read). Spirics and true cusps not run |
| 2 | **Held** | 2,500 conic pairs, many osculating or a few bands off: 914 touches, none crossing by sampling. 1,182 crossings, all true. The second curve was always a line or a circle |
| 3 | **Held** | The same run; each site that makes a `Root::Crossing` read. An across-planes tangency fails the basin and refuses, so it is never called a crossing (read) |
| 4 | **Broken only below `r ≈ 2e`** (M4) | The same 914 touches: both ends on one side, `0.99e` to `3e` apart, one in-band run between, touch inside. Two ellipses only through the PR's row |
| 5 | **Held at ordinary sizes, broken at band size** (M4) | 780 curved meetings of random laminas, new reading against the cones: identical (196 kisses, 161 nested, 423 crossings). Seam and wrong-edge guard read only. `axis` at the point is right on a plane. On a curved carrier it tilts by about `√(eκ)`, which does not move a sign (reasoned, not run) |
| 6 | **Held** | Each swap site read, and mutants. The flip in the pose is held by a row; see N2 and M3 for the two that are not |
| 7 | **Held** | No undecided meeting in the 780. Undecided is refused by name in the census and leaves a path unsaid. topo's fast sets are green: 4896 lib and 1137 integration. Bodies with spline edges not run through the census |
| 8 | **Held, understated** (M6) | The example run. 2,400 random lines across six splines, old count against new: 22 lost their parity, none changed it, and the next path is then tried. At the default band a spline of radius 1 mm needs about 20°, 10 mm 6°, 100 mm 2°, 1 m 1° |
| 9 | **Broken** (M1) | Own sweep of the callers. The three filed residues are real: the ATREST one ran, the slit and the other midpoint ones were read. `sheets_part` reads a sign that does not change over the arc (read) |
| 10 | **Held on the head** | The six poses: two `Ok(true)`, four `Ok(false)`, as the row says. Main not built; that code is not in the diff |
| 11 | **Partly** (M2, M3) | 20 mutants, below. The deleted rows held the sine's lever and its escalation. Both readings are gone, so no contract went with them |
| 12 | **Held** | `--remerge-diff`: only `key()` to `erased()`, and the deletion kept. `f64` and `Interval` gave the same kinds on all 1,563 conic pairs that both decided. Splines not compared |

**Mutants.** Killed: 1 (`r` a sixteenth), 2 and 9 (arc level a quarter), 3 (level's sign), 4 (flip keeps the arc), 6 (undecided is a crossing), 7, 8 (roots), 11 (facing ignored), 13, 18, 19. Survived: 5, 12, 14, 15, 16, 17, 20, 21.

## Spec deviations

- Reported by the PR: three residues left open, and `spline_crossings` saying less.
- Not reported: the done-when's "a row for each reader" is met one level below the two census readers (M2), and "no reader outside `meet` decides ... from tangents" has the exception in M1, which sits inside one of the three readers named.

## Rubric

- **Idiom and structure: 4.** One decision, exhaustive matches, and the old second reading deleted with its lever and charge.
- **Test quality: 3.** The kind's rows are strong and assert their own premises. The two call sites and half of `touch_shares` can break unseen.
- **Honesty of docs and comments: 4.** Limits are stated and residues filed. M1's count, M5 and M6 are the exceptions.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part: I did not read `census.rs` whole. **The ones that matter most are S1 and S2.**

- **S1 (Q1, sure).** `geom-brep` now has two public `MeetingKind`s, in `curve_pair/kind.rs` and `curve_face/cross.rs:971`. One says `Crossing`, the other `Cross`. Both have `Touch { arc }`, and the two arcs mean opposite things: `curve_face`'s encloses every in-band parameter, while `curve_pair`'s ends stand clear outside the band. topo reads both. Likely one of a class: `Meeting` is doubled in the same way.
- **S2 (Q7, likely).** `Spot` carries the point and, beside it, the edges and the kind, and `impl Into<Spot>` lets a bare point through at every door. That is why mutants 20 and 21 compile: dropping the meeting is the shorter thing to write. The convention that a meeting of edges goes in whole is held by nobody.
- **S3 (Q1, likely).** Three spellings of "is this sine enough": `walk::window`'s basin, `angle_past_turning`, and `crosses`. The last two answer nearly one question about the same `Root::Unread` pair, one for the tangent and one for the kind, and can disagree on a meeting.
- **S4 (Q1, unsure).** The arc's end is solved three ways (`big_r.roots`, `past(level).roots`, the bisection), and `line_conic` writes out what `contact` does for the others.
- **S5 (Q2, sure).** `crosses` has a 19-line doc over 8 lines of code. The factor 4 is justified there, and only one row would notice it move.
- **S6 (Q3, likely).** In `a_touch_never_flips_the_parity_whichever_point_is_reported`, `crossings_of` never reads the point, so moving `x` cannot change the outcome. The loop looks like the injection that the spec asks for, and is three copies of one case.
- **S7 (Q5, sure).** `ConesUnread::Unbuilt` now also means "the meeting is undecided" and "the two ends disagree". Neither is a reading not built, and an undecided meeting is one that a finer band may settle, which `Unbuilt` tells the ladder it is not.
- **S8 (Q2, likely).** `ring_path/spline_wall.rs:327`. `IsoPiece::ends` was kept under `#[cfg(test)]` once its last caller went.
- **S9 (Q4, unsure).** `materials_meet` answers `AtEnd` by the cones, though `Interior` holds only meetings on both interiors. The arm looks unreachable, and reads as a decision.
- **S10 (Q1, unsure).** `half_of` was lifted out of `face_cone`. `sheets_part` in `reduce.rs` still finds an edge's half on a face by hand.

## What I executed, and what I did not

- topo fast sets on the head's code (lib 4896, integration 1137): all passed. geom-brep `curve_pair` and `half_angle` fast rows: 365 passed. `ring_path` and `census` fast rows: 392 passed.
- The probes named `probe_*`, and the mutants. Mutants 1 to 19 ran on the `curve_pair`, `half_angle`, `ring_path` and `census` fast rows (11 to 19 on the topo ones only); 12, 20 and 21 on the whole fast lib set; 20 and 21 on the integration set too.
- **Not run:** any slow set, the rest of geom-brep's suite (I started all of it, and stopped it after about 1,540 passes and no failure because it was too slow), sweep, step-import, clippy, the gates, and other ε than the default for the suites. Main was not built, so each "before" is either the old reading recomputed on the head or read from the code.
- A first run of the crossing probe, with 60,000 draws, was too slow in a debug build. I stopped it and ran 4,000.
- I saw no other review of this PR, nor any PR comment.
