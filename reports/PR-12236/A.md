(this reviewer) REPORT — PR 12236 at 7f552ff4ee (base ba2b770b1b). Probes on branch review/12236-x (2 commits, no trailers).

VERDICT: APPROVE-WITH-FIXES. No silent wrong answer found. One red test this PR causes outside its diff (finding 1) has to go green first; the rest are MINOR or notes.

## Findings

1. MAJOR, DEMONSTRATED, sure. `crates/sweep/tests/a_rest_with_an_arc_is_one_record.rs:104` (`a_recorded_pair_that_stays_unread_is_not_called_stale`) is RED at head: it asserts `CensusUnsupported(ChartRegion(NonPlanarTrim))` for a round boss whose lens is 5 eps deep. The door now reads the arc and the pair gets `CensusEscalated` (margin 5.0e-9, `EdgePairPose::Extreme`). What the row guards still holds (the pair is not called stale); its assertion and header ("the region walk reads no arc", lines 1-3) are stale. The file is not in the diff, the PR ran only topo, geom-brep and editor-core, and `closure.yml` would find it after the merge. Ran: `cargo test -p sweep --test all a_rest_with_an_arc_is_one_record` at head: 3 pass, 1 fail. NOT run on main (file unchanged there, and main's door refuses the arc, so I expect green: by reading). Class: tests outside `crates/topo/src` that pin the old refusal; I found only this one.

2. MINOR, by inspection (call chain read), sure. Claim 12 falls as worded. Besides the check at rest, the region door is asked by: the Boolean (`boolean/ops.rs:8262` `joined` -&gt; `census::joined_rest` 10947 -&gt; `opposed_rest` 11174 -&gt; `opposed_area` 11669, which refuses an op as `TouchesItself` / `JoinedRestUnread`); the flush door (`flush_at_rest`, census.rs:19658, from editor-core product and step-import); record carrying in surgery (`RecordConfirm`, census.rs ~18714) and the confirm pass (`pair_region_verified` ~2574). For flat faces with arcs each of these now gets an answer where it got `NonPlanarTrim`. So a Boolean that joined two pieces touching over an arc-bounded face can change from refused-unread to `TouchesItself` or to allowed. No row in the PR exercises any of the three. The PR's list of call sites also names functions that take a closure and omits direct callers (`pair_region_verified`, `opposed_area`, `sweep_conformal_patches` 12281, `flush_pairs` 19746).

3. MINOR, DEMONSTRATED, sure. Claim 10 understates what stays loud. Through the document's door at head, as drawn and turned (my `x_ordinary_scenes_beside_a_plain_plate`):
   - a block with one or both NEAR corners filleted beside a PLAIN rectangular plate: level 4-6 findings, foot on the top's plane 6-8, half-way up 3-4 (far corners filleted: quiet, as the PR says);
   - a half-round with its flat against the plate's side: 4 / 6 / 3 findings;
   - two rounded plates (all corners 0.25) side by side, level: 12 findings;
   - a half-round standing on a plate with its flat flush with the plate's edge: 3 findings; a disc on a plate tangent to its edge: 4.
   All are the filed row's class (the touch ends where an arc starts), but with the arc in the VISITOR's own outline, which is far more ordinary than the filed scene: any part with filleted corners set against anything. The row `a-touch-that-runs-to-where-an-arc-starts-is-undecided` describes only the plate's arc; P1 is right, and it should name these. Not regressions as far as I can tell by reading (main baseline run pending, addendum to follow).

4. MINOR, DEMONSTRATED, sure. Two guards of the new pass-by are held by no row. Planted with a switch (`X_FAULT`, second commit on my branch), run against `parts_beside_a_plate_with_an_arc` (9 tests) and topo's `in_sight_rows`, `holed_corner_rows`, `cleared_rows`, `decided_meeting_rows` (24 tests; F2/F3 also at CAD_FUZZ_EFFORT=30):
   - F2, `in_plane.rs:265`: `ArcsClear` checks the arcs of one face only (the second `clear` dropped). All green.
   - F3, `census.rs:16557`: a flat pair DECIDED TO MEET whose arcs are NOT in sight is cleared anyway. All green. This is claim 3's own guard.
   - F4, `census.rs:10869`: an opposed coplanar pair the door left UNREAD is told as `apart`. All green (the unread finding keeps the body loud, so it is redundancy, but nothing says so).
   Each of F2 and F3 drops a finding in my hand scenes (F2: disc or half-round arc against a side, half-way up, 4 -&gt; 3; F3: block tilted on an edge across a hole, 12 -&gt; 11), with no scene going silent. So the code is live and only finding COUNTS see it; the author's rows assert `!findings.is_empty()`. Caught by the author's rows: F1 (Stands always true), F7 (arcs of the standing face not required off the plane), F10 (edges may straddle the plane): `in_sight_rows` red; F5 (corner wedge swapped): `cleared_rows` and `holed_corner_rows` red. NONE of the seven turns a document row red: the editor rows cannot see `arcs_in_sight` being unsound at all, because another pair is always loud.

5. MINOR, by inspection, likely. `census.rs:12010` `let arcs = !(fa.polygon &amp;&amp; fb.polygon) &amp;&amp; refused(|_| true)` now sends ANY door refusal of an arc pair (an in-band area margin, `RayExhausted`, the caps, a carrier-agreement escalation) to `face_interiors_meet`, whose `false` becomes "apart" and enters `found.apart`. On main only `NonPlanarTrim` went there, which was every arc pair EXCEPT those `carrier_agreement` escalated first; so the new case is a pair whose carriers the door could not agree. The comment at 12016-12020 ("Not asked for what the region door refused on") is now false for arc pairs, and the variable is still `arcs`. This is the first of the three faults the PR says stay green; I agree the branch should not go, but its soundness rests wholly on `face_interiors_meet` and that should be written there.

6. MINOR, by inspection, likely. `decided_meeting_rows` (`census.rs:34664-34696`, `34812`): `on_one_plane` drops EVERY coplanar flat pair from the expected side of two comparisons, where `found.apart` (and rests, as before) would do. A coplanar pair that the face-pair arm left unread and arm 1 then passed in silence would leave both sides. The doc's "no pose leaves one unread" is asserted nowhere: `flat_faces_that_share_no_area_are_told_as_apart` checks `found.apart.len()` at two poses and never that `found.unread` / `unread_rests` are empty. The second test's "copy of arm 1's skips" has no `InSight` skip, so it passes only while no pose is cleared that way.

7. NOTE, by inspection, likely. The closed row `a-planar-face-with-a-conic-trim-has-no-region-door` had a second defect ("no region-confined census rung can back an event on such a face"). The door now answers there, so `pair_region_verified` can back a crossing on an arc-bounded face. `work/honejoin/a-line-edges-span-bounded-by-a-conic-crossing-is-not-recorded.md:24-31` rests its P4 on "the census refuses every such configuration already ... so the missing record changes no verdict today". That premise may no longer hold; I did not build the scene.

8. NOTE, sure. Stale text left on the old premise: `link.rs:75-81` and `:1025` (a face with an arc "held at its corner, refuses"); `in_plane.rs:56` ("That is the verdict, and the only one", with `arcs_in_sight` now a second question in the module); `census.rs:11727`, `11879-11884`, `~19639`; `editor-core/tests/blend_carries_contacts.rs:272-274`; open rows `work/atrest/curved-copies-filling-one-volume-read-as-undecidable.md:23-27`, `work/scalar/a-crescent-seat-a-thousand-bands-deep-is-not-certified.md:21-22`, `work/charttail/program.md:27-28`.

9. NOTE (brief correction). `outline.rs` does not hold "its side at a point" or "what two outlines' interiors do": the point reader is `chart_region.rs:4703` `point_in_outline` and the interiors rule is `outline_apart.rs`. The PR body says the same as the brief.

## Claims
1. `arcs_in_sight` sound: HELD (not falsified). Read the argument and both poses; 137 hand scenes and ~500 random reads found no silence; F1, F7, F10 go red in the author's row. Weak spot: finding 4 (F2).
2. `Stands`: HELD. A foot crossing the other face's arc is a `CutAt::CurvedCrossing` in pass 4, so it is read. Scenes: block over a hole and over a rounded corner (quiet with the rest on record; sunk 30 eps or 1e-3: overlap found; tilted on its edge across the hole or the round corner, tilt 1e-3, 0.3, pi/4: loud).
3. A met flat pair passed by: HELD in every scene, but its guard is untested (finding 4, F3).
4. Coplanar pairs told `apart`: HELD. Discs tangent, a disc or half-round arc tangent to a side, a post tangent inside a hole, a square peg with corners on a hole's wall, a disc plugging an equal hole, each level, above, half-way up and below: all loud. The loudness comes from the curved WALL pairs, which stay arm 1's; an arc edge between two coplanar faces of one solid (an imprint) would have no such wall. Not built.
5. Region door: HELD. My `x_pairs_drawn_by_hand_are_never_read_wrong*` (appended to `chart_region_arc_rows.rs`): 102 pairs (tangent inside and outside at 0, 3, 30, 300 eps, equal discs, seams elsewhere, slices and half discs on one circle, rings in rings, ellipses crossed / tangent / end to end, inscribed blocks, a disc on a block's corner), each order, drawn and turned by 0.83, with and without the point search: 2,448 reads at f64, Interval and Sym at 1e-9, 816 each at f64 at 1e-6 and 1.37e-12. 0 wrong. At f64 as drawn: 47 area, 14 empty, 41 refused.
6. `FaceSector::cleared`: HELD by reading (the halving ray is right for a reflex corner) and by F5 going red in three rows. I built no reflex corner, hole near a corner, or twice-passed vertex of my own.
7. Boxes and three tolerances: door probes HELD at Interval and Sym and at three tolerances. Document scenes ran at 1e-9 ONLY.
8. Polygons as on main: NOT CHECKED (needs main's door side by side).
9. Changed tests: see finding 6. `ray_walk::on_boundary` is now `#[cfg(test)]`, kept alive only by its own rows.
10. What stays loud: FELL as stated (finding 3).
11. Planted faults: finding 4. On the three the PR keeps: the first should stay (finding 5); the second (`ArcUnread`) no geometry reaches, and it has seven wiring sites and hand-built test values: I would take it out until a spline gets there, or file it; the third I did not re-plant.
12. FELL (finding 2).
13. Cost: NOT MEASURED against main. At head my 137 hand scenes x 2 take 146 s in dev, about 0.5 s a scene.
14. Tracker: `work.py lint` clean. Closing `a-part-beside...` is true for its scenes. P1/M for the new row is right; widen its text (finding 3). The hole row at P3 is right: the post in a hole is answered by the faces' own edges, and my post and peg scenes in a hole were quiet when clear and loud when touching. The conic-trim row: finding 7.

## Used as a newcomer
Parts on a plate with fillets and holes are well served: a block, a rounded block, a half-round or a disc standing on it, over a hole or a rounded corner, gives one `SameOpposite` row and no finding; 30 eps above is silent, 30 eps or 1 mm into it says overlap. Side by side is where it lets you down: the moment the touching straight side of EITHER part ends in a fillet, you get 3 to 12 "not decided" findings for what is plainly a flush contact, and the same scene with sharp corners is silent with three rows. The findings do not say that the fillet is the reason. A tangent contact (a round against a flat side) is always loud; that reads as fair. Nothing told me a wrong thing.

## Style (Q1-Q8 exercised; Q6 gave only the disclosed deviations below). Marked * matter most.
* Q1, sure. `outline.rs:381-400` `Outline::measures` re-derives the shoelace plus `a.perp_dot(b) * (turn - sin turn)` that `topo/src/splitting/section.rs:113-117` (`SectionPolygon::area`, `chord_bulge`) already holds, and `chart_region.rs:~3212` `NominalArc {c, a, b, turns}` is a third holder of the same arc shape. topo depends on geom-brep, so `Outline` could serve the section; nothing joins them.
* Q1, likely. `chart_region.rs:4703-4771` `point_in_outline` walks "a loop with conic arcs" (boundary pass, `ray_crossings`, `arc_crossings`, parity) as `topo/src/containment.rs:~2020-2084` does, with different refusal handling (the new `unread` side channel).
* Q1, likely. The arc pair is now mapped twice with different tables: `outline_apart.rs:399-432` (`pair`) and `chart_region.rs:5052-5086` (`arc_pair_crossings`), both over `outline::meet`.
* Q2, sure. `outline.rs:345-354` ("for a chart that holds arcs `map` has to be the identity") and `chart_region.rs:4466`: nothing enforces it, and `FaceUv::mapped` is reached with other maps (2416, 2455, 3623).
* Q3, sure. `chart_region_arc_rows.rs:745-761` asserts only `tally.wrong == 0`, and a refusal is never wrong: a door that refuses every pair at the edge of touching passes. `in_sight_rows.rs:218-305`: "held" is met by any finding that touches the two faces or a neighbour's, runs under 1e-4 are skipped, and the default scale is three random scenes.
- Q1, likely. `OutlineEdge::length_hi` (`outline.rs:217-223`, one piece) and `measures`' length (`carrier_speed::length_hi`, 32 pieces): one name, two numbers for an ellipse arc.
- Q2/Q7, likely. `outline_apart.rs:130-147`: `Edge` carries `arc: Option&lt;..&gt;` beside a `line` that a comment says "is not read" for an arc.
- Q7, sure. `in_plane.rs:297` `feet_on` returns `Option&lt;Option&lt;Vec&lt;Foot&gt;&gt;&gt;` and `arcs_in_sight` uses only `is_some()`.
- Q7, likely. `PartedBy::InSight` (`census.rs:16338`, `16575`) sits in the ladder recorded as `SeparatingRead::Apart` and parts nothing; `arcs_in_sight` is called at two places with two mappings of its answer (16553, 16575).
- Q7, likely. `chart_region.rs:~5688-5744` `mod of_polygons` (a trait with three impls) exists so that old tests keep their names.
- Q5, sure. `chart_region.rs` still says polygon where it holds outlines (`loop_uv_polygon` 3725, `LoopUv` doc 3711, `PolyContainment`, header 144-152).
- Q8. `chart_region.rs` is the right home for what it gained, but it is past 5,900 lines and now holds a point reader, a crossing reader and a piece walker for outlines; those three read as `outline`'s business more than the door's. `outline.rs` beside `outline_apart.rs` is the right split (types and measures against the interiors rule).

## Ratings
Idiom and structure 3: sound and typed throughout, but a third arc-area holder, a second arc point walk and a second arc-pair table arrive with it.
Test quality 3: the door's reference fuzz is strong and my 102 pairs agree with it; the pass-by's guards are thinner (two live branches no row holds, document rows that cannot see `arcs_in_sight` fail).
Honesty of docs and comments 3: the PR body is careful about what was run where, but "who asks the door" and "what stays loud" are both narrower than the tree, and a dozen sentences still describe the old door.

## Deviations
Reported by the PR and fine: its own flat-seat reading dropped for main's; two rows opened. Not reported: the Boolean, flush door and record carrying change behaviour (finding 2); `shared_interior` widened beyond `NonPlanarTrim` (finding 5; the PR mentions it only as a planted fault); a sweep test left red (finding 1).

## Ran
Topo: my door probes (above), the four author row modules under 7 planted faults. Editor-core: sanity, 137 hand scenes, 40-scene fuzz each of seats (285 quiet-or-right reads), sides (182) and tilted poses, the plain-plate scenes; the author's 9 document rows under 7 faults. Sweep: one module. `work.py lint`.
## Did not check
Polygons against main (claim 8); cost against main (13); document scenes at 1e-6 and 1.37e-12; the Python door; the slow sets of other crates; an imprinted arc edge with no curved wall; the Boolean and flush consumers by a built scene. My tilted-pose fuzz judged only 13 scenes (26 reads), so generic poses lean on the author's `in_sight_rows`. A main baseline of my scenes is building; I will send it as an addendum. Available for the re-read.


(this reviewer) ADDENDUM to the PR 12236 report: the main baseline (ba2b770b1b) of my document scenes, same probe file, 1e-9, as drawn and turned.

- 321 scene reads compared (the 137 hand scenes and the plain-plate scenes, each twice). At head 232 read exactly as on main (same rows, same count of findings), 89 have FEWER findings, NONE has more, and none changed its rows at an equal count. No scene is silent on main or at head where it must not be.
- Went fully quiet at head (loud on main): only the block with its FAR corners filleted beside a plain plate, level (main 4 findings) and foot on the top's plane (main 6). That is the PR's own claim, confirmed.
- So finding 3's scenes are NOT regressions, sure now: on main the block with near corners filleted beside a plain plate gives 6-10 findings (head 4-8), the half-round's flat against a side 6 / 8 / 3 (head 4 / 6 / 3), two rounded plates side by side 14 (head 12), a rounded block or half-round on a plate flush with its edge 4 / 3 (head the same). Finding 3 stands as a statement about what the PR body and the new row tell the reader, not as a fault of the code.
- Claim 13, cost: now measured in a rough way. The same two probe tests (274 + 62 scene reads, dev profile, three threads) take 148 s on main; the larger of them alone takes 146 s at head. No slowdown that this can see; it is not the author's 100-post scene.
- Finding 1's test on main: still not run (it needs main's sweep test binary; I stopped at editor-core for disk and memory). By reading it is green there.

The verdict and the findings are otherwise unchanged. The main worktree and its build are kept on this box for the re-read.
