# Review of PR 11757 at 05a0202232bea90769b8f79a0a12ecc13dc8ec97

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The central claim held in everything I ran: one choice per wall, over the hull, and no draw where the wall and the vertex choice gave two different definite answers. The fixes are text, citations and two missing rows.

The PR head was unchanged when I last read it. The probes are on `review/a-walls-one-section` (one commit, 05eda9f6ed1). It carries env-gated mutants (`RV_MUT`) in topo's source and must never be merged.

## Findings

**MINOR 1. C12's and `CutWall`'s *Not yet* gives a range that is right at one tolerance only.** DEMONSTRATED, sure. (`crates/geom-brep/README.md` C12; `crates/topo/src/chord_join.rs`, about line 3589)
- Both say the refused leans are "less than a few hundred times the band". I split a grooved rod in 8 poses per lean, with leans from 1e-13 to 1e-1.
- The lower end is right. It scales as ε over the length: 2.5e-10, 2.5e-11 and 2.5e-12 at lengths 4, 40 and 400.
- The upper end is rounding. It goes as about 6e-16/ε and hardly depends on length:

| ε | leans refused up to about | in bands |
| --- | --- | --- |
| 1e-10 | 4e-6 to 6e-6 | 40,000 to 60,000 |
| 1e-9 | 4e-7 to 6e-7 | 400 to 600 |
| 1e-7 | 6e-9, and only at length 400 | under 1 |
| 1e-6 | none past the undecided strip | – |

- The quoted 2.5e-11 to 5e-7 at ε = 1e-9 and length 40 is correct. The general sentence is not.
- "A long wall" is also too narrow. A rod 4 long refuses from 2.5e-10, where the merge base still split it at 1e-9.

**MINOR 2. The PR body's table misses a family that changes: planes nearly parallel to a cone's ruling.** DEMONSTRATED, sure.
- Its cone poses are "near square to the axis, near the apex, steep: 0 lost, 0 gained".
- For leans off a ruling, on grooved cones at ε = 1e-9:
  - cones with a flat top, 636 poses compared: 8 lost, 15 gained;
  - cones with a tip, 480 poses: 9 lost, 23 gained.
- Every one of these is `Escalated` on `SectionPoseRead::PlaneConeType` on one side, so they are in the band and refused typed. I saw no wrong body.
- The *Not yet* and the row it cites describe the cylinder only.

**MINOR 3. Two behaviours the PR states have no row that fails without them.** DEMONSTRATED for the rows I ran, which exclude sweep's other tests; sure.
- Taking the first-listed vertex instead of the least key passes 379 of 379 topo rows and 8 of 8 sweep rows. "No walk of the faces picks that vertex" is untested. The mutant did change the census: 2 lost, 3 gained and 54 different refusals of 2,304.
- Restoring `carried_by_bits` passes the same rows. C12 now says that two edges stated apart are walked "at every scalar, equal numbers or not". `a_split_edge_joins_back_unmeasured_and_one_stated_again_is_walked` checks that only over a narrow box, and never at `f64`. My probe reads 1 reading at `f64` on the head and 0 on the merge base, so the row is easy to have.

**MINOR 4. A citation in the code still points to a row this PR closes.** BY-INSPECTION, sure.
- `crates/geom-brep/src/stated_curve.rs:46` cites `a-door-that-states-one-curve-twice-…` for the offset gap, which is still open.
- That gap now lives in `an-offset-and-a-blend-state-one-curve-once-for-each-edge`.

**MINOR 5. "A plane split chooses a wall's section once … each face takes its part" is not true of the whole split.** BY-INSPECTION, sure of the reading, unsure that it can matter.
- The reduction still calls `wall_section` over one face's own reach in two places:
  - `splitting/insert.rs`, `apex_germ`;
  - `vertex_section::section_sine`, reached from `splitting/classify.rs`.
- `insert.rs:321` now links `CutWall` as the table the germ is read off, and it is not.
- Near the band a germ's class (tangent or pair) can differ from its wall's. My poses near a cone's apex found no harm from that.

**NOTE 1. The choice depends on build order, inside the band only.** DEMONSTRATED, sure.
- I took 8,000 random walls of 2 to 4 faces, about half of them leaning near the band, and re-read each from every other crossing vertex.
- The kind changed on 170 of 4,000 cylinders and 42 of 4,000 cones, and always to or from "undecided" or a refusal. Two definite kinds never came out of one wall.
- On a cone the cause is that `across` is measured from `at`.
- The least key is a fact of the body and the same over a box, as claimed. It is not a fact of the shape.

