REVIEW A — PR 8457 @ 653fe28eb39
VERDICT: APPROVE-WITH-FIXES. The door does what it says on every path I could exercise. The gate it adds is the shape main's census rule (PR 8965, scripts/gates/README.md "What a census compares the tree against", already in this PR's merge base) retires.

## MAJOR
M-1 (DEMONSTRATED, sure) scripts/gates/reader-door-catches.{sh,counts}: the gate is a checked-in table that copies the tree.
- What it is: 290 lines of per-site pins (shape, file, fn, count) plus per-file `logged` counts. Its own text says it goes "red when a count rises, and when one falls until it is lowered here".
- What the README rule (Ev, 2026-12-11) says: a hazard site carries its decision at the site (clippy expect, or a `// <census>: <class> — <why>` marker); a debt list is counted against the merge base, and "a fall edits nothing"; no table.
- Demonstrated: removing one counted catch reds the gate. I changed geom-core/src/running.rs:270 from `.is_ok_and(..)` to `?`, which is a fix, and got "logged running.rs: 0 in the tree, 1 registered".
- The PR's own history shows the cost the rule names: b0ee853142 re-takes 17 lines after one merge of main (ladder 55→56, detached 54→57, logged 332→349), none of them this unit's.
- The body's merge section reports the re-take but never measures the gate against the rule.
- Owed before merge: restate the gate in the README's terms (markers for the pinned shapes, a merge-base delta for `logged`), or put an [ev] question if the author holds that this census is an exception.

## MINOR
m-1 (DEMONSTRATED, sure) The census has blind spots missing from its "cannot see" list.
- Planted in topo/src/held.rs, each stays green: `if let Err(_) = check_unlogged(..) {..}`; `check_unlogged(..).map_err(|_| ()).unwrap_or(..)`; `check_unlogged(..).map(|s| s).unwrap_or(..)`; `Result::ok(check_unlogged(..)).unwrap_or(..)`.
- A closure `(|| check_unlogged(..))().unwrap_or(..)` also stays green; that one is the disclosed "handed to a helper" case.
- Control: `.ok().unwrap_or(..)` reds.
- Cause: COMBINATOR does not take a `.map`/`.map_err` before the catch, and the `before` pattern matches `let Ok` but not `let Err`.
- In the tree: two sites of the `if let Err(_) = <door>(` shape (geom-brep props/curved.rs:5739, :6821). Each still returns `Err(miss)`, so neither is a catch that goes on. No other shape has a site.

m-2 (BY-INSPECTION, sure) The body's census numbers don't match the register for `cast`.
- Body: "cast (4): aimed_ray ×2 … missed_side …". Register: `aimed_ray 3`, `missed_side 2` (6 catches on 3 lines).
- These do match: unlogged 4, unanswered 5, ladder 56, detached 57, logged 349.
- The post-merge movement is all main's: every file whose line moved between 11930ab50f and b0ee853142 is one main changed between the two bases (17 of 17).

