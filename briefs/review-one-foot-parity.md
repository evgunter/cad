# Review: PR 9322 (`heldrecords/one-foot-parity`), frozen head `e16b34dcb5`, base `main` — single FULL review

Read first:
- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md` IN FULL
- the row it closes, `work/heldrecords/the-one-foot-bracket-is-proved-at-the-replay-alone-so-cut-cylinders-vectors-part.md`, and the residue row it files; also the PR body
- `k_stats`'s contracts for `unlogged`, `unlogged_but_escalations` and `splice_superseded`
- the precedent ledger rows F48 and F54 in `docs/predicate-dimension-audit.md`, and F54's review history: PR 8751's MAJOR-1 was a dropped escalation the subdivision driver needed
- `crates/geom/src/curves/one_foot.rs` whole. It is SCALAR's file; read #9203's diff, `scalar/one-foot-on-a-carrier`, to see what it introduced

Review `git diff origin/main...e16b34dcb5`.

**What it claims:**
- **Cause.** Since #9203, `one_foot::search` proves its bracket only at a scalar whose comparisons are proofs (`proved`), so the Interval replay logs `curve_foot_bracket` and `curve_foot_held_end` rows the f64 witness cannot have. The vectors on `cut_cylinder` part.
- **Fix.** It reads the whole search's route under `k_stats::unlogged_but_escalations` (new ledger row F55, or the next free number). The f64 lane takes `posed`, the proving lanes take `proved`, and the admission (`curve_foot_on`) is the one decision both lanes take.
- **Escalations.** They are forwarded only on `Unproved`/`Farthest`. On `Root`/`End` every kept record is a decided Ok, and the refinement's `falls` belongs to an abandoned re-bracket.
- **Residue.** After the fix, `cut_cylinder` still parts on a 4-verdict mirrored block (`curve_face_end_run_at` / `curve_pair_span_end_side`, row 2, ~3180) reached through `region::walk` → … → `curve_face::cross`. It is filed as its own P1 row. The parity pin stays red, held by that row.

**Claims to falsify:**
1. **Is the whole search the right scope?**
   - Does unlogging all of `search` hide a decision that both lanes take alike and that should stay on the log, for example a verdict that is lane-independent but routed through `posed`/`proved`?
   - Is `curve_foot_on`, the admission, really the only shared decision, and does it stay logged?
   - Read `search`'s callers and say what the scope moves for each.
2. **Escalations: the MAJOR to look for.**
   - On `Root`/`End` outcomes, can an escalation the scope drops be a live cue the subdivision driver (`drive::classify_replay`) needs to bisect or read a sliver? Look for a `Root`/`End` that rests on a defaulted undecided comparison.
   - On `Unproved`/`Farthest`, check the forwarding happens and reaches the log, and state what the driver does with it.
   - Demonstrate where you can, with a mutant or a probe.
3. **The ledger row.** Does F55 argue its escalations per site, as `splice_superseded`'s doc requires and as NOTE-A of PR 8751's delta review asked? Or does it lean on a blanket rule? Check the number is free on main.
4. **Pins.** Revert the scope and see its unit row go red. Check the row tests both arms: dropped on decide, forwarded on refuse.
5. **The residue's diagnosis.** Is it really independent of the one-foot change? Try to reproduce the mirrored block. Check whether the different candidate foot (1e-14 apart) can order the region walk's legs or queries. If the residue is caused by the foot the search returns, F55's scope is incomplete: MAJOR.
6. **Evidence.** Check the hosted measurement's claims (no built→refused, the vector movers named) at the default ε and 1e-12 on one crate at least. Report movers.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-one-foot-parity-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, as plain text with no shell substitutions, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
