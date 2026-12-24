# Review: opening a document takes as long as the document is large (`ux/opening-in-step`)

Read `briefs/review-common.md` first, then the lane's brief `briefs/opening-in-step.md`. The PR and its head are in your prompt.

**What it is for.** A document of 400 patterns took half a minute to open where one of 100 took a small part of that: several stages did, for each node or each member, a pass over the whole document or over the whole body put together so far. Here each such pass is made once, and an open grows in step with the document. **No result, name, record, count or refusal may change.**

**Where to look.** In `topo`: `surgery.rs`, `finish.rs` and `boolean/combine.rs` (bodies put together with one sweep at the end, `Assembling`), `solid_contain.rs`, `side_reader.rs` and `census.rs` (which edges a ray is tried against). In `editor-core`: `shared_map.rs` (a map whose copies share), `expr.rs` (`VarEnv` over it), `repetition.rs` and `eval/mod.rs` (`definitions_reaching`, `bind_member`), `eval/ports.rs`, and the tests in `kept.rs` and `viewer/tests/open_steps.rs`.

## Claims to try to break

Beside the ones in the PR's body. Say of each: held or broken, and how you tried.

1. **A ray meets what it met.** Trying only the edges of the faces that it crosses, in the order they are tried now, gives the same verdict, the same refusal and the same recorded decisions as trying them all. Try a ray that grazes an edge or a vertex whose faces it does not cross, one in a face's plane, a body with several shells and a void, faces that share an edge at a tangent, and all of it at the interval scalar, where a crossing can be undecided. Look for the decision that main records and this does not: a golden that still passes proves only its own scenes.
2. **Nothing leaned on the sweep after each arrival.** Between two arrivals the body put together so far is unswept. Find every reader that is handed it, or a piece of it, before `close`: the graft of the next arrival, the names, the bridges, a refusal on the way out. Can an `Assembling` be dropped or read without being closed, and does the type stop it?
3. **A member binds what it bound**, in the same order, with the same refusals: indices nested two and three deep, an index whose count reads an outer index, a definition that reaches an index only through a yield or an output, one that refuses at one member and not at the next, a turn, and a value bound over by a preview or an axis.
4. **A shared map is a map.** Order, equality, a key bound twice, one removed and bound again, an iterator over a map whose base is shared, and a copy of a copy of a copy: what a long chain costs to read, and to drop. `same_by` says two maps are alike only when they are. What does the evaluator do now that `VarEnv`'s equality is this map's?
5. **It is in step.** Time an open at 100, 200 and 400 yourself, for a shape that the PR does not time (nested patterns, a chain of booleans over a pattern, many parts, many variables that read each other), and say which stage is still a square. One that remains is a finding for a row, and no defect of the PR.
6. **Nothing small got slower.** One block; ten; the corpus's documents.

## What I would like your judgement on

- Whether a persistent map from a crate that the workspace has, or an `Arc` of the outer environment with a small map over it, would do what `shared_map.rs` does with less.
- Whether making `VarEnv`'s fields private is worth the churn in tests, or whether the map could have been told from outside in another way.
- Whether each counting row would really go red for the pass that it is there to catch, put back in.