m-3 (BY-INSPECTION, sure) Stale premises in k_stats.rs, and a silent deviation.
- `Role::Check`'s doc (:309) still gives "the side reader's rays" as its example of a check.
- `answered`'s doc (:415) says "its rays are checks".
- But the rays and the volume no longer run in `checking`: an attempt runs in the caller's role.
- No decision moves (the attempt's frame is dropped). The test-only revalue recorder (sym/revalue.rs:115) now labels those decisions Choice.
- Silent: the removal of `checking` is not among the disclosed deviations.

m-4 (BY-INSPECTION, likely) Condition 2 is held by convention, not by the signature. `read_in_turn`'s signature admits three carriers out of an attempt that the doc never mentions:
- `R`, which a caller can fill with a sign and read back off `Unanswered`.
- `F`, an `Err` that can carry what the attempt read; only its escalations are recorded.
- `FnMut` captures plus the lazy iterator, which let an attempt steer which attempts run. The side reader uses this one: its `pair_kept` Cell, set by an abandoned attempt, filters the volume out of the iterator. That use is benign (main refused there too).
- The unit asked that "its signature is the two conditions"; the doc asserts "returns the recorded answer and nothing else" of an API that admits all three.
- The census matches `Unanswered`/`SideUnread` by name, so it does not see `.into_attempts()`.

m-5 (BY-INSPECTION, sure) "The reader refuses, the same at every member" (body; `Unanswered::Unread` doc) is false for `AttemptEnd::Unsettled`, whose own doc says "a narrower box may settle it".
- When every ending is Unread or Unsettled, nothing is recorded and the driver gets no cue.
- It is sound (a refusal certifies nothing), but the stated property is wrong.
- The volume's `Refusal::InBand` maps to this case.

m-6 (DEMONSTRATED, sure) Two door paths had no row.
- `par_map` carrying ATTEMPTS into its jobs: mutant MA (par_map without `with_attempts`) leaves all ten author rows green.
- The fault path: mutant MD (the faulting attempt's escalations dropped) leaves all ten green.
- I pushed a row for each.

m-7 (BY-INSPECTION, likely; claim 10) The spec's editor-level member-rebuild row "over certified leaves whose answering attempt differs from the witness's" is not delivered.
- `members_of_every_certified_leaf_build_the_witness_part` has no such leaf on its document, so its premise excludes the failing mode.
- The topo row that replaces it reads members' sides, not their rebuilt part.
- Disclosed, but no work row schedules it.

## NOTE
n-1 (DEMONSTRATED) My f64 differential (claim 6): no difference.
- I dumped every `side_at_infinity` result (variant, side, aimed, set-aside count, refusal text, scalar) per test, merge base 6de718b296 against head, over the topo ci set.
- 840 shared tests, 21,072 reads (20,766 f64, 248 Interval, 42 Dual, 16 Sym): identical multisets in every test.
- Head geom-core + topo, ci profile: 6413/6413. Merge-base topo: 5021/5021.
- The editor-core differential is the author's, not re-run.

n-2 (DEMONSTRATED) The tilted cut on head (certified / splits): ±0.025 4/3, ±0.05 8/7, ±0.1 16/15. No leaf refused at any width; the two rows pass.

M1 separation (DEMONSTRATED): it was the door's rule, not main's ball-centre rays.
- I applied M1 to the FINAL door at the pre-merge head 11930ab50f, which predates main's rays.
- Both tilted-cut rows stay green, and M1 was live (topo `an_unanswered_side_reading_…` went red).
- So the earlier red came from the first cut's rule (overruling an answer over an escalation).
- Caveat: my M1 splices a copy of each attempt's record onto the caller's frame, so it may differ from the author's spelling.
- M1 on head itself is the author's measurement; I did not re-run it.

n-3 (BY-INSPECTION; claim 8) The volume fallback is reached exactly where main's ladder returned `Passed`: no ray answered and no ray kept a pair (`pair_kept` ⇔ `Climb::Undecided`). The final rule makes it reachable nowhere main did not. I did not build the wrong-sense cavity.

n-4 (BY-INSPECTION; claim 2) No caller computes a sign from the reports.
- props maps them to `RayInBand`/`Corner`/the volume refusal; validate reads check-7 findings.
- `missed_side` ranks set-asides into a RayFault, which `ray_walk` (registered) reads past.
- `MissedRead` re-serves only an unanswered result, never an answer.

n-5 (BY-INSPECTION; claim 5) Plain `unlogged` scopes: F31 ×3, F41 ×2, F43, F47, F48.
- F41 turns an undecided reading into a refusal, F43 returns `AxisUnsigned`, and F48 runs only at a non-enclosure scalar. None decides a member's answer silently.
- A `check_unlogged` nested inside a `choose`/`unlogged` scope within an attempt forwards into that scope's bracket and is dropped. That is consistent with the design, but undocumented.

n-6 CI at 653fe28eb3.
- Green: lint (fmt, clippy, gates, rustdoc), kernel and app (each with its default-eps and eps 1e-6/1e-12 steps), the slow set.
- `closure tests` is red on pncad `the_north_star_audit_has_a_row_for_every_tour_stop`. That is main-red (work/green/main-red-closure-yml-is-red-after-pr-9028-merged.md); the diff touches no pncad.
- Skipped by the change filter: interval, demos, python, viewer-app, sym.

n-7 PR 8455's pocketed tilted cut: not run. I did not find the document's definition cheaply.

## Spec deviations
Reported:
- (B) for ruling 1: an improvement, and n-1 confirms it moves no f64 result.
- Forwarding narrowed to `check_unlogged`: an improvement.
- The rerouted-member row moved to topo: owes a schedule (m-7).
- `face_geos` in `checking`: matches main's scope for the charts. Fine.

Silent:
- The role change for the rays and the volume (m-3).
- The census form against main's census rule (M-1).

## Rubric
- idiom/structure 3: the door is compact and right; the Cell/`unreachable!` plumbing and a 290-line register are not.
- test quality 4: the ten door rows kill M1, MB, MC and ME; two paths had none (m-6).
- doc/comment honesty 3: the census numbers, "same at every member" and two stale Check premises are wrong.

## Style
Questions exercised: Q1–Q7. Q8 partially: side_reader.rs read end to end; k_stats.rs around every touched region.
- S1 (Q1, sure) side_reader.rs `cast_aims` (test/test-support) is a second copy of `side_at_infinity`'s attempt loop. The two can drift, and the probes report the copy's route.
- S2 (Q1, likely) `door_watch` restates `margin_watch`'s Watch/Carried/current/carried plumbing, and par_map carries both by hand.
- S3 (Q1, likely) Four hand mappings of "what a refusal is to the door": `SetAsideWhy::ending`, and `VolumeRefusal` for PointInSolidError, ShellClassifyError and check 7's Option (validate.rs), plus test impls for `&str` and `()`. Sweep any refusal type carrying an `Indeterminate`.
- S4 (Q2, sure) `check_unlogged` inlines `unlogged`'s body (two spellings of the ledger-row obligation). There is a stray trailing `///` on `unlogged`'s doc (k_stats.rs:1036).
- S5 (Q7, sure) `side_at_infinity` keeps `volume` in a `Cell<Option<_>>` with two `unreachable!`s, holding by convention what an `Attempt::Volume(volume)` item would hold by type. `pair_kept` is the m-4 side channel.
- S6 (Q3, sure) `a_side_read_on_another_aim_is_every_members_side` is guarded only at its fixture's poses and stays green under M1 (measured, pre-merge) and M5 (the author's).
- S7 (Q5, likely) In `read_in_turn`, `first.terminal_sliver && terminal`: the `first.terminal_sliver` is redundant, since `terminal` already includes it.
- S8 (Q6, sure) "Not triaged past that: the 277/165 are a lexical count" is a measurement with no guard or schedule at the claim site.

## Executed
- geom-core + topo, ci profile (opt 1, line tables), at head; merge-base topo; the dump differential.
- Mutants on the door rows plus my two:
  - M1: 7 red
  - MA: red only on my par_map row
  - MB (an escalation minted per attempt): 4 red
  - MC (terminal if ANY ending is): 1 red
  - MD: red only on my fault row
  - ME (an abandoned attempt's verdicts kept): 3 red
- The editor-core tilted rows plus a ±0.1 probe; M1 on the pre-merge final door.
- The gate (OK) and its --selftest (OK); 5 planted blind shapes; 1 planted removal.
- CI's steps read.

## Rows pushed (on review branch A)
- geom-core `the_reader_door_review::an_unlogged_reading_in_a_parallel_job_inside_an_attempt_is_the_attempts`: red under MA (and M1).
- geom-core `the_reader_door_review::a_faulting_attempt_leaves_its_escalations_and_nothing_else`: red under MD (and M1, MB, ME).

Holding for a delta read.
