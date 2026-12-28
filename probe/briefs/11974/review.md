You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11974, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Before a Boolean cuts, its *glue door* asks of each pair of faces that come near whether their surfaces touch along a curve. `Clear` says that they do not; `Unread` says that nobody read it, and then no *box* (a document's parameter over a range, computed on as intervals) is certified over it. For kinds that the door has no reader for, main answered `Clear` with nothing read. This PR says `Clear` only where a proof says so, and `Unread` elsewhere. So two faults matter: a `Clear` that is false, which lets a wrong certificate through, and an `Unread` that costs a user a certificate or a build.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11974`, `.../issues/11974/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12.
- `crates/topo/src/boolean/glue.rs`: `distinct`, `touching_nowhere`, `verify_distinct`, `ruled`; `crates/geom-brep/src/shared_ruling.rs`, whole; `geom_brep::coaxial_tangent_kinds`, `tangent_locus_kinds`; `rim_wedge::rim_exists`; `CandidateRead` and `read_candidate` in `geom-core/src/k_stats.rs`.
- The three tracker rows of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The proof.** The doc of `may_share_a_ruling`: two distinct quadrics that touch along a curve hold it twice over, so it is a line or a conic; `Q1 = λ·Q2 ± l²`; a conic gives both cones one apex; a line of touch runs through every apex. Work it through yourself, the degenerate cases too: a cone and a cylinder, equal cones mirrored, a cone and a plane, two cones with parallel axes, imaginary double curves, a plane as a quadric. Then try to build a pair that touches along a curve with an apex off the partner: solve for it numerically over drawn pairs, beside the algebra.
2. **"Clear by kind."** Two planes, two spheres, a plane and a sphere or a spheroid touch at a point at most when they are distinct carriers. Is *distinct* decided before this function is asked, for each caller, and over a box too?
3. **What stays clear without it.** `read_there`: a pair whose kinds have a reader answers `Clear` from one curve (`NotTangent`). Can such a pair be not tangent along the curve that was read and touch along another: a cone and a torus about one axis (the author's own doubt), a torus and a cylinder or a plane (two circles), two tori, a sphere and a torus, two parallel cylinders? For each, is there a reach of the FACES that holds the other curve? A pose that certifies over it is a MAJOR; if main does the same, say so, and give the document.
4. **The limit.** Clear is of an exact touch. An apex 1 to 3 escalations off leaves a stretch of ruling within the band. The author built one half-angle and four blocks at `f64`. Draw other half-angles (a flat cone, a sharp one), a cylinder and a cone as partner, both sides, and boxes: does any result have a wrong volume, fail `validate_pseudomanifold` on its own records, or certify over a member that refuses?
5. **What it costs.** 70 of 150 cone scenes were compared, and no spheroid, because no document made one then; main has moved. Draw cone scenes that a user makes: a countersink, a chamfered hole, a cone's tip on a face or in a corner, a cone on a cylinder of the same rim, a funnel, a cone boss on a flat; at ±1e-6 and ±1e-3; main against head. Every certificate lost by its document and the pair that was left unread. Then the same with spheroids and elliptic cylinders, which main now builds more of.
6. **`f64`.** Does any operation at `f64` now refuse or build otherwise than on main? The body speaks of drives that "refuse at the witness": is that the drive's refusal, or does the plain evaluation change for a user who has no box?
7. **The record.** Whole records, box against members, where the farther apex changes hands inside the box (two apexes at equal distance off), and where one apex is decided off and the other is in band.
8. **The rows can fail**: four mutants of your own, each alone.

**Weigh in the style lane:** Q2 (is the table's proof stated once, or again in the row, the doc and the test), Q4 (`step-import` relies on the function that was renamed: does its use still mean what it says), Q7 (the last arm of the match: a new kind must not fall into it unseen).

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
