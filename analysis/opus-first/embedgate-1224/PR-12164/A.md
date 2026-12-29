# Review report, PR 12164

**APPROVE-WITH-FIXES**, subject to the maintainer's answer to the question at the top. The geometry of the check holds: I found no unsound "on" and no valid solid refused. MINOR 1 should be fixed before the merge.

**Method.** One topo test build and one geom-brep test build at f199cf7465, with run-time switches: curved faces skipped (which stands in for the merge base's check 3), no place, miss taken as off, place unclamped. No merge-base build was made. Every red below was compared with the switch.

## Findings

**MINOR 1. A miss at the place stays on the decision record after the walk has answered.** `crates/geom-brep/src/pcurve_cache.rs:14198-14213`, `14350-14363`. Sure; demonstrated.
- `at_its_place` decides through `kept_distance` and drops the error with `.ok()?`, but the funnel has already logged the escalation. The body's "a miss there says nothing" is true of the finding and false of the record.
- *Point read:* a point exactly on a spline wall, its place 1.8 ε along the wall, reads on with `left_open().any() == true`. With no place, nothing is left open.
- *Whole solid:* a `barrel_solid` with its wall turned 0.5 ε one way and its corners 0.9 ε the other passes tier 3 with the check on and off. With the place it leaves at least 7 extra `ChartIncidence::SplinePoint` escalations; with the walk alone, none. Same at 1e-9 and 1.37e-12. (That barrel already carries 2 unrelated ones, `WedgeChartRead::Span`.)
- *Why it matters:* the subdivision driver goes by a node's first escalation (`crates/editor-core/src/drive.rs:2344`, `2619`), so a leaf the walk settled can be bisected or refused as a sliver. I read that step and did not run a drive. It needs an image end over ε from the corner along the face, which is rare: the farthest corner the body reports is 0.5 ε off.
- A place far off logs a definite `SplinePoint/Positive` for a point that is on.
- `distance_from_plane`, in the same file, asks its two attempts as one question through `read_in_turn_with`.

**MINOR 2. A finding is said twice where a face meets a vertex twice.** `crates/topo/src/validate.rs:10323`. Sure; demonstrated.
- `barrel_solid_one_face` (its seam edge used twice) with its corners moved out gives 4 findings for 2 corners, each `(face, vertex)` pair twice, at 1.8 ε and at 40 ε.
- The loop is old and could already do this on a plane. Seams make it ordinary on curved faces, and the reading is paid for twice. The drum row uses a seamless drum, so it cannot show this.

**MINOR 3. An image past a closed wall's seam is clamped, not wrapped.** `pcurve_cache.rs:14205-14209`. Sure of the miss; the cause is likely.
- An untouched `barrel_solid` cut at 0.2 and 0.7 has one place miss of 8 at every ε I ran; the same solid split on the seam has none. The face across the seam has an image running to u = 1.2, clamped to 1.0.
- Sound, but that corner always pays for the walk and logs the false `Positive` of MINOR 1.

**MINOR 4. A sweep test lost its corner half.** `crates/sweep/tests/review_blend1_r1_probes.rs:186`. Sure; by inspection.
- It filters finding names by `contains("Planar")`. The renamed `CornerOffFace` and `CornerOnFaceEscalated` no longer match, so corners drop out of both assertions while the comment above still names them. It passes silently.

**NOTE 5. "Every kind of surface" is four of the analytic kinds.** `crates/topo/src/tier3_tests.rs:5090`. Sure.
- Spheroid, elliptic cylinder and spindle are absent. `chart_distance` states these are not the exact distance: a floor on the elliptic cylinder and the spindle, up to a thirtieth high on the spheroid.
- I ran spheroid and elliptic cylinder: verdicts were right at 1e-9 and 1e-6 for radii from 1e3 ε to 400 m. Spindle not run.

**NOTE 6. "Within ε" is less a rounding allowance.** `crates/topo/README.md:1160`. Sure; demonstrated.
- At 1.37e-12 and radius 400 m, a corner 1.8 ε off a cylinder or sphere reads on, and one 5 ε off an elliptic cylinder does. The allowance is the shared reader's own, not new here, but the new sentence is unqualified.

**NOTE 7. Stale text.** Sure.
- `rest_facts.rs:361` says a spline read holds no residual; it now can.
- `validate.rs:5868` and `pcurve_cache.rs:14168` still speak of a flat face's corners.
- `crates/step-import/src/build.rs:4169` limits check 3 to a corner of a plane face.

**NOTE 8. A cone is read as both halves.** By inspection and run. A corner on the wrong half reads on. The edge check reads the same double cone, so this is not new.

## What held up

- **The place's distance** is a true upper bound: a clamped parameter gives a point of the net, rational or not. A fitted face is read on its fit, which is its geometry.
- **Kept facts, a correction to the brief.** `within_by_facts` cannot accept more. Its one caller, `wall_at_its_ends`, returns unless both faces are planes; `present_plane` and `corner_on_its_anchor` are plane-only too. So the overlap you asked for cannot be planted, and **no production reader uses a curved face's kept distance yet**. Motion and graft carry it by key, as for planes. By inspection.
- **Valid solids.**
  - 720 posed solids (cylinder, cone, two spheres, two tori; four turns and moves each, reach to 500 m; 1e-9, 1e-6, 1.37e-12): none lost. Worst corner about 0.06 ε, at 500 m and 1.37e-12.
  - Over parameter boxes (`Sym<Interval>`, half-widths 1e-12 to 1e-3; size, placement or turn boxed), on and off agree wherever the fixture builds. I expected a loss here, since check 2 decides a polynomial and check 3 a root; there was none.
- **Mutants.** Curved faces skipped: the drum row and the bowed-wall row go red. Miss taken as off, and place unclamped: `a_place_shows_a_point_on_and_never_off` goes red for each.
- **`approx_faced_body`**: a repair. Its vertex stood off the face, and the rows I read ask about the surface.
- **Cost.** With a place, 6 to 9 µs a corner. Without one, 0.14 ms on a 4×4 net, 1.9 ms on 16×16 and 18 ms on 48×48, since the net is cut again for each corner (unoptimised build). The 0.7 % is an average that hides this.

## Ratings

- **Idiom and structure: 4.** One reader for every kind of surface; marked down for the second attempt outside the reader door.
- **Test quality: 4.** The rows go red for what they say; no row covers a seam, the record, or `place_of_corner`.
- **Honesty of docs and comments: 4.** The body is candid about limits and what was not run; NOTE 7 and "says nothing" are the gaps.

## Style

Questions exercised: Q1 to Q8. The first two matter most.

- **Two questions under one name** (`pcurve_cache.rs:14210`, `17279`; sure). `ChartIncidence::SplinePoint` names both the distance at the place and the walk's final floor, so a record cannot tell them apart. The `read_in_turn` docs warn against this.
- **`place_of_corner` has no row** (`validate.rs:9980`; sure). With the place switched off, `tier3_tests`, `cert_m3r1` and `rest_facts` stay green, so swapped ends would only be slower. "All but 5 of about 5,400" and "1,029 ms to 3 ms" have no register that would go red.
- **Tests that match finding names as strings** (likely a class). MINOR 4 is one; look for others that split a `Debug` name.
- **`FindingFamily::OffSurface`** (`finish.rs:2577`; unsure) shares its name with `NormalAtError::OffSurface` in the same crate, which means something else.
- **A fact kept for no reader** (`rest_facts.rs:346`; likely). The body says readers "may use it", with nothing scheduled that I saw.

## Not checked

- Fillets, blends, lofts, sweeps, shells and imports: no sweep, step-import or editor-core build was made. The body's three asks, its slow-test counts and its timings are unverified.
- A drive leaf refused by MINOR 1, end to end.
- The two integration tests that list findings, pncad-py, clippy, and a poisoned net's extra findings.
