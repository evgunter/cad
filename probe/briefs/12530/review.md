You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 12530 (`gh api repos/evgunter/cad/pulls/12530`), at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch. The PR's body is a hypothesis like this brief.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A face's flux (its share of the volume) and its area are integrals along its edges, each returned as an interval that has to hold the true number. The reader of a cylinder's, a sphere's and a torus's edges took the edge's span, a piece's width, its place, its middle and the middle's offset as rounded `f64`s, and entered each as if it were exact. So an interval could miss the truth by a few roundings. This change takes the pieces from `taylor::pieces_between`, whose ends are `f64` places that tile the span, and encloses each difference of two places. **An interval that still misses its exact integral, and a reading that became so wide that an answer is lost, are the faults to look for.**

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/DESIGN.md`, `[verdicts]` and what it says of enclosures and rounding; `crates/geom-core/README.md`, "Float rounding".
- `crates/geom-brep/src/props/quad/rotational.rs` (the module docs, `TrimEdgeQ`, `HarmChan`, `harmonic_edge_integral`, `harmonic_rule`, `rim_terms`, `harmonic_metric_length`, `chart_end`, and who calls each), `props/trig.rs` whole, `props/taylor.rs` (`node`, `pieces_between`, and its other callers), `props/bracket.rs`.
- The two tracker rows of the diff.

This brief and the code's own docs are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The enclosure holds the integral of the edge as it is handed over.** Against an oracle of your own, in rationals or in a precision high enough that its error is stated, and not the author's row: rims, helices, AND images with a real harmonic part (both `p` and `q` with cosines and sines, where the trig, the remainder and `f''` matter), at 1, 3, 16, 32 and 64 pieces, forwards and backwards, with bracketed limits (`t0`, `t1` of a width), with base trig of a width, spans from a few ulps to several turns, and far from zero (`a` at 1e3 and 1e6, where a difference of places rounds most).
2. **Nothing else in this reader is still entered as exact.** `limit` takes one number out of a limit's interval: is what it leaves out always in the pad? The envelope's pads (`f_mag`, `wt`, `mismatch`) are products and sums at `f64`. The author's scan lists twelve such places elsewhere and one in this file (`end_slack`): is there one in this file that it missed?
3. **The pieces tile.** `pieces_between` drops pieces of no width, and its `node` is `a + (b - a) * (i / n)`. Are the places in order for every span, do the first and the last equal the limits, and is an edge of a few ulps, of no length, or with `a > b` read as before? A limit that is not finite.
4. **`trig_at` with an enclosed offset**: the quarter turn `k` is taken at the offset's middle. An offset whose width straddles the boundary between two quarters, one at the reach, one that holds zero but is not zero, one a radian wide. Is its doc's statement of the width true?
5. **No verdict moves, and no reading widens so that one could.** The author compared 5,726 readings of the fast tests. Draw your own: faces whose area or flux is small beside their edges' terms (a sliver, a thin band, a face far from the origin), long helices, many turns; old rule against new, widths and answers. Is there a face that settled at a round and now needs another, or refuses?
6. **The callers that changed by a `pt(..)` alone** (`aslant.rs`, `spheroid_rim.rs`, `taylor.rs`, `trig_at_limit`) return the same bits as before.
7. **The row can fail.** Its units (`2⁻⁵⁶`, `2⁻⁵²`, `2⁻¹⁰`, `2⁻¹²³`) and its `i128` arithmetic are exact and do not overflow. Plant the faults that its doc names, and three of your own: one in the remainder's `h³/24`, one in the middle's offset, one in a sign. Say which faults no row sees.

**Weigh in the style lane:** Q1 (the other lanes in `taylor.rs` integrate over the same pieces: is `harmonic_rule` still a second copy of one of them, and `trig_over` a second way to spread about a middle?), Q3, Q5 (the module docs' account of what is enclosed), Q6 (the twelve places in the new row: is P1 right, and is one of them cheap enough to have belonged here?).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts. Prefer the foreground. Never end a turn with a run pending. Other agents share the machine.
- What is enough: `geom-brep`'s unit tests by name, with probes of your own beside them (the readers are private), and, for whole faces, a small crate outside the workspace on `sweep`'s public API. Don't build the test binaries of topo or editor-core: the machine has 15 GB and the author's lane works on it. Don't run whole suites: they are hosted.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push nothing. Keep rows and probes worth keeping as commits in your worktree, and name them in the report. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub. A MAJOR goes to your dispatcher at once, before the report.

## Report

Your final message, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.