**NOTE 2. A possible new refusal in joins.** BY-INSPECTION, unsure.
- Take two clamped-spline edges with equal numbers, stated apart, on an `OnPair` description. They now read `OneCarrier::Unread`, which becomes `JoinCarrierUnsupported`. The merge base carried them by their bits.
- I could not reach this. On a transverse pair `set_edge_curve` turns `OnPair` into `Intersection`, and that join walks and succeeds (24 readings).
- It would need a smooth pair whose spline edge was split and then restated for each edge.

## The brief's claims
1. **Hull: held.**
   - Of 11,728 cylinder faces, no ruling the wall chose stood more than 0.98 of the band's zero off the plane over a face. On cones the worst was 1.43, below the escalation bound of 10.
   - By reading, every chord's face is a listed face or a fragment of one.
2. **Order: held, with NOTE 1.** The first asker matters only to the refusal's face name. `BTreeMap` order reaches nothing that I could find (by inspection). I did not test a permuted build order through a whole split.
3. **Keyed by surface record: no loss found.** By inspection, two records for one surface behave as at the merge base. I could not build a record that two faces should not share.
4. **The split's chords cannot read their own section: held.** `[a, b]` pairs carry the wall's `Rc` and ask only at the chord.
5. **Census, merge base against head on the same draws, six families (grooved rod, slotted, collared, strip, cone, tipped cone).**

| ε | poses compared | lost | gained |
| --- | --- | --- | --- |
| 1e-9 | 4,608 | 17 | 14 |
| 1e-6 | 1,525 | 13 | 13 |

   - At 1e-9 nothing was lost in the 1,536 generic and near-square poses. All losses are typed refusals in the lean, axial or apex families.
   - There were no panics. Every split's volumes summed to the whole within 1e-5, and the two versions agree to about 1e-6 at ε = 1e-9.
6. **Deleting `carried_by_bits`:** lines, circles and `Intersection` splines stated apart still join at `f64`. See NOTE 2.
7. **Documents: only partly discharged.**
   - The slotted rod cut along its axis at ±1e-6 is certified in 2 leaves at both versions. At ±1e-3 both refuse all 8 leaves, at the same node, which is before the split.
   - A slotted rod cut askew, and a rod whose radius is the variable cut askew, refuse identically with one leaf allowed, at both widths.
   - The rest (height-driven, rim-touching, steep, twice-cut) ran out of time or memory at both versions, so I have nothing on them.
   - No certificate was lost where I got one. I did not check members of the box against a certificate.
8. **Mutants:**

| mutant | topo rows (379) | the PR's sweep rows (8) |
| --- | --- | --- |
| first face's cover, not the hull | **killed**, 1 row | survives |
| first-listed vertex | survives | **survives** |
| own reach for each face | survives | killed, 3 rows |
| same reach, separate statement per face | survives | killed, at least 2 rows |
| `OfChord` in the split | survives | killed, 5 rows |
| `carried_by_bits` back | survives | **survives** |
| refusal not held | not run | not run |

   By inspection, "refusal not held" can change only which face is named.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7. **The three that matter most are marked with a star.**

- **\* Q4, stale text beside the changed code.** Sure.
  - `splitting/join.rs:25-28`, the module doc, still says the pairing "reads the section over the whole face, and hands it to each chord". The section is now the wall's, over all its faces, and held.
  - `geom-core/src/dual.rs:216` still lists `Curve3::same_content` and topo's `edge_join` as production readers of `plain_constant`. After the deletion, `edge_join`'s uses are all in tests.
  - The class is docs that name a caller this PR removed or moved. MINOR 4 and `insert.rs:321` are two more.
- **\* Q5, one fact in two places.** Sure. The *Not yet* is in the README and on `CutWall` in nearly the same words and numbers, and again in the row. MINOR 1 now has to be fixed in each. Its numbers are measurements, which date fastest.
- **\* Q7, an invariant kept by convention.** Sure.
  - `CutWall::section` takes the plane on every ask but uses only the first. Nothing in the type stops a second plane from getting the first one's section.
  - `SectionSource::OfWall(Option<&CutWall>)` lets "no wall" reach a curved face. It is caught at run time by "the split handed a curved face's chord no section" (about line 3099), and a twin invariant sits in `pairs_along_section`.
