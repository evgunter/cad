# Review: PR 11343, frozen head 1ba9d8716bb (base 3bdb6d134bf)

**Verdict: APPROVE-WITH-FIXES.** The torus change is right on everything I ran. The one MAJOR is on the sphere, is on the merge base too, and is not this PR's to fix; it falsifies claim 7 and needs a tracker row.

## Findings

1. **MAJOR, DEMONSTRATED, pre-existing (same on the base): a turned sphere body passes tier 3 with a wrong volume, because the sphere's census is dropped where a loop is not all circles.**
   - Body: unit ball cut into two lunes, less a rod of radius 0.2 whose axis is horizontal, 0.3 above the centre, and crosses both lune boundaries. Sound volume 3.951830.
   - With both sphere faces turned (`revert`, then each sphere bit flipped back), `validate_geometric` is `Ok(())` and the measure is **4.425750**, more than the whole ball (4.188790). The two volumes sum to two balls to the printed digits, so the sphere is claimed twice.
   - Control: the same rod through the centre leaves circles for edges, and is refused `SeamRegionOvercovered`.
   - Run on the base as well as the head: same `Ok(())`, same 4.425750.
   - Cause, by reading: `read_seam_regions` (`crates/topo/src/props.rs`) takes `seam_loops(..).ok()`. A trim that is no circle refuses there, `cover` becomes `None`, and neither check 6 nor `seam_refusals` says anything. Each lune's loop passes both poles, so no face reads its own side.
   - `crates/geom-brep/README.md` ("It counts every region of two faces or more, whatever its own boundary says") promises otherwise, with no *Not yet*. I searched `work/` and found no row for it.
   - The red row is on branch `scalar/review-a-torus-face-of-arcs-is-counted-by-its-closed-form-a`, commit f622a1b752: `seam_region_cover_census::a_ball_drilled_across_its_seams_with_its_sphere_faces_turned_is_refused`. It takes about 69 s in a loaded debug build, so it is slow-set material.

2. **MINOR, DEMONSTRATED (mutant stays green): nothing pins "no bare point reaches the count".** With `torus_claim` taking the walk's own area at `f64` (the `Exact` arm for every scalar), every row of `a_torus_is_claimed_once` and both box rows pass. A unit row that the `f64` claim has width and holds the known area would pin it.

3. **MINOR, DEMONSTRATED (mutant stays green): `EnteredFaces::counted` is unpinned, and it is not what keeps a refused region refused.** With `keep` recording every torus region as counted, the same rows pass (the drilled donut was not run to the end under this one). By reading, a refused census is also held by `unread_census`, which check 7 reports when nothing else is wrong, so the mutant changes which path reports and not the verdict. The PR body presents `counted` as the guard. Either pin it, or say that it only saves a second reading.

