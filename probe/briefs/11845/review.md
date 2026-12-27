You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11845, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Where an edge has no closed image on a spline wall, `carrier_image` (`crates/geom-brep/src/carrier_image.rs`) fits one through feet on the wall. Each foot is a verdict (`WallFoot::Image`), and a box comes to another number of feet than a member of it does, so their decision records differ and the drive refuses the leaf for good (`Parted`). The PR seals the feet with the image (`Proposed`). They leave the record where the image's certificate holds, and stand where the certificate or the search refuses, or where no certificate is asked for. The risk is a dropped reading that somebody rested on: then a box is certified while one of its members would answer differently.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11845`, `.../issues/11845/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12; the search and drop rows of `docs/predicate-dimension-audit.md`, F100 among them; `Sealed`, `look`, `splice`, `dropped_under` in `crates/geom-core/src/k_stats.rs`.
- `carrier_image.rs` whole; `spline_door`, `plane_nurbs_incidence` and `chart_image` in `edge_nurbs.rs`; `FittedLane::general_image` with `PcurveCache::admit_fit`; `trace_plane_nurbs_within` in `ssi.rs`; `ssi/ends.rs`'s callers of `images`.
- The tracker rows that the diff closes and opens.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The certificate rests on no foot.** For each door that calls `settle`, name what its certificate reads, and show that it would hold or refuse the same whatever placed the image. Is there a door whose "certificate" proves less than "this image is the curve's on this wall" (a tube without incidence, one end only, a branch taken as the only one), so that a foot carried the rest?
2. **What is read after a certificate** (the lap, the joints, the reach in the chart, `through(&images)`) is each a decision of its own, on the record in both lanes. Look for a caller that uses the image's knots, spans or break places to decide something that is not on the record: a box's image has other knots than its member's.
3. **A box's image and a member's may be different curves.** With the feet gone, nothing on the record says so. Can two images that both certify lie on different branches of the wall (a closed wall's laps, a fold, two sheets inside the band), so that the box is certified for a member that is built on the other branch?
4. **An open foot beside a certificate that holds is dropped.** The body says that no real pose of about 150 has both. Look for one, over a box too; where you find it, say whether every member is then built alike.
5. **Attempts that refuse and go on.** `trace_plane_nurbs_within` and the grades of `ssi/ends.rs` try again after a certificate refuses. The refused try's feet stay on the record although a later one holds. Is that main's record as it was, is it `f64` only, and is the sentence at `Proposed` true of it?
6. **The order of the record.** Feet that stand are spliced ahead of the certificate's readings. Is a refusal's record equal to main's, reading for reading, on drawn poses at `f64` and over boxes?
7. **Images that no search placed** go through `Proposed::unsearched`. Is any of them the output of a search whose readings then stay loose on the record?
8. **The rows can fail.** Run the two named mutants, then two of your own. Does a row see a door that calls `uncertified` where it should `settle`?

One drawn family of your own for claims 3, 4 and 6: bilinear and curved walls, open and closed, edges on and off them, boxes in the wall's shape and in its turn, whole records of the box against three members each, through `FittedLane::general_image` and one at-rest door.

**Weigh in the style lane:** Q1 (does `Proposed` need `map`, `unsearched`, `uncertified` and `settle`, or is one of them a second way to do the same?), Q2 (`Proposed`'s doc, the README's bullet and F100 say the rule three times: which is its home?), Q3, Q4 (is there a second sealed-with-its-search holder in the workspace that this repeats?), Q7.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts and the timings. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one harness in geom-brep's unit tests for the drawn family and the mutants. topo's unit-test binary takes 8 to 9 GB in rustc: build it only if a claim needs it. Never build sweep's `all` test binary. Don't run whole suites: hosted runs have them.
- Reds that main has too: say so by name, and go on. Known in geom-brep's slow set: `rest_rows::a_carried_rim_arc_certifies_at_rest_and_refuses_once_a_surface_stands_off_it`, `rim_rows::a_rim_within_eps_of_its_partner_certifies_on_either_side`, `curve_pair::arc_held_rows::two_arc_held_ellipses_through_one_point_meet`, and the rows of `work/green/main-red-five-*`.
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