- **Q1, layers.** Likely. `section_reach`, `reach_over` and `wall_reach` each have a reason: one face, the shared arithmetic, the hull. But `reach_over` takes its cover as a closure only so that spheres and tori skip it, and that reason is not said there. `cone_face_reach` now has one production caller, `boolean/join.rs:3005`, and is a thin wrapper over `cone_region_reach`.
- **Q1, dead in production.** Likely. `Curve3::same_content` (`geom/src/curves.rs:265`) has only test callers left. Its doc still explains it by "a split's two children", which now share a statement instead.
- **Q2, repetition.** Sure. The long `cover-reader: two-sided` marker appears four times in `chord_join.rs`, almost word for word. Two of them are in `reach_over`, a few lines apart.
- **Q3, tests.** Sure. The new topo rows build `CutWall` directly, so `cut_walls` (which faces, which vertex) and the chord source are held only by the sweep rows. The mutant table shows it. `a_plane_that_leans_by_the_band_off_two_far_stretches_…` also passes with the first face's cover alone, so it proves the shared choice and not the hull.
- **Q5, names.** Unsure. `CutWall` and `SectionSource` read well. `SectionReach` and `WallReach` still describe themselves as "a face's" reach.

## What I ran and what I only read
**Ran**
- The census at two tolerances, and the lean strip at four on the head and one on the merge base.
- The wall and vertex hunt, the documents above, and six mutants over topo's `chord_join`, `splitting`, `edge_join` and cover rows and the PR's sweep rows.
- `scripts/work.py lint`: clean.
- The hosted run 52034101849 at this head finished with success.

**Only read**
- The whole diff, the PR body (no comments or reviews), DESIGN `[one-way.region]`, C12, and the closed and new tracker rows. I did not read C5 of the geom-brep README, or ERROR-DESIGN beyond a skim.
- NOTE 2 and MINORs 4 and 5 rest on reading.

**Not run:** whole suites, and sweep's own test binary. Its two relevant files were compiled into my example instead.

# Decisions of the orchestrator

- **MINOR 1: taken.** C12 and `CutWall` state the principle and no range: which leans are refused is where the two kinds of section are both undecided, from the band over the wall's length up to where rounding decides. The numbers stand in ONE place, the tracker row, with the reviewer's table (its lower end goes as the band over the length, its upper end is rounding, about 6e-16 over the band), and "a long wall" goes. README and code link the row. (That is Q5's star as well.)
- **MINOR 2: taken.** The body's table gets the planes nearly along a cone's ruling, with both counts, and the *Not yet* and its row name the cone beside the cylinder.
- **MINOR 3: taken.** Two rows: a wall whose faces are listed in another order than their keys, whose section is chosen at the least key (red with the first listed); and two edges stated apart with equal numbers, walked at `f64` (red with the bits carried).
- **MINOR 4: taken**, with a sweep of the class: every doc that names a caller, a row or a door that this PR moved, removed or closed (`splitting/join.rs`'s module doc, `dual.rs`'s list, `insert.rs:321`).
- **MINOR 5: taken as text here, as code in the next unit.** C12 says "chooses once" and marks *Not yet* for the two readers that still read their own face's reach (`splitting/insert.rs`'s `apex_germ`, `vertex_section::section_sine`), with a link to a row, P2, that the edge germs' unit takes with it.
- **NOTE 1: one sentence at C12.** Inside the band the kind can turn on which vertex has the least key, which is a fact of the body and the same over a box, and not one of the shape; no wall gave two definite kinds.
- **NOTE 2: looked at by reading.** Can a smooth `OnPair` spline edge be split and then restated for each half? If nothing does it, one sentence in the body; if something does, a row with the pose.
- **Q7, the plane: taken.** `CutWall` holds its plane from its making, so that no ask can bring a second one. **`OfWall(Option<..>)`: taken if the split can say "this face has no wall to read" by a variant of its own** in place of an `Option` that a curved face may meet; if that only moves the invariant, leave it and say so.
- **Q1: `same_content`** goes if only tests call it, or its doc says whom it serves. `reach_over`'s closure gets its reason in one line. `cone_face_reach`: yours to judge.
- **Q2: one marker for `reach_over`**, if the gate takes it. **Q3: the row's name or doc** says that it holds the shared choice and not the hull. **Q5, names**: the two docs say whose reach it is.
- **Claim 7** stands as it is: say in the body which documents were driven and that the rest ran out of time on both.
- **"Refusal not held"** was not run as a mutant: run it, on the split's rows.

No second review: I read the delta.

