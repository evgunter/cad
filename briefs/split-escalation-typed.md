# Lane: split-escalation-typed — a split side whose census escalates in band refuses as an escalation, not ResultNotAtRest

Read first:
- `CLAUDE.md`
- `docs/prompts/implementer-discipline.md`
- `briefs/common.md`
- the row `work/heldrecords/a-split-side-whose-census-escalates-in-band-refuses-as-not-at-rest.md`
- the 2026-12-07 log entry on PR 8699 (`heldrecords/split-3prime-gate`), with its premise correction: the split's finish already runs `AtRestPolicy::finish` → `AtRestBody::validate`, which is tier 3 plus `census::confirm_only` over the side's records. The census *search* at the split's door is not on.

**Task**:
1. Establish where, today, a census reading inside the band at the split's finish surfaces as `SplitFinishError::ResultNotAtRest` (or any non-escalation kernel error) rather than as the split's escalated refusal. Look at `confirm_only`'s escalations and at whatever `AtRestBody::validate` folds. Run the row's four tests at their ε and quote what each refuses with today:
   - `a_vertex_on_a_grazing_plane::the_split_reads_a_grazing_vertex_against_its_section`
   - `section_end_poses::along_the_miss_…`
   - `a_rigid_turn_keeps_a_slivers_volume`
   - `split_seam_vanishing_tilt`
2. Map every census escalation (in-band reading: `CensusEscalated`, `Indeterminate`, and the predicates' `Escalated`) to the split's typed escalated refusal. Carry the decision, the predicate and the margin, never a fold into ResultNotAtRest. Do this at the one place the split's finish maps census and validate outcomes. If the Boolean's finish has the same fold, apply the same mapping through one shared helper, not a copy.
3. Pin it. Each test that reaches an in-band census reading asserts the typed escalation (decision, predicate, margin within band). Any that build today stay building. If none of the four reaches an escalation today (because the search is off), build a pin that does reach one through `confirm_only`, or say so and keep the mapping, with a unit row on the mapping function.

Rules:
- Every escalation keeps its typed reason.
- A genuine kernel invariant still refuses as one.
- Do not turn on the census search; the gate-flip row owns that.

Branch `heldrecords/split-escalation-typed` off main. Run a hosted per-test diff (probe.yml, ci profile plus the slow set) over topo, sweep and editor-core at default ε and 1e-12. Nothing may go from built to refused.

Open a non-draft PR. The state-sync is the last commit: close the row if the mapping is in, and append a line to log.md. Wait for `gate ok` to be green, then report the head and whether this touched kernel code beyond the error mapping to `session_01BJC3B4hMz7j6aCEF4MEnj2` by `mcp__claude-code-remote__send_message`, and stop.

Review tier: the orchestrator's read if it is only the mapping plus pins; a single FULL review (Opus) otherwise.

- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Scratch refs go to `heldrecords/split-escalation-typed-*`.
- No model names. No email or personal identifier anywhere.
