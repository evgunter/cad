## Review of PR 11236 at frozen head `1c0b37f1383`

**Verdict: APPROVE-WITH-FIXES**

The rule is built as C3 now states it. Every mutant the PR claims turned red on hosted CI. About 1,300 op outcomes across my pose batteries, at default ε, 1e-6 and `least`, returned no wrong body and no panic. What keeps this from a plain approve: the survey of second readings is incomplete, there are stale texts, and no row pins the hull over face pairs. The PR's own claim 6 (the sweep slow-set compare) was still not run when I finished.

### Findings

1. **MINOR · BY-INSPECTION · likely.** Two more places inside the Boolean read a plane × cone pair again at another reach, and nothing files them: `crates/topo/src/boolean/fan.rs:480-499`: `plane_fan` calls `chord_join::cone_apex_plane_section`; `crates/topo/src/boolean/vtxfac.rs:4487-4505`: `pierce_apex_germ` calls `chord_join::apex_section_ruling` → `wall_section`, `chord_join.rs:3344`. Both read a cross-operand plane face against a cone face at the cone face's reach from the apex vertex, through `section_reach` → `plane_cone_section`. This bypasses the held value. Neither is on the survey or in the C3 *Not yet* note. The sectors item names only `sectors::section_span`, and the chord item names only `section_case` from `bool_planar_chord_spec`. Both readings only run where a face holds the apex, so the virtual-apex mismatch does not occur there. They are still second readings under [one-way.readings]. This breaks claims 3 and 5 as worded.
2. **MINOR · BY-INSPECTION · sure.** `work/sectcone/the-plane-wall-chord-reads-a-held-plane-cone-pair-at-its-own-reach.md:16` says `section_reach` uses `cover::cone_face_reach`. This PR retires that function, and the chord lane uses `cone_region_reach` (`chord_join.rs:1380`). Every line citation in the five new items is also stale on head: chord_join 3191/1907/1279 → 3717/2144/1337; sectors.rs:394 → 446; section_cert.rs:883 → 909; cones.rs 326/823 → 289/757.
3. **MINOR · DEMONSTRATED · sure.** No test pins "the hull over the surface pair's face pairs". Mutant M7 (the region is the first face pair's meet only, `glue.rs:761`, the `and_modify` branch skipped) survived the glue row and a two-lump probe at all three ε (a frustum less a slab: two cone faces sharing one `SurfaceKey`, against a box face near the apex). Every row in the PR has one cone face per carrier. I could not build a pose where the near face changes the answer, because the profile gate refuses rims within about Kε of the apex. Nothing tests this, though I found no wrong answer it causes.
4. **MINOR · BY-INSPECTION · likely.** `crates/topo/src/cover.rs:338` still documents `meet_within` as "The one construction of where two regions meet"; `covers_meet` (`cover.rs:368`) followed by `Cover::within` is now a second construction, repeating the "a refusal is the identity" logic as cover arithmetic. `vtxfac.rs:4528` documents `apex_line_pair` as "the one plane × cone pose whose apex is a node"; `ApexLinePair` is now held with no node when the apex is outside the region. Both callers guard with `apex_node(...)` → `None`, so the code is fine and only the text went stale.
5. **NOTE · BY-INSPECTION · unsure.** `plane_cone.rs:210-223` (`span_in`) can give one generator a span that runs across the apex with no node, when the cover's window along the axis straddles the apex while `holds` (`:187`) excludes the apex point: faces on both nappes of one carrier, apex cut out. The generators would cross at a point that is not a node. Untested (`revolve` refuses two outer loops). Also `hi.max(lo)` (`:223`) can return a zero-length span when the narrowed span is in band.
6. **NOTE · BY-INSPECTION · sure.** The PR's open question 2 ("the other rows are not held to their bracket") is not on the tracker. Open question 1 is scheduled, as the other-arms item's "Done when".

### Claim by claim
- 1.1 held (glue row red under `holds-ignores-cover` and `span-not-narrowed`, demonstrated). 1.2 held by inspection; `every-pair-own-region` reds the cylinder row. 1.3 held: `no-band-pad` reds the glue row, `operands-only` the countersink row. 1.4/6 not tested: runs 52128548980 and 52128551604 still pending.
- Open question 1: mechanism confirmed (M6 reds the cylinder resting on a cone's apex). View: arms should read a band-sized region as a touch and refuse by name rather than widen the pad. Design call for the other-arms item. Open question 2: 16 countersink configurations × 6 ops built correctly at each ε; the pinned check at `band + pinned_pad` (6.7e-6) is near empty for volume; `volume_at` pins it.
- Claim 3 mostly held; broken in part by finding 1. Claim 4 held, no wrong answer (item poses moved: 120 ops correct at 3 ε; near rim below ~10ε refused by profile gate, at 30ε typed refusals; two faces on one carrier correct to 1e-6, typed refusal at 1e-8 least; shallow w at 1e-6 refuses `ApexStandOff`; countersink variants clean). Claim 5 partly broken (findings 1, 2). Claim 6 mutants held, as listed.

### Spec deviations the body does not report
Findings 1 and 3.

### Rubric
Idiom/structure 4 (`PlaneConePose` keeps `reach` and `region`; `Held` keeps `region` and `domain`, by convention). Test quality 3 (mechanism pinned by one unit row; nothing pins the hull). Doc honesty 3 (stale premises and cites; survey missed two readers).

### Style (Q1–Q7)
Q4 likely: stale premises (finding 4). Q1 likely: `glue.rs:739` rebuilds each operand's hull with `hull_of_covers`, a third spelling of the operand region beside `BodyBoxes`. Q1 likely: `covers_meet` vs `meet_within`/`extents_meet_within` near-parallel. Q7 likely: two-fields-with-a-convention. Q3 likely: `cover/tests.rs:3062` codomain assertion; `meridian_range` and `feet` branches of `Node::Within` untested. Q3 unsure: no mutant drops the operands-meet step. Q2 unsure: three long `cover-reader:` annotations. Q6 sure: finding 6.

### Executed
Probe runs 52133349236 (topo+sweep default), 52135626700 (sweep 1e-6), 52137854809 (sweep least). About 2 h 20 m.