4. **MINOR, BY-INSPECTION: "So no region is refused for a face that is measured" is too strong** (`torus_region_cover`'s doc, "Which reader gives the area"). A measured face can still leave the count `Unresolved` (a thin claim or gap, or an area made wide by a box), and that refuses. What holds is that no region is refused because a measured face could not be *entered*.

5. **NOTE: no hosted run covers this head.** The PR is a draft. "gate ok" is green on 1ba9d8716bb, but its lint, test, interval and demo jobs all read *skipped*. The evidence is the body's own runs, and its fast sets ran on 2988e8fdd43, not on this head. An undrafted run is owed before merge.

6. **NOTE: "this bend alone" is a count over the suite, not of the defect.** Every bend that I generated at `Sym<Interval>` and that the door built is refused by main's reading and passes here: `± 1e-6` on the major radius, the tube radius and the end angle, and `± 1e-5` on the major radius, solid and hollow. The fix is broader than the body says.

## Claims

1. **No turned body newly passes: held.** I ran both readings in one build on every census.
   - `f64`, `Interval`, `Sym<f64>`: no census differs.
   - `Sym<Interval>` over a box: they differ only where the lane refuses. The sound body then reads `Once` and the turned one `Over`.
   - Mixed regions (a part ring with a round or square window in one tube face): eight bodies, all sound, and all refused when turned.
   - Stored images planted on the wrong half-edge (part ring and cut donut, all pairs): the two readings give the same findings, each refused by `Pcurve`.
2. **One area: held.**
   - Closed form and lane overlap on every face that both read. Over the rim's length the widest is 4e-14 at `f64` and 3e-9 at `Interval`.
   - 40 random part tubes of 2 to 5 arcs: the closed form holds `r·Δu·(RΔv + r(sin v1 − sin v0))` on every sound face.
   - Faces with a window, which only the lane reads: they match my own integral to its accuracy (7.404299011, and 11.420763763 for a window half cut by the cap).
   - The two symbolic-box areas that I checked by hand hold the exact value.
3. **No bare `f64`: held by reading, unpinned** (finding 2). Edge lengths enter as upper bounds, as the lane's do.
4. **A refused census still refuses: held.** I found no path that sets `counted` without a count: only `Some(Ok(_))` does, and `Over` and `Unresolved` are reported by check 6. See finding 3.
5. **No sound body newly refused: held** over 40 posed `f64` bends (up to about 1000 m off the origin), 40 random part tubes, 16 `Interval` bends, 5 `Sym<f64>` bends, slots of 10.5 to 1000 ε, and the box bends above. All but two of the box bends stood unturned at the origin, since turned frames were too slow there.
6. **The marker: held.** `torus_claim` is private, called only from `torus_cover`, which is reached through `QuadLane::certified`, and `CertifiedBounds` keeps it off a dual. The class is M5 PR 11's, and it already covers the neighbouring `closed_form`. `bounds-allowlist.sh` and `certification-doors.sh` pass on the head.
7. **The sphere: falsified as worded.** It lacks the torus's fault, since it enters no face. It has an opening of its own, and a worse one: finding 1.

## Mutants (rows of `a_torus_is_claimed_once`, and the two box rows)

| Mutant | Result |
|---|---|
| the area taken bare | green |
| `counted` always true | green |
| the lane for every face (main's reading) | red on the two box rows only |
| the closed form for every face | red on six: crumb, cut donut, drilled donut, sawn slot, small window, lone face turned |

The drilled-donut row was stopped for time under the second and third, so those two results leave it out.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The first two matter most.

- **Q4, sure.** `is_rest_of_torus`'s doc (`crates/geom-brep/src/props/curved.rs`) says that no one of three readers "can hand its question to another", and gives as its reason that the census "reads trims that no closed form does". The census now takes the closed form's answer wherever there is one, so the reason no longer separates them.
- **Q4, sure; a class.** More prose still says that the lane reads every member: `RegionRead::Torus::cover` ("no quadrature lane, which is what reads a torus face's area"), the `torus_cover` pointer's doc ("its members as they were entered to read it"), and `torus_region_cover` in `props.rs` ("else their areas through `lane`"). I would sweep for "entered".
- **Q1, likely.** `torus_claim` chooses between the walk's own value and an interval re-run by matching on `T::WITNESS`, which is what `volume_sign` is the stated home of. Its doc cites `volume_sign` and does not call it. Two spellings of one rule.
- **Q2, likely.** `torus_region_cover`'s "What that costs" still says that the remainder is as wide as every member's edges stand off their chart images. That is now true of entered members only. A measured area carries no such width, and the doc does not say why leaving it out is safe (each rim's term is read off its own record, so shared rims cancel).
- **Q7, likely.** `torus_claim` computes a whole flux about a chosen point to use only the area, and `about` is there for nothing else.
- **Q7, unsure.** In `torus_cover`, `claims` is a `Result` whose `Err` is an index into `entered`. It is not an error, and reads as one until the `unwrap_or_else`.
- **Q7, unsure.** `hi(length).max(hi(-length))` stands for an absolute value. It replaced `Real::abs` in the commit that made the source gates pass, and nothing at the line says so.
- **Q3, likely.** `a_refused_census_is_reported_where_nothing_else_is` hands the refusal in by hand. Its new doc says that a refused census implies a refused measure. That is an argument, and no row holds it.
- **Q5, unsure.** `EnteredFaces` now also holds which regions were counted and which refused, and its header still describes entered faces alone.
- **Q8, unsure.** The PR also files GREEN's P2 row, with its causes and merges. It is disclosed, but it is a second subject in a kernel PR.

## Executed

- One instrumented build of the head: both readings per census and per face, and the four mutants by a switch. Default ε only, debug.
- All of `a_torus_is_claimed_once` and the two box rows on the head's reading, all green; generators for poses, arcs, slots, mixed regions and planted images; the ball.
- The base in a target directory of its own: the ball, and `a_bend_decides_at_sym_at_a_micron`, which is red there on the major radius, as the body says.
- On a clean head: `cargo fmt --check`, `work.py lint`, and the two gates above.

**Not run:** planted images on the drilled donut to completion, other ε, `topo`'s, `sweep`'s or `geom-brep`'s wider suites, clippy, `viewer`, and an end-to-end export. An attempt to build `sweep`'s whole test binary ran out of memory.

## Deviations

- The scope is wider than the title (GREEN's row): disclosed, harmless.
- No silent deviation in the code. The body's "this bend alone" understates the defect (finding 6).
- The sphere's opening owes a scheduled row (finding 1). I would rank it above this PR's own.
