# Brief: two one-home tails (BOXFINISH)

Read `docs/prompts/implementer-discipline.md` in full first; it binds this work.

Cut `boxfinish/one-home-tails` from `origin/main`. Fix both rows below in one PR against main, titled `boxfinish: one home for the certifying vector's predicate and for same_content's meaning`. Each row's file carries its finding and citations: read it, set it to `status: review` with `pr:` once the PR exists, and say what you did under a `## Done` heading. Tier: the orchestrator's read (mechanical). There is no review lane, so make the diff easy to read.

1. `work/boxfinish/the-failure-arms-guard-spells-the-certifying-vectors-predicate-a-second-time.md` (P4, E).
   - The drive's failure arm in `crates/editor-core/src/drive.rs` re-spells `certifying_vector`'s row predicate (which rows the vector keeps; it drops assertion rows).
   - Give it one home: the arm asks the vector, or both read one named function.
   - Keep `drive::tests::a_failed_assertion_with_a_turned_record_is_unsettled` green, and show it reds if the shared predicate is changed in only one reader. If that is no longer possible because there is now one reader, say so.
2. `work/boxfinish/same-content-means-by-value-on-a-curve-and-by-address-on-a-surface.md` (P3, E).
   - `NurbsCurve3::same_content` (`crates/geom/src/curves/nurbs.rs`) compares by value; `Surface::same_content_by` (`crates/geom/src/surfaces.rs`) compares by address; PR 9197 named the new surface by-value compares `same_values`.
   - Make one meaning per name across curves and surfaces. Prefer renaming the curve's by-value compare to `same_values` and updating its callers.
   - Do not change `Surface::same_content_by`'s address semantics: PR 7193's support compares and `copy_out`'s sharing depend on them. If its name should change too, say why and do it in the same PR.
   - Grep the workspace (including `demos/`, `tools/`, `benches/` and docs) for every caller and every doc mention.

Run `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `scripts/run-gates.sh`, `python3 scripts/work.py lint`, and the editor-core and geom fast test sets. Push, open the PR with `gh api` REST, wait for hosted CI, and send ONE message to the orchestrator: the head, the CI run and its result, and each row's disposition. Main's known reds (three 1e-12 sweep rows filed to GREEN, and fan-mev in the slow set) are not yours. No model names in commits or PR text.

Orchestrator: session_013QoYWYDafoXFXBkoDoWM5w (reply with send_message).
