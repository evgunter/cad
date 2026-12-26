You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11740, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A tangent edge is certified by its two surfaces staying within the band's zero of each other all along the edge's curve (the *touch*). A drive certifies a leaf (a box of the document's parameters) as holding for every member, so a touch decided `Zero` over a box where some member's surfaces part by more is a false certificate. Over a box the touch was read off one enclosure, as wide as the box, or off a zero of the symbolic form. This unit lets a second bound answer: `|d1| + |d2|`, the closed-form distances of a circle from the two surfaces. The risk is a bound that is too small for some pose, and a record that a box and its member leave differently.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/ERROR-DESIGN.md`, E1, E6 and E12.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11740`, `.../issues/11740/comments`).
- `crates/geom-brep/src/circle_distance.rs` whole; in `crates/geom-brep/src/edge_nurbs.rs`: `tangent_witness_limb`, `tangent_touch_limb`, `free_residual`, `TouchMargin::decide` and every caller of any of them (at rest, at mint, in the lanes); `crates/geom-brep/src/implicit.rs`: the residuals and `cone_offset`.
- `crates/geom-core/src/ladder.rs`: `climb`, `Answering::Any`, `Rung`; `crates/geom-core/src/k_stats.rs`: `asked`, `Answer`, `decide_reported`.
- The two rows of `work/boxfinish` that the diff closes and the one that it opens.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **`circle_distance::upper` is an upper bound of the distance from the surface of every point of the circle, at every member of a box.** Derive each arm yourself. Poses to try: a circle whose plane is square to the surface's axis plane (a lean of a right angle), one whose axis is opposite to the surface's, a circle about the cone's apex or across it (both nappes: is a cone here one nappe or two?), a circle inside a torus's hole, about its tube and near the axis, a sphere far off the circle's axis, a radius near the band, centres 1e4 m from the origin. Over boxes at `Interval` and at `Sym<Interval>`: is each term's enclosure an enclosure (`abs`, `norm`, the root in `from_radius` where its radicand's enclosure reaches zero, the quotient)? Are `frame.axis()` and the stored radius of unit length and positive at every member?
2. **`|d1| + |d2|` within the zero proves what the touch asks.** The enclosure bounds the separation that the certificate needs, and the sum has to bound the same thing: the same operands, the same senses, the same span of the curve, the same units (a residual is no distance). Is there a touch that the enclosure would decide *Positive* or leave open, for a member that truly parts, and that the sum decides `Zero`? Drive it with surfaces whose residual and distance differ to second order, at the band's edge.
3. **It never refutes, and what is refused is the enclosure's.** All nine pairs of outcomes (the enclosure Zero, off zero, open; the sum Zero, off zero, open): what answers, what is on the record, what escalation comes back, and is a leaf then split or refused as it should be (`terminal_sliver`)? Is the answer the same for a box and for the witness at `f64`, whose arm is another one, in each case where both decide? Where the enclosure decides off zero and the sum `Zero`, two bounds of one number contradict each other: can it happen, and what does the climb do?
4. **"The two witness limbs run first, as before", and lose nothing.** With the touch now shown where it was refused, is a later reading reached over a box that no box reached before (the covers, the wedge, the pcurve), and is any of them wrong or unguarded for it?
5. **The document.** Author, through `editor-core`, three neighbours that the author did not drive: a flare turned inward, a flare on a cone or on a sphere in place of the rod, two tori that share a rim. Over ±1e-9, ±1e-7, ±1e-6 and ±1e-5: what main answers and what the head answers, how many leaves, and for each certified leaf whether its two end members build alike at `f64` (the same counts, volume within the bracket). A certificate that a member contradicts is a MAJOR.
6. **What it costs**: the touch asks a second bound wherever the first is left open. Time a filleted block over a box on its radius at main and at the head, in release.
7. **The rows can fail.** Mutants: the sum as `max`; the lean's `sqrt(2)` as 1; the offset out; `from_radius` as the residual; the sum's off-zero verdict taken as an answer; the sum asked first. Which survive?

**Weigh in the style lane:** Q1 (is a circle's distance from an analytic surface already computed elsewhere: `carrier_distance`, `implicit_residual`, `conic_distance`, the covers' heights?), Q2, Q3 (the drawn row and its tolerances of 1e-2), Q5 (`TouchMargin`'s doc and its two arms), Q7.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one harness in geom-brep for claims 1 to 3 (its unit tests, or a test file of `tests/all.rs`); one in `editor-core` for claims 4 to 6, built once at the merge base and once at the head; the mutants on the new rows. Never build sweep's test binary (about 9 GB in rustc). Don't run whole suites: hosted runs have them.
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
