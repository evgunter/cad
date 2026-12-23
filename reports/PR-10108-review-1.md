# Review of PR 10108 (full: claims, then style)

Head `c16b6f3af8` (checkout confirmed), merge base `4a25ea7c71`. Probes pushed as `lever/split-face-review` @ `b7cae7690` (head + one commit, no trailer).

## Verdict: APPROVE-WITH-FIXES

No wrong part, no lost or doubled material and no new refusal in anything I built. The fixes are a body statement that understates what moves, two behaviours that no row pins, and one stale doc line.

**Conditional on a gate that has not run.** The PR is a draft: CI run 51355315119 on the head is `success` with every job but `change filter` and `gate ok` skipped. Undrafting and a real `gate ok` are still owed. Nothing hosted has run 1e-12, `step-import`, `editor-core`, the interval lane, or the slow set after the merge.

## What I ran
- **Probes through `split`**, at ε 1e-9, 1e-6 and 1e-12, on head and on the merge base (own worktree and target). Six asserting rows and two printed differentials (246 outcomes per tree per ε).
- **Differential:** all six rows are red on the base and green on head at each ε.
- **Mutants:** ten of my own, each run against my probes, the unit's new file, `a_plane_along_an_elliptic_cut.rs` and the levered-strip file. The three survivors, combined, were also run against topo's lib `splitting::` and `vertex_section::` (109 tests).
- **Instrumented head** (reverted): logged every override in `insert_crossings`.
- Not rerun: the fast suites the hosted runs cover. I did not run mutants against the full sweep/topo/step-import suites.

## Findings

**MINOR 1. The body's "What it moves: One outcome" is wrong by omission.** DEMONSTRATED by the differential.
- 20 of 246 outcomes move at each of the three ε, all from `SliverSector` on `conic_bend` to landed with the closed-form parts.
- Bodies: a boss on a plate, a cone on a plate, a countersunk plate, a bored plate under a collar, a frustum. Each has a plane face with circles for edges, cut 0.9ε or 0.99ε out of level about a line off the seam vertex.
- This is the PR's largest real effect and a good one, but no row of the PR pins it; the elliptic row already landed at the base.
- Zero outcomes went from landed to refused.

**MINOR 2. `classify::insert_crossings` overrides every `Err` of the edge's own reading, and nothing exercises that.** DEMONSTRATED as unpinned; BY-INSPECTION as to which errors.
- The guard `!matches!(read, Ok(Err(_)))` (classify.rs:479) lets the claim override `MeetFault::Contradiction`, `Desync` and `Unsupported` as well as in-band windows. The first two are documented in that file as kernel faults, never a pose.
- Mutant M8 (override only on `Ok(Ok(_))`, errors heard as before) survives every row I ran.
- Instrumented, my probes hit 144 overrides: every one was `roots 1, at_end false` on a circle with both ends On (the touch at the crest). None was an error.
- So the error arm is speculative and fail-quiet. Either narrow it to what was seen, or add a row where an error is rightly overridden.
- The fn doc and the inline comment ("wherever its own reading meets the plane") do not say errors are swallowed.

**MINOR 3. "A line edge still goes by its far vertex" is pinned by no row.** DEMONSTRATED.
- M4 (drop `!bound.is_chord()` in `neighborhood::classify`) and M5 (drop `!edge.is_chord()` in `vertex_section::entered_faces`) both survive, alone and combined with M8.
- In `entered_faces` the guard is a no-op by construction: `far` reads the offsets record, and every vertex of a claimed face is Zero there.
- In the neighbourhood it differs only when a section reading has taken the far vertex off the plane. I could not build that body.

**NOTE 4. An edge can be marked lying while an end is Above or Below in `sides`.** BY-INSPECTION, not constructed.
- It needs `read_sections` to decide a Zero-offset vertex of the claimed face off the plane (`vertex_section_side`). That takes a vertex with four or more faces and a shallow curved face not adjacent to the claimed one.
- `ends_agree` checks the offset record (`on_plane`), not `sides`, at the base too, so this is not new. `lies` feeds only the row's margin.

**NOTE 5. `insert_crossings` now asks the claim of both faces of every curved edge that does not read `Lies`, anywhere in the body** (classify.rs:481-483). BY-INSPECTION.
- That is one `face_region`, cover and range per curved face per split, however far from the plane.
- The `unreachable!` arms hold for every kind: a plane's `stand_off_range` is total. It is cost only, and I did not time it.

**NOTE 6. `Interval` covers a plane face only.**
- The boss-on-plate row parts identically at `f64` and `Interval` (k = 0, ±0.9).
- The strip cannot be made at `Interval`: its first cut refuses `Join(OrderEscalated)` on `split_join_order_u`.
- So `FaceClaims` on a curved face at `Interval` is untested by anyone.

