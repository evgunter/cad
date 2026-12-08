# Review: PR 8751 (`heldrecords/census-log`), frozen head `87caa6f76`, base `main` — single FULL review

Read first:
- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md` IN FULL
- the lane's brief, `briefs/census-log.md`, on `origin/heldrecords/briefs`
- the row it closes, plus the PR body
- `k_stats`'s contracts for `checking` and `unlogged`, and the F48 ledger row (the precedent cited)

Review `git diff origin/main...87caa6f76`.

**What it claims:**
- **Diagnoses.** The cause was role, not words. `census::confirm_only` ran outside `k_stats::checking`, so its decisions logged as choices. Both gate confirms now run as checks: `validate`, and `validate_assembled`'s confirm of carried records. `record_at_rest` stays a choice.
- **Parity.** Option (b), scoped to `curve_pair::meet`, holds the meet's route off the log (`meet_unlogged`, new ledger row F49) at the census's three meet sites. It is settled by `unlogged`'s contract and the F48 precedent. Every `pm_census_*` count is equal at the witness and the replay.
- **Words.** Every `pm_census_*` on a logged door has words. The pin was moved to an integration test, to stay clear of `engine-leaves`.
- **Movers.** On main, unflipped: none. Under the flip: 10/45 → 3/48 red, and the 3 left are the gate row's in-band curved class.
- **Gate red.** It is the open GREEN square-wall fuzzer, with a fresh seed each run.

**Claims to falsify:**
1. **Checks vs choices.** Moving the confirm under `checking` changes what the editor reads as turns. Check this is honest per `k_stats`' doc: is a confirm of a record a check, not a choice, in every caller? Is there any caller where the confirm's decision IS what the op chose, so that hiding it as a check would hide a real turn from the editor? Check `record_at_rest` stays a choice, and why.
2. **(b) is settled, not a fork.** Read `k_stats::unlogged`'s contract and F48 yourself.
   - Does "rows in one lane's vector that the other lane cannot have" cover the meet's route here: a scalar-dependent route through `pose::Polish::closest` → `Side::held`?
   - Is unlogging the meet's whole route too wide? Would it also hide decisions that are scalar-independent and should be logged, for example the meet's final verdict as opposed to its route?
   - If you think (a) was required, or that this is a design question for Ev, say so plainly with the evidence.
3. **F49 scope.** The three meet sites: are there other census call paths into `meet` that still log, and part the lanes under the flip? Check the P2 row `cpair/…route-decisions-differ…` covers the non-census callers honestly.
4. **Pins.** Revert each fix and see its pin go red: the checks scope, `meet_unlogged`, and the words. The lane says a pure parity pin passed under the `meet_unlogged` mutant. Is the pin it chose a true guard, or a proxy?
5. **Gate red.** Confirm the failing test is the GREEN row's random-seed fuzzer and unrelated to this diff. Replay the gate's two seeds on base.
6. **Evidence.** Run sweep under the flip for the curved-census modules, or at least on main unflipped at default and 1e-12, base vs head. The lane ran no sweep. Report movers.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-census-log-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
