# Review report, PR 12164

**Verdict: APPROVE-WITH-FIXES.** I found no wrong solid accepted and no valid solid lost. The four MINORs are a finding said twice, a try off the reader door, one wrong claim in the body, and an unheld selector. The maintainer's question at the top of the body is not judged here.

## Findings

**MINOR 1. A seamed curved face reports the same corner twice.** `crates/topo/src/validate.rs:10313-10333`. Sure, demonstrated.
- The loop pushes one finding per boundary member. A face whose boundary passes a vertex twice (any wall with a seam) repeats the identical `{face, vertex}`.
- On `seamed_drum`, wall 0.9 ε in and corners 0.9 ε out, four `CornerOnFaceEscalated` come back for two corners, beside two `PinchCornerEscalated`. With the wall 40 ε in, four `CornerOffFace` come back for two corners.
- The repeat was possible on a flat face; seams make it ordinary. The facts are deduplicated (`keep_first`) and the findings are not.
- The new drum row uses the seamless drum, so it can't see this. The body's "once for each of its two corners" holds only there.

**MINOR 2. The place is a try in turn outside the reader door, and its miss stays on the record.** `crates/geom-brep/src/pcurve_cache.rs:14196-14213` and `:14356-14360`. Sure, demonstrated at the function; not met on a body I built.
- `at_its_place` decides through the logged `kept_distance`, drops the outcome with `.ok()?.ok()`, and the walk then answers.
- A point exactly on a bowed wall, with its place 2 ε along, reads on but leaves an escalation, `ChartIncidence::SplinePoint`. With its place 40 ε along, it leaves `SplinePoint Positive`: the record says "off" of a point answered on. With no place there is one clean `Foot Zero`.
- `read_in_turn`'s contract (`crates/geom-core/src/k_stats.rs`) and ERROR-DESIGN E6 name this shape. The cost is a drive's leaf that bisects where it could certify, never a false certificate.
- `reader-door-catches.sh`, run against the merge base, passes, because its door list holds neither `kept_distance` nor `decide_keeping_proof`. The debt row is `work/attempts/a-caught-logged-undecided-reading-stays-on-the-node-where-its-question-was-answered.md`. The walk itself has older catches of this kind.
- The body says about 5 of 5,400 readings are not settled at the place. Those are where to look.

**MINOR 3. The body's "one place where more can be accepted than before" is not so.** Sure, by inspection.
- `within_by_facts` (`crates/topo/src/injective.rs:30802`) has one caller, `wall_at_its_ends`. It returns `None` unless both faces are `Surface::Plane`, and a plane's facts were already held.
- The other readers are flat-only too: `present_plane` reads a plane's chart, and `corner_on_its_anchor` matches `Surface::Plane`.
- So nothing more is accepted, and the wall and edge the brief asked me to plant can't be built. No production reader uses a curved face's kept distance.
- The re-worded doc of `within_by_facts`, "the two faces' surfaces", is less true than "planes" was.
- Correct the body, and either name the reader the new facts are for or say there is none yet.

**MINOR 4. `place_of_corner` is held by no row I ran.** `crates/topo/src/validate.rs:9976-9999`. Demonstrated on a selection.
- With its two ends swapped, and again with no place at all, my 125 selected topo rows stay green. They include `tier3_tests`, `corner_on_its_edge_rows` and the `Approx` rows.
- Verdicts don't depend on it, by design. A slip there silently restores the walk that the body measures at 1,029 ms against 3 ms.

**NOTE 5. Stale prose the rename missed.** Sure.
- `pcurve_cache.rs:14168`: "`topo`'s planar tier reads a flat face's corners here".
- `validate.rs`, doc of `ValidationError::incidence_read`: "the planar tier's corner and boundary readings of a flat face".
- `crates/step-import/src/build.rs:4167-4171`: a free vertex is read by check 3 "where [it] is a corner of a plane face". It is now read on every face.
- Open rows in `work/embed`, `work/boxfinish`, `work/encl`, `work/tally`, `work/topo` and `work/chrome` keep the old names, while four others were renamed.

