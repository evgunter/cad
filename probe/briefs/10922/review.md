You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10922, at the FROZEN HEAD `b9b4887d2d8fbcc65557bff9867239af34fce393`, against its merge base with main, `3eb64fd631388987d97f6e8c7000a3639b81175a`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The census asks every pair of cells of two solids (an edge and a face, a vertex and a face) whether they touch, off heights over a plane. A height decides within a band: zero within ε, off the plane past Kε (K = 10), and undecided in the gap between. A model is driven in two lanes, `f64` and the symbolic interval scalar over a parameter box, and a leaf of the box certifies where both lanes' records of decisions match and nothing is left open; the certificate speaks of every member of the box. An undecided reading that is final (in the gap at every member) refuses the leaf at once, one that is not divides it. Before this PR, a pair with an undecided height left that height, and all that was tried under each sign it could take, on the record, also where the pair holds nothing under any sign. This PR reads such a pair as clear.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-core/src/k_stats.rs`: `read_candidate`, `ask`, `step`, `AttemptEnd`, `Bracket`, `prove`. ERROR-DESIGN E6.
- `crates/topo/src/census.rs`: `pair_under_signs`, `heights`, `Came`, `speaks`, `undecided_signs`, `EfPair::on_signs`, `pierce_span`, `pierce_inside`, `ef_overlap_lane`, and the passes 1 to 5 that `on_signs` names.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10922 --jq .body`, `gh api repos/evgunter/cad/issues/10922/comments`), and the rows under `work/` that it adds or changes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **A pair read clear is clear at every member.** This is the heart. The signs read are all that any member can take, each over the whole box. Look for a member that takes a pair of signs that was not read (the filter on opposite signs both ways, `undecided_signs` where the side is proved at the least band, a height wide enough to be a sliver on both sides), or that finds a contact where the box's reading under its signs says clear.
2. **Whatever touch a clear pair may hold is read by another pass, and that pass does speak.** The doc of `EfPair::on_signs` says which. Take each line and find a pose where that pass is silent too: its own cull, its own band, a declared pair that is skipped, a face with holes, a curved neighbour, an edge whose end is in the gap and whose vertex the vertex passes leave undecided. Above all at `f64`, where main refused and this head answers: does any body now build, or any assembly pass, that holds a contact nobody reports? Draw blocks, wedges and prisms with heights in the gap (1ε to 10ε, on both sides, tilted ones included), against an exact oracle, on this head and on the merge base.
3. **A lever within ε under opposite signs is no member's.** The argument is that each decided side is past Kε. Does it hold for a side that was only PROVED, at the least band, for an undecided height? There the side is not past Kε. Work it out for one height decided and the other proved, and for both proved.
4. **The two lanes' records agree** where one lane decides a height and the other does not. `heights` keeps its verdicts where all decide and drops them where one does not, and a clear candidate leaves nothing. What of a pair that is not clear, a `Stands` or an `Unread`, with the heights decided at the witness and not over the box? Can a leaf certify there, or refuse for good, where it should divide?
5. **`speaks` is final only where no smaller box could settle the pair.** Find a pair refused as final of which some member is clear or decided; and one that is final at every member and is divided to the depth budget for nothing.
6. **No finding changes**: what is pushed to `errors`, and in which order, is as on main for every pair that is not clear, at `f64` and over a box.
7. **`read_undecided`'s one caller left** (a boundary edge of undecided length): is its row right that no pose reaches it?
8. **The rows can go red** for what their docs say. The author names 13 mutants; try others: `Came::OnRecord` read as clear, the frame's escalations not asked, `speaks` answering the first height, the lever's `Some(None)` as a refusal.

**Weigh in the style lane:** Q1 (`Came` beside `CandidateRead`, `pair_under_signs` beside `read_undecided` and `undecided_carriers`: do they earn their places?), Q2 (the doc of `on_signs` carries the soundness in prose: what of it could the code hold?), Q4 (who else relied on such a pair being left `Unread`), Q5.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, the draws of claim 2 on both heads, the arithmetic of claim 3, and mutants where a row looks weak. The author ran topo's and editor-core's fast sets on this head; don't run them whole.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/census-heights` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