**NOTE 7. Stale doc:** `rules.rs:515`, `WallReading::InPlane` still says "A plane face lying in the plane". BY-INSPECTION.

**NOTE 8. Two things that are the same on both trees:**
- The bar's flat running into its uncut wide wall, bowing 0.2ε, refuses at `Join` (`Euler/DescriptionUncertified` bulging, `UnpairedLooseEnds` hollow) rather than in band. That is the second PR's ground.
- A cut within the band conserves volume only to about ε times the face's area (the boss on a plate is 0.7ε short), because the in-plane face stays where it is and the section is minted in the plane.

## The claims
1. **Held.**
   - By inspection for plane, cylinder and cone: the cover is the boundary's hull, which holds a ruled face, met with the wall or cone cover. No other kind reaches the claim near the plane, because `carrier_gate` refuses it first.
   - By probes: trimmed strips, cone slivers, and plane faces with circles. A holed plate, rod, D-rod and rounded slab also ran in an earlier sweep with no difference between trees; that sweep is not in the branch.
   - Not tested: a curved face with a hole, and a curved face at `Interval`.
2. **Held, by inspection.** There is one `FaceClaims` per `reduce`. Between first asking and last reading only `split_edge` and `mev_null_run` mutate the body (insert.rs:440); there is no `mef`, so no face key changes region.
3. **Partly held.**
   - No vertex inserted: held (M3 is caught by the unit's vertex count).
   - Crossing and touch overridden: held, 144 seen.
   - Error overridden: never observed and unpinned (MINOR 2). A torn body still panics, because the reading and the links are read before the override.
   - End Above or Below: NOTE 4.
4. **Not broken.**
   - M1, M1b, M2 and M2b (one face instead of either) are caught by 10 of the rows.
   - A strip beside a flat, both claimed at one vertex, stays whole both ways, including turned.
   - I found no body where the other face contradicts the claim. Line far vertex: MINOR 3.
5. **Held for what is reachable.**
   - Solid cone (the unit's), a pit (material outside), a cone standing on its apex; both normals; the plane turned ±0.3ε about a ruling; three ε.
   - M6 (normal along the negated ruling) is caught by both cone rows. M9 (the other bounding ruling) survives, as the claim predicts.
   - Reflex sectors are not tested. A cone flat enough to be `AllZero` round its apex does not build: height 0.5ε is `DegenerateSegment`, 3ε is `VertexSeparation` in band.
6. **Held on what I built.** `split` returns finished bodies, so tier-3 validity is the door's own; I ran no separate validator.
   - Volumes hold for: the strip in a general pose (same parts as the axis pose); the strip under planes turned about two axes within the band, bulging and hollow, with and without a block; the cone slivers; the five turned bodies.
   - By inspection only, not run: a dished or crowned plate, a torus and a spline patch refuse at the gate. A thin slice off a rod has line edges only, which is the old path.
7. **"Nothing newly refuses" held** (246 outcomes × 3 ε). **"No outcome moves but the strip" is broken, benignly** (MINOR 1). The Boolean is by inspection: its only route is `decide_vertex_on_plane`, which passes `|_| false`. I did not rerun it.
8. **Six of ten mutants caught.**
   - Caught: M1, M1b, M2, M2b, M3, M6.
   - Survive: M4, M5, M8 (MINOR 2 and 3); M7 (line guard dropped in the insertion) and M9, both arguably equivalent.
   - M3 is caught only by `split_reduce`'s vertex count. No outcome moves, which matches the body's "the finish later healed".
9. **Held.**
   - Run 51343020785: `probe (topo sweep, eps default)`, success, head sha `c16b6f3af8`, ref `lever/split-face`.
   - Run 51343024580: `probe (topo sweep, eps 1e-6)`, success, same sha, ref `lever/split-face-wip`.
   - The local counts (12550 × 3, 671/17/1, 103) I did not and could not check.

## Deviations from `[topo.split-face]`
- **Reported:** the crossing-insertion reader, beyond the three the unit named. It is an improvement for the touch vertex. Its error arm is not (MINOR 2).
- **Not reported:**
  - The spec's first act is about the face; bounds going On by the claim is a consequence the README does not state.
  - A curved wall's in-band or `All::Nonzero` claim is computed and discarded (`face_alignment` goes to the tilt).
- The gaps the body states (ε to 2.5ε strips; slow tests and demos after the merge) are adjacent to the rows' subjects, not their subject. None has a `work/` item.

## Scope and ergonomics
- The population that actually benefits is ordinary: a plate cut at its top, a hair out of level, under a boss or round a bore. The strips are the exotic case.
- The split is pose-independent on these, and symmetric in the normal.
- The gap for the next act is the flat that runs tangent into a wide wall (NOTE 8).

## Rubric
- **Idiom and structure: 4.** One claim store, private constructors, and the Boolean fenced by a closure. One rule is spelled three times.
- **Test quality: 3.** The rows are sharp where they bite (six of ten mutants; refusals pinned by predicate). But the PR's main real effect, one distinction it documents and one arm are unpinned, and nothing runs in a general pose, turned within the band, or at `Interval`.
- **Doc and comment honesty: 3.** The run section is exact and checks out. "One outcome" is not, and the error swallow is unstated.

## Style
Exercised Q1 to Q8. For Q8 I read `parallel_face.rs` whole (618 lines); the larger `rules.rs` and `classify.rs` I read only at the touched functions.

- **Q1, sure.** "A non-line bound beside a claimed face is On" is written three times: `neighborhood.rs:268-269`, `vertex_section.rs:470-471`, `classify.rs:479-484`. Each restates the between-which-sectors convention in its own comment. Two spell "line" as `is_chord()` and one as `matches!(carrier, Line)`. A fourth reader would copy again.
- **Q1, likely.** One datum has two shapes: `FaceReach.claim: FaceClaim<T>` (`parallel_face.rs:150`) and `SectorReach::Apex.in_plane: Option<AllZero<T>>` (`:171`). The price is `Ok(All::Zero(_)) => unreachable!("answered above")` at `:543`.
- **Q7, sure.** `SectorReach::of` reads `face_region` itself (`:197`) and then asks `claims.of`, which reads it again on first ask (`:100`). The store keeps the claim, not the region, so the region is rebuilt per sector, and the claim (with its cover) is cloned per sector (`:198`). "Asked once a face" is true of the claim only.
- **Q7, likely.** NOTE 5's cost: claims are asked for edges nowhere near the plane (`classify.rs:481`).
- **Q3, likely.** `Strip::volume`'s circular-segment term (unit's file `:114-117`) is about 5e-15 at r = 1 and 2e-13 at r = 1000, under `holds_volume`'s own slack (1.4e-14 and 3.5e-9). Its sign cannot turn a row; `walls(&under) == 1` does the work.
- **Q3, sure.** MINOR 2 and 3 are this question: two documented behaviours that no row can turn red on.
- **Q4, sure.** `rules.rs:515` (NOTE 7) cites the old premise. I think the doc rotted and the code is right.
- **Q4, unsure.** `boolean/vtxfac.rs:1106` still argues "a cone face at its apex is never coplanar with a plane", which this PR makes false for the split. It holds for the Boolean's own walk today, but it is the same sentence the PR rewrote in `rules.rs`.
- **Q5, likely.** `insert_crossings`' doc list still reads "Any window is `CrossingEscalated`"; for a claimed face's curved edge it is not. The `parallel_face` module doc's refusal rows do not say `COPLANAR` is now also decided, and logged, for curved faces whose answer is then dropped.
- **Q6, likely.** The not-run list and the ε to 2.5ε gap are disclosed and unscheduled.
- **Q2, unsure.** `FaceClaims`' doc asserts "the split's own insertions … leave [the points] where they are". Nothing enforces it; it is true today by which operators `insert.rs` calls.
- **Q1, sure, against my own branch.** My probe file restates the unit's `Strip` fixture as `bar`, and says so. If rows are kept the fixture wants one home.
- **Q8, unsure.** The work item being built stays `status: parked` with `blocked_on` set.

## The branch: what I would keep
All six asserting rows. In order of value:
1. `a_cut_within_the_band_of_a_plane_face_with_circles_parts_it_there` (the unpinned population).
2. `a_cones_face_in_the_plane_goes_with_its_material_inside_or_outside_it`.
3. `a_plane_turned_within_the_band_of_a_strip_takes_it_whole`.
4. `a_strip_in_the_plane_goes_with_its_material_in_a_general_pose`.
5. `a_strip_beside_a_flat_both_in_the_plane_stay_with_the_bar`.
6. `a_plate_cut_under_its_boss_parts_the_same_at_interval`.

Each costs 0.6 to 1.6 s locally (debug, in parallel), so each needs a `ci`-filter entry or trimming under the 0.25 s bar. The two `#[ignore]` differentials (`outcomes_of_cuts_*`) have served their comparison and can be dropped. `cargo fmt`, clippy on sweep's tests, `scripts/run-gates.sh` and `work.py lint` pass on the branch.
