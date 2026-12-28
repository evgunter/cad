You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11972, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Where a face of one solid meets a face of the other, their surfaces cross in a curve, the pair's *section*. The operation reads it once and holds it (`boolean::section_table`). A *germ* is a direction in which the section leaves a point (its *site*); the join then lays a *chord*, an edge along the section, between two germs. Main gave a germ that runs along an edge of one solid a curve of its own (the plane of the edge's conic), so one pair could have several curves, and a *box* (a document's parameter over a range, computed on as intervals) could choose otherwise than a *member* (one value in it, at `f64`). This PR makes every germ of a pair ride the one held section, deletes the lane that did not, and has each germ hand on the *foot* (the section's parameter at its site) that its mint read, in place of reading it again. A box is certified only if nothing is left open and its record is its members'.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11972`, `.../issues/11972/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12; `[one-way.region]` in `docs/DESIGN.md`.
- `germ_branch`, `Ridden`, `germ_reading`, `carried_seats`, `carried_foot`, `bool_connect`, `kind_arm` in `crates/topo/src/boolean/join.rs`; `GermSite` and `SectionTable::key` in `boolean/section_table.rs`; `JoinPlan::runs`, `carried_chord_spec`, `CarriedCtx` in `chord_join.rs`; `held_reads` and `read_vertex_on_face` in `boolean/vtxfac.rs`; `CarriedSection::site` and `place_leaving` in `geom-brep`.
- The tracker rows of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **Nothing that builds on main is lost, and what builds is right.** The author's documents are rods and slabs. Draw what they leave out: an edge of one solid lying in a cone, a torus, a sphere, a spline wall, an elliptic cylinder of the other, in both orders, all three operations, turned and far from the origin, at 1e-9 and at 1e-6. For each kind pair whose germ ran on the deleted lane (`KindArm::None`): does the table carry it, or does it now refuse `no_arm` where main built? Volumes against an independent count, `validate_pseudomanifold` on the result's own records, and a second operation on the result.
2. **One foot serves both solids.** The foot is read at the A copy's point and handed to B's chord too. Where the two solids' vertices at the site differ by up to a zero (a contact found in the band, a declared one, a pierce whose point one side stores), does B's edge still end at B's own vertex to what the kernel allows, over a box too? Poses at 0.3, 0.5 and 0.9 of the zero.
3. **A foot is the right end's.** `JoinPlan::runs` gives the order, feet are known by half-edge. Closed sections with the site at the seat, a chord of a whole turn, two chords between the same two sites, a chord that arrives at the copy across the null edge, a germ whose component is not the chord's (`filter(.. == k)`: when is it not, and what is read then?).
4. **`GermSite` holds one reading for each section.** Its key is the pair of surfaces. Can two sections of one operation share that key at one site and differ (two faces on one surface with other extents, a section held in two places)? Can one site ask with bodies that a mint has since changed?
5. **The record.** A second reader that no longer asks leaves no verdict. So a box and its members must drop the same ones: whole records, box against members at the ends, the middle and at random, on poses of your own where a foot is near a node, near the seat and near a seam. The body says that four boxes of 294 refuse that main does not: see that each is open (a box that would be split) and none a sliver.
6. **The edge's direction and the section's agree.** A germ along an edge took its heading from the edge's own curve; now `FootHeading` is read against the section's tangent. An edge that runs against the section's sense, one that is tangent to it at the site, one whose piece is shorter than a few ε.
7. **The deleted lane had no other caller**, and nothing in docs, comments or tests still speaks of it.
8. **The rows can fail**: four mutants of your own, each alone; among them the two ends' feet swapped, B's chord handed the foot of the wrong germ, and `GermSite` keyed by faces of one operand.

**Weigh in the style lane:** Q1 (`GermSite` beside the table's own `germ_foot` cache and `HalfGerm::foot`: three places that remember one reading), Q2, Q4 (who still relies on an edge's germ riding its own plane), Q7 (`Ridden` with a `None` foot that means three things).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts. Prefer the foreground. Never end a turn with a run pending. Other agents share the machine.
- What is enough: a small crate of your own outside the workspace that uses topo's and sweep's public API and `test_support` (a probe crate to start from: `boxfinish/probe-11920-chains` at 23bddc50d96cddaf16deaafebd855ae6a090fe9b, `probe/rv-lab2/`), and topo's unit tests for the readers, by name. topo's test binary takes 8 to 13 GB in rustc: one job, `CARGO_PROFILE_TEST_DEBUG=0`. Don't build sweep's `all` test binary, and don't run whole suites: they are hosted.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push nothing. Keep rows and probes worth keeping as commits in your worktree, and name them in the report. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub. A MAJOR goes to your dispatcher at once, before the report.

## Report

Your final message, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.
