You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11116, at the FROZEN HEAD that your prompt names, against its merge base with main (`git merge-base origin/main <head>`).

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel certifies a document over a box of parameters: it runs once on numbers (a member, `f64`) and once on enclosures (the box, `Sym<Interval>`), and a leaf of the box certifies only where both runs leave the same record of decisions and the box leaves nothing undecided. Two bodies that stand on each other with a smooth joint (a half ball on a rod) share a circle, the rim, along which their walls are tangent. Beside the rim each wall lies within the band of the other, so an edge of one read against the other's surface stays undecided. PR 10971 read such an edge against the rim instead, for a sphere and a cylinder that both hold the whole rim. This PR states the general rule, "two walls that turn about one axis and are tangent along a circle meet at that circle and nowhere else", asks it once where the pair is glued, and applies it to every kind of edge, by either of the edge's two faces.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/topo/src/boolean/mod.rs`: `junction_of`, `GluedJunction::alone`, `JunctionCert`, `GluedPairs::cover` and what builds it, `beside_rim`, `touch`, `coaxial_circle`. `boolean/reduce.rs`: `off_the_rim`, `curved_face_arm`, `covered_ends`, `covering_parents`, `span_on_locus`, `touch_inside`. `boolean/sectors.rs`: `pair_sectors`, `BoolSector::of_star`, `leaves_a_rim`, `leaves_the_rim`, `touch_or_departure`. `bound_side.rs`: `BoundCurve`, `BesideRim`.
- `coaxial_tangent` and the four poses it reads (`crates/geom-brep/src/pair_section.rs`).
- `detached`, `splice`, `splice_superseded` in `crates/geom-core/src/k_stats.rs`; ERROR-DESIGN's E6; the junction bullets of `crates/topo/README.md`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11116 --jq .body`, `gh api repos/evgunter/cad/issues/11116/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The rule is true for each of the four pairs of kinds that `coaxial_tangent` reads** (cylinder with sphere, sphere with torus, cylinder with torus, plane with torus), the whole surfaces, not the faces. Which other pairs can be glued a junction, and what do they do now?
2. **The rim is the circle that the pose speaks of.** `alone` says that the pose found a tangent circle; the rim is the circle the two faces share. Two surfaces read as tangent within ε may share a circle that lies up to about √(2ρε) beside the tangent circle, and then truly cross there and once more on its other side (a ball cut at a latitude just off its equator, standing on a rod whose radius is the cut's). Does anything go wrong for an edge that ends or runs between the two crossings, on a wall that goes on past the rim for part of a turn? The author varied the radii; I do not know that this pose is among them. A wrong body is a MAJOR.
3. **No body changes for the worse at `f64`.** The author drew 210 notch poses on a ball and a rod. Draw others against an oracle of your own (closed-form volumes, or both orders and validation): tori inside and outside, a ring on a plate (a plane and a torus), part turns on both sides, an edge that crosses the rim inside its span, an edge that runs along the rim for part of its length, cuts and intersections beside unions. A refusal that main did not have is a finding; a wrong body a MAJOR.
4. **`cover` now claims a side for pairs whose kinds alone did not prove one** (`alone || tangency_certifies_side`). Every reader of `cover` is affected, not only the two that this PR is about. List them, and say for each whether the claim is true of what it asks, on the torus's far side too.
5. **`off_the_rim` now runs first, for every kind of edge**, ahead of the arms for declared shared carriers, lines and splines. Is there an edge whose own arm answered more, or otherwise, than the rim does (an edge that lies in both surfaces, an edge whose end is on the rim's circle but outside the other face's trim, a spline that touches the circle inside its span)?
6. **Either face of an edge answers.** Where one decides, what the other left open is superseded, not dropped silently. Can the box and its member, each with another face deciding, leave records that differ with nothing open, or a closed box over a member that refuses? Two that disagree are a kernel fault: can a legal body, or two radii within the band, reach that fault?
7. **The record does not depend on the order of the two faces**, nor on which body is A.
8. **A pose in band leaves its readings open and claims nothing.** Over a box where the pose is only partly in band, does a split settle it?
9. **48 of 420 poses now end as `UnpairedLooseEnds`** where main refused with a reading in band. The author looked at two of them and filed them as one known row. Look at others: is each a strip thinner than ε, or is one of them a pose that this PR sends to the join with something unsettled?
10. **The rows go red** for what the body says, by mutants of your choice: at least the first face alone being asked, a cone let in, and `alone` always true.

**Weigh in the style lane:** Q1 (`rim` and `alone` in one struct hold the same rim twice; `leaves_a_rim` and `off_the_rim` each spell the same "either answers, the other superseded" by hand: does the crate have a door for that?), Q2 and Q4 (names and docs that still say that a rim "parts" two faces), Q5 (the README's bullets against the code).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending. sweep's whole test binary takes 8.6 GB to build: write your probe as a small test file or example of its own.
- What is enough: the reading; a randomized hunt for claims 2 and 3 over poses that the author's draws do not contain; the reading for the rest; the mutants. The author's rows are in `crates/sweep/tests/a_body_on_a_rods_cap_glues_as_its_rim_reads.rs`, and an earlier reviewer's corpus with closed-form volumes is `probes/review-half-ball/half_ball_probe.rs` on `review/half-ball`: start from it. Say first what they leave out. Don't run whole suites: they are running hosted.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/one-circle` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
