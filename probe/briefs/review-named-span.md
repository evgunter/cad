# Review: named-span (PR 9196)

This is a single FULL review: claims to falsify, plus the style lane. **First read `docs/prompts/reviewer-style-lane.md` in full.**

**The unit.** It closes `work/boxfinish/a-named-span-of-width-at-the-pair-binds-with-no-session-installed.md`. Read that row, then the PR body (`gh api repos/evgunter/cad/pulls/9196 --jq .body`).
- **The defect.** `Sym<T>`'s named axis doors (`AxisScalar for Sym<T>`, `axis_of`, `axis_of_in` in `crates/editor-core/src/analysis.rs`) bound a span of width with no symbolic session installed. `evaluate::<Sym<Interval>>` over a box of width then decided exactly what plain `Interval` decided, a state ERROR-DESIGN E1 and E6 say no leaf is certified in. PR 8496 had already made plain `Interval`'s door refuse a span of width.
- **The fix.** At the pair, a span of width binds only inside a session. Outside one, the door refuses with `AxisRefusal{Unrepresentable, NeedsSession}`, surfacing as `ParamBoxError::AxisNeedsSession`. A zero-width span still binds anywhere. Five rows that bound a width with no session now bind in one. The instrument row was deleted on a mutant. `half_width` was widened from ε/64 to ±1 cm.

**Head:** `636c642803` on `boxfinish/named-span`. Check it out with `git fetch origin boxfinish/named-span && git checkout 636c642803`, and review it against its merge base with `origin/main`.

## Claims to falsify

1. **No span of width binds at the pair outside a session, by any route.**
   - Try every entry the evaluation service exposes: the named doors, `var_env_over`, the parameter-box path, a definition's enclosure, the driver, and pncad-py.
   - Try a session that was installed and has ENDED: a value or binding made inside `with_session` and read or re-bound after it.
   - Try a nested session, and a session installed on another thread (rayon).
   - The PR names two blind spots of its own sweep (a `Sym` minted from a wide value through an unnamed path; a value built in a session and read after it). Try both.
2. **Zero width still binds everywhere, and nothing else moved.** A zero-width span binds with or without a session, and a point-scalar document evaluates as on base. Find a document whose evaluation at `f64`, plain `Interval` at zero width, or `Sym` inside a session differs between base and head.
3. **The refusal is typed and reaches the user.**
   - `AxisRefusal{Unrepresentable, NeedsSession}` and `ParamBoxError::AxisNeedsSession` must each reach a public error a caller can match.
   - In pncad-py, `axis_needs_session` must be tagged and its census row present.
   - `refusal_concision_chains` must cover the variant.
   - Find a path where the refusal is swallowed, re-labelled, or becomes a panic.
4. **The re-cut rows still test what they named.** For each of the five rows moved into a session (m10_6's `a_gap_redefined…`, `every_replay_of_one_document_has_one_key_per_node`, `the_parameter_door_widens_exactly_the_declared_axes`, `the_point_scalar_door_refuses_by_bits_not_by_value`, `a_defined_variable_carries_its_inputs_enclosure`), say whether its property survived the move or was weakened. Check in particular the no-session leg of `every_replay…`, now at the box's nominal: does it still compare what the row says it compares?
5. **The deleted instrument row is covered.** The lane deleted the zero-width rules-off reference after a "every rung live at zero budget" mutant left it green. The over-width property is now carried by `m10_3`'s `the_pair_with_its_rules_off_decides_every_decision_numerically` (red under the mutant), and the renamed `a_zero_budget_is_the_rules_off_baseline.rs` keeps one row.
   - Re-run the mutant, or a sharper single-rule one, and say which rows red.
   - Say whether anything the deleted row could catch is now caught by nothing.
6. **`half_width` ±1 cm is honest.** The lane says the file's four rows hold to ±0.54 m and fail from ±2.1 m, where the slab's depth can reach zero, and that the old ε/64 existed only for the no-session replay. Check that the widened rows still assert something that a narrower width would make vacuous, and that no row now passes only because of the width.
7. **New rows can fail.** `the_pairs_named_door_binds_a_span_of_width_only_in_a_session`, `the_pairs_scoped_named_door_binds_…` and `a_box_of_width_at_the_pair_with_no_session_refuses_on_every_node` (slow set). Mutate the guard (drop the session check, or check it only in one door) and say which rows red.
8. **The filed latent row is accurate.** `work/boxfinish/the-kernels-symbol-constructor-binds-a-span-of-width-with-no-session.md` says `geom_core::Sym::param_over` and `Sym::param` with a wide `T` drop the bracket outside a session, with about thirty kernel test files and three editor-core rows as callers. Check its claims, its band (P3, latent) and whether any shipped path reaches it.
9. **Deviation:** the "no spelling" state, where a span of width is unrepresentable rather than refused, is not built, because it needs a session handle threaded through evaluate. Say whether that is a deviation that owes a scheduled followup, and whether one exists.
10. **The hosted run on the head**, read at the step level (the jobs API's step conclusions). Run 49148118643. Note that `test (kernel)` was not scheduled: say whether the diff justifies that.

## Rules

- **Verdict** on the ladder: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- **Findings** are MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION, plus a `## Style` section with sure / likely / unsure.
- **Rubric:** rate 1–5, with one line each, for idiom/structure, test quality and doc/comment honesty.
- **Length:** ≤150 lines.
- **Rows:** a row worth keeping is pushed to `boxfinish/review-named-span`, with a doc line saying what it pins and which mutant reds it.
- **Working space:** a private `CARGO_TARGET_DIR` outside the checkout, and a private scratch directory; never the session scratchpad.
- **Long jobs:** launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end a turn with a build, a test or a wait still running.
- **Reporting:** send one line with your time estimate within ten minutes, then ONE report. Both go through the `send_message` tool of the claude-code-remote MCP server, to session_id `session_013QoYWYDafoXFXBkoDoWM5w`. Load the tool with ToolSearch if it is not listed.
- **GitHub** is `gh api` REST only, for reading.
- **Commits:** no Co-Authored-By trailer, no model names, no email addresses or personal identifiers anywhere.
