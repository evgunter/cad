You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10884, at the FROZEN HEAD `01522054cab19e0223025071731df1b65c863516`, against its merge base with main, `b7eda1409342dc484443d77c9d282cdc2a301aca`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A model is driven in two lanes, `f64` and the symbolic interval scalar over a parameter box, and a leaf of the box certifies where both lanes' records of decisions match and nothing is left open. The certificate then speaks of every member of the box. In some places the kernel picks between two candidates WITHOUT recording it (`k_stats::choose` on main), because each candidate is sound. A member may take the candidate that the box did not, and nothing says so. This PR states the condition that such a pick has to hold (`k_stats::Pick`'s docs), replaces `choose` by two doors (`respell`, for two spellings of one value, and `steer`, for a search's step), reads all 36 calls against the condition, and cures those that fail it.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by (its section 8 on drawn tests too).
- `crates/geom-core/src/k_stats.rs`: `Pick`, `respell`, `steer`, `steer_at`, `unlogged`, `prove`, `read_in_turn`. `docs/predicate-dimension-audit.md`: the rows F31 to F75 that the diff touches.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10884 --jq .body`, `gh api repos/evgunter/cad/issues/10884/comments`), and the rows under `work/` that it adds or changes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The condition is the right one, and is enough.** "Whatever is handed on is true of every member of the box, whichever candidate that member takes; and a conclusion about all the candidates is never drawn from the one kept." Find a pick that holds it and still lets a certificate cover a member that differs; or one that breaks it and does no harm, so that the rule is too strong.
2. **Every remaining call holds it.** This is the heart. Take each `respell` and `steer` and read what its caller hands on: is it a place, a name, an order or a "none" that a member could deny? Don't take the ledger's "Kind:" for it. The body says that only two of them were probed by forcing the other candidate: force the others where it is cheap (make the door answer the other side at a tie, or everywhere for a `steer`), and see which rows of geom-brep, geom and topo go red. A `steer` whose other side turns an answer, and not only a cost or a refusal, is a finding. Weigh above all: F39, F46, F49, F52, F60, F65 (its covered edge), F66, F68, F70, F72's `ApexAbove`, and F31's `run_from` and window.
3. **F53, the corners.** One question of all corners, on the least of their distances; then `corner_at` names one off the log. Is the name true of each member, where two corners lie within the zero of the point, and where the listing order differs? Can the `unreachable!` be reached (the least of several enclosures decided zero, while each corner's own reads clear; at the symbolic scalar, whose reading may meet an expression's enclosure)?
4. **F33, two conics that cross.** Is `across_other`'s order right for every pair (circle and ellipse, normals either way round, spans that hold one crossing only, a tangent pair, crossings found among the `known`)? Who else takes an order of meetings from the first conic's way round?
5. **F36: a hyperbola's window of any length is one span.** The curve is exact, but its parameter runs unevenly: the weight is cosh of half the window, so it grows without bound. Look for who pays: the mesh of such an edge (points, chord error, time), speed and curvature bounds that get loose or infinite, the feet found by search on it, `tangency_floor`, the pcurves fitted on it, an offset, a fillet that ends there. Compare with main at base-to-top ratios from 2 to 1000 and at cuts that pass very near the apex. Does anything that main built at `f64` fail or get worse now? Is the control point still finite and well conditioned?
6. **F72, the listed rays.** A box lists all that any member does. Is a ray that a member does not have harmless in what comes after (a count on the record, the marched occupants of the region, `placement`, the census of sections)? And are `ApexTurn`, `ApexRuling` and `ApexNappe`, now on the record, asked the same way in both lanes?
7. **F43: a bulge's turn on the record.** One verdict more for each bulge leg. Can a bulge refuse at `f64` that main took? Do two paths to one arc still give one record?
8. **F62.** The lesser from below and the greater from above: do `wall_beside`'s later readings take the two ends as a lower and an upper bound, as that supposes?
9. **`flagged_census` checks that door and row agree.** Can a pick get past it (a helper that forwards the row, a constant, a renamed import), and does its new list of what is no door hide one?
10. **The rows can go red** for what their docs say, and the drawn one keeps no floor on what was drawn.

**Weigh in the style lane:** Q1 (two doors with one body: do the two names earn their place, or does a reader still pick by hand what a type could say? `told`, `turn_of_bulge` and the other spellings of "a sign or a refusal"), Q2 (the condition is prose, and each ledger row argues it by hand: what of it could the code hold?), Q4 (who still speaks of `choose`, of "either is sound", or of a hyperbola's several spans), Q5.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, at most 2 build jobs when memory is short, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, the forced picks (claim 2), draws for claims 3 to 6 on this head and on the merge base, and mutants where a row looks weak. The author is running the suites; don't run them whole.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/picks` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
