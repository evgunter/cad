You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11757, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A plane split joins the crossings of each curved face along what the plane cuts that face's wall in (two rulings, one ruling, an ellipse, a branch of an open conic). Main read that section once for each face, and again for some chords, each over its own face's reach, so two faces of one wall could be cut along two curves. This unit reads it once per wall (`CutWall`), over the hull of the reaches of the faces that the plane crosses, from the crossing vertex of least key, and holds the answer or the refusal. The risks: a reach that is the wrong one for some face, a choice that depends on an order or differs between a box and its member, an ordinary split that is now refused, and a crossing paired along a curve that is not its face's.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/DESIGN.md`, `[one-way.region]`; `docs/ERROR-DESIGN.md`, E1, E6 and E12; `crates/geom-brep/README.md`, C5 and C12.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11757`, `.../issues/11757/comments`).
- `crates/topo/src/splitting/join.rs` whole; in `crates/topo/src/chord_join.rs`: `CutWall`, `wall_reach`, `reach_over`, `section_reach`, `wall_section`, `plane_wall_case`, `chord_spec`, `SectionSource` and every caller of them; in `crates/topo/src/cover.rs`: `face_cover`, `axial_range`, `cone_face_reach`, `cone_region_reach`, and `Cover::hull` where it is defined; `crates/topo/src/boolean/edge_join.rs`: `carried_far` and its caller.
- The rows of `work/boxfinish` that the diff closes and opens.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The hull of the faces' covers, read from the least crossing vertex, is a true reach of every face that takes the section.** For each wall kind: does a pose decided "along the axis" over the hull hold within the band on each face, and does a pose decided the other way hold on each? The faces are those that the plane *crosses at a null edge*: is there a face on the wall that a chord is later cut in, or that the section is read for, and that is not in the list (a face touched and not crossed, a face made by an earlier chord, a ring's face, an uncut whole-turn wall)?
2. **The choice depends on no order and is the same at every member of a box.** Which vertex key is least is a fact of the body: is it the same fact for the `f64` witness and for the box, and for a body built by another order of the same operations? Does the first face to ask matter to anything but the face that a refusal names? `BTreeMap` over `SurfaceKey`: does an order of keys reach a result?
3. **Walls are keyed by their surface record.** Two faces with equal surfaces under two records are two walls: is that a loss against main, or only what main had? Is there a body in which one record serves two faces that no single section should serve (far sheets, two nappes, a periodic wall crossed twice)?
4. **"The split's chords cannot read a section of their own", and nothing takes an answer that is not its face's.** `[a, b] => vec![(a, b)]` pairs a face crossed twice without asking its section: is the chord then taken from the wall's section always one through both crossings (two rulings of which the face holds one; an open conic of which it holds one branch; an ellipse arc the right way round the seam)?
5. **Nothing ordinary is lost.** Author at least four families that the body's table does not have: a rod with several grooves cut obliquely, a wall in many stretches along its axis, a wall split by its seam and by a slot, a body after a Boolean whose wall is one record in several faces, near-tangent planes. Split at `f64` on the merge base and on the head, with the same draws: count lost, gained and changed, and compare volumes. Then the refused leans: is each new refusal typed, does it name what is true, and is the range on C12 and `CutWall` (about 2.5e-11 to 5e-7 over a wall 40 long) right at another length and at another eps (1e-6)?
6. **`carried_by_bits` is deleted and nothing rested on it.** Two edges stated apart with equal numbers are walked at `f64` now: which doors still make such edges, does any join that main made refuse for it or read `WithinBand` otherwise, and does the record of a box and its member agree there?
7. **Over boxes.** Drive three documents with a split through `editor-core` at ±1e-6 and ±1e-3, at the merge base and at the head: what each answers, in how many leaves. A certificate that a member contradicts is a MAJOR; one that main gives and the head does not is a MAJOR too.
8. **The rows can fail.** Mutants: the first face's cover in place of the hull; the least vertex as the first listed; the held section re-read for each face; the chord's section by `OfChord` in the split; the refusal not held; `carried_by_bits` back. Which survive?

**Weigh in the style lane:** Q1 (`section_reach`, `wall_reach`, `reach_over`, `cone_face_reach`, `cone_region_reach`: is each needed?), Q2, Q3, Q5 (the names `CutWall`, `SectionSource`; whether *Not yet* is said once), Q7.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one harness in topo (its unit tests) for claims 1 to 4 and 6; one in `editor-core`, or a small example over the public doors, for claims 5 and 7, built once at the merge base and once at the head; the mutants on the new rows. Never build sweep's `all` test binary (about 9 GB in rustc): run its rows through a test file of their own if you need them. Don't run whole suites: hosted runs have them.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
