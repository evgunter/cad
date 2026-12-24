You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10598, at the FROZEN HEAD `aa7b6d7c48a4a2053cec82033f62072eee2dbc4e`, against its merge base with main, `243b98738c75a6c564d5063c52869d7c3a172b6d`.

This is a FULL review: claims to falsify, and the style lane. You are its only reviewer.

**The setting.** `geom_brep::curve_pair::meet` lists where two spans (pieces of edges' curves) meet. A meeting that is missed is a silent wrong answer, and a needless refusal is a union that fails. The PR changes two things.
- **The end rule.** An end that holds a meeting stands for every meeting that a certified run of its span joins to it. `run_from` passed over the meeting at the span's OTHER end, so a short arc that lies wholly in the other curve's zero refused on its own two ends. It takes that one too now.
- **A root past a span's end** (`pose.rs`, the page's section of that name) is dropped where every end of both spans is proved near the other curve, or farther off than the way out to the root. By the bound on the bend, "near" was the band's escalation `e`, which could pass over a meeting. It is `n = (√(e² − z²) − σz)/√(1 + σ²)` now.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-brep/src/curve_pair/pose.rs`: the page's section "A root past a span's end", `way_out`, `an_end_answers`, `line_conic`; and in `curve_pair.rs` `run_from`, `run_joins` and what reads the index that they answer.
- C5 in `crates/geom-brep/README.md`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10598 --jq .body`, `gh api repos/evgunter/cad/issues/10598/comments`).

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The proof that no meeting is passed over where `e ≥ √5·z`,** by either bound. This matters most. Work it through yourself: the definitions of `N`, `Q`, `δ` and `h`; that `H` moves by `σ` for each metre "along" (along the line, or its shadow?), so that the `δ + z` it is multiplied by is measured the same way; the step to `h√(1 + σ²) + σz`; and that an end which is "on the list or held" does refuse or answer in the code, and is not only said to. Then try to break it: a harness against an oracle in higher precision, drawing ends in the last percent of `e`, both orders, the arc stopping between `N` and `Q`, conics from a circle to a needle, leans up to where `Turn` and `Bend` stop being proved. The author's 154,000 draws don't reach the sliver, so aim yours at it.
2. **Where both bounds are proved** the code takes `near = e` with the LESSER of the two for `farthest`. Is that sound, when the lesser is the bend's and `near` is the lean's?
3. **The other end.** One end now stands for both, where the whole span lies on the other curve.
   - Try a closed span, whose two ends are one point: does a run from the seam right round to the seam join what it shouldn't?
   - Is the last run asked for the whole span, when the meetings in between are joined one at a time?
   - Who reads the answer? A reader that takes `Hit::End` as "this vertex is on the other curve" now hears of one end and not of the other. Follow that through `topo` (the census, the splitter, the boolean's joins) and say whether any reader goes on without the second vertex where the pair refused before. A body built wrong, or a contact passed over, is a MAJOR.
4. **"No answer turned into a refusal"** and the reverse. The counts are for `√(e² − z²)`, and the head has `n`. Count on the head, against the merge base, with the sliver in your draws.
5. **At `Interval` and `Sym<Interval>`:** can `n` lose what the witness proves over a box, so that a drive splits or refuses where main went on? The square roots and the division are new there.
6. **The rows go red** for what they say. Make at least five mutants: the other end left out, the order of the runs, `near` as `e`, the `σz` left out, the bend's bound used without its premise.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: claims 1 to 4 worked and measured, 5 and 6 on geom-brep alone. No slow set is asked of you.
- Push rows and harnesses worth keeping to `review/short-arcs` (never merged). No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