**NOTE 6. Two import tests now allow more.** `crates/step-import/tests/freecad.rs:303` and `wild.rs:363` accept `CornerOnFaceEscalated` as "declining", which now covers curved faces. A curved corner lost to the new check there would pass as an escalation. Likely, by inspection.

## What I tried and could not break

- **The place.** It is clamped into the domain before evaluation, so its distance is a true upper bound; a fitted face is read on its stored fit. Over the boxed lofts I built (`Sym<Interval>`, widths to 1e-3), every place read settled. In 48 loft cases compared with the check on and off, results agree. The rows compared stop there, because the run hit my time limit.
- **Analytic distances**, at the origin and about 540 m out. I read points at 0, 0.9, 1.8, 5 and 40 ε on: cylinders and spheres of radius 20 ε to 400 m; cones at three slopes, on both halves, near the apex and at it; and four tori, one with its tube within 1e-5 of the axis. All read on, on, undecided, undecided, off. A torus's centre line and its axis read off.
- **Valid solids.** No corner was refused in any of these, at 1e-9, 1e-6 and 1.37e-12:
  - 55 sweep tests of fillets, shells, lofts, near-circular sections and small turned parts all pass. The worst analytic corner is 0.27 ε.
  - 17 bodies, turned and moved up to 12 times and up to about 335 m off, then finished afresh, all pass. The worst analytic corner there is 0.055 ε.
- **Carried facts.** A move and a graft carry the distance as they carry a plane's.
- **`approx_faced_body`** is a repair. Its lone vertex stood 0.05 m off its face, and its rows ask about the fit door, not the corner.

## Rows and mutants

| mutant | red |
|---|---|
| curved faces skipped | the drum row and `m3_the_plain_names_…`, 2 of 125 selected |
| a miss at the place taken as off | `a_place_shows_a_point_on_and_never_off` |
| the place read unclamped | the same row, at "past the end" |
| place ends swapped | none of the 125 |

A distance kept for a refused corner is asserted against directly in `a_corner_is_read_by_its_distance_…`; I did not run that mutant.

## The body's claims

- **"None is a solid", three asks:** consistent with what I saw. I did not recount it.
- **Cost:** with the check on and off at `f64`, unoptimised, 17 bodies differ by about the noise of a shared machine, a few per cent at most. I neither confirm nor refute 0.7 %. One boxed spline corner at `Sym<Interval>` took up to 48 ms, but total time over the lofts was unchanged.
- **"Settles all but 5":** all 999 spline reads per tolerance in the borrowed suites settled at the place.

## Ratings

- **Idiom and structure: 4.** One reader for every surface kind replaces a flat-only arm; the hand-rolled try beside the reader door is the blemish.
- **Test quality: 4.** The drum row reds for exactly what it says. The seamed case and the place's selector are unheld.
- **Honesty of docs and comments: 4.** Limits and unrun work are stated plainly. The "more can be accepted" claim is wrong, on the cautious side.

## Style

- **Q1, sure.** `at_its_place` repeats the spline walk's own first step, a foot tried before the hulls (`spline_incidence.rs`, `read_from`), which already takes a `hint`. Two "try a point first" stages now sit in a row, under two predicate names.
- **Q2 and Q4, sure.** The stale sentences are NOTE 5. `one_region.rs` and `contain.rs` already said check 3 holds a vertex to its face's carrier. That was false for curved faces and is now true, which is a point in the PR's favour.
- **Q5, likely.** `FindingFamily::OffSurface` says "a face's corner or edge leaves its surface", but a curved face's edge off its surface is still filed under `Certificate`.
- **Q6, sure.** Curved residuals are kept with no reader and no row naming one.
- **Q7, unsure.** `vertex_on_surface` takes a `(surface, place)` tuple whose `place` matters only for splines. That is easy to pass as `None` and never notice, as MINOR 4 shows.
- **Q3 and Q8** exercised; nothing beyond the above.

## Not checked

- Imports and loose vertices on my own files.
- Sweep's slow tests, and any whole suite.
- Dual scalars.
- `pncad-py`'s Python tests.
- Collapsed-side and rational nets, beyond the arc-sided and circular lofts above.
- The merge base was not built. "Off" runs are this head with curved faces skipped in check 3.
