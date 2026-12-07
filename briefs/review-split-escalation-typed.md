# Review: PR 8726 (`heldrecords/split-escalation-typed`), frozen head `c0dc50a7ff`, base `main` — single FULL review

Read first:
- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md` IN FULL
- the lane's brief, `briefs/split-escalation-typed.md`, on `origin/heldrecords/briefs`
- the row it closes, `a-split-side-whose-census-escalates-in-band-refuses-as-not-at-rest`, the P2 row it files, and the PR body

Review `git diff origin/main...c0dc50a7ff`.

**What it claims:**
- A single reading, `NotFinished::census_escalation`, returns Some only when every finding is an in-band reading with a margin. The finding kinds map as follows:
  - `CensusEscalated` → Touch;
  - Contact Escalated → FacesTouch;
  - ChartRegion Escalated → RegionsOverlap;
  - Contain Escalated → Containment.
- Where it returns Some, the split refuses as `SplitFinishError::ResultEscalated`, and the Boolean refuses as `BooleanDecision::Census(..)`, with its class moving from Aborts to `Margin(diag)`.
- New public `topo::CensusDecision` and `topo::CensusEscalation`.
- No search, carry or gate logic changed.
- Movers:
  - one sweep helper re-pinned from the ResultInvalid fold to `Escalated{Census(Touch)}`;
  - one topo refused→built mover, the known fuzz flake;
  - otherwise none.

**Claims to falsify:**
1. **"Every finding in band, else fault."** If a finding without a margin, a tier-3 escalation, or a real fault sits beside an in-band reading, does the refusal stay ResultNotAtRest or ResultInvalid? Show it with a unit row for each case. Check that "carries the first" is deterministic and honest. Where several escalations of different decisions coexist, does naming only the first mislead the lever?
2. **All fold sites are covered.** The lane lists:
   - split: the sort's `Fed::NotFinished` and `AtRestPolicy::finish`;
   - Boolean: the ops.rs sort, the ops.rs result gate, the nary.rs member finish, and material.rs.

   Grep for every other place in the split and the Boolean where a confirm_only or validate refusal becomes NotAtRest or Invalid, and say whether any was missed. The P2 row covers other doors; check that it lists them accurately.
3. **The Aborts → Margin move.** Check every consumer of the Boolean's refusal class: offer rows, refusal_routes, editor-core, and pncad-py if exposed. Does each treat the new arm right? Is a lever offered that the user cannot actually pull, for example a tolerance lever on a census that would not decide at any ε? Is the class change honest per the Escalated convention?
4. **The public API surface.** `CensusDecision` / `CensusEscalation` are public. Is that needed? Do they follow the crate's naming and visibility discipline (engine-leaves)? Is there a pncad-py or stub obligation?
5. **The pins.** Each new pin goes red when the mapping is reverted. Revert locally and show it.
6. **Evidence.** The lane did not re-probe after e23746483 and a526183fc. Re-run the topo and sweep diff for the modules those commits touched, base vs head, and report built→refused.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-split-escalation-typed-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
