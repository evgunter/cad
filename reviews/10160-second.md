(second review of PR 10160)

Head reviewed: `4479fb8565e`. Tests: branch `ux/review-outline-held-tests-2`, commit `b42054f3042`, one commit on that head: 8 rows in `editor-core/tests/review_outline_held_2.rs`. **4 are red at head, 4 green.**

**Verdict: two should-fix left, no MAJOR.** All my first findings are answered, and the analyses held.

## Findings

**1. should-fix, sure. An open chain that already crosses itself, or a closed loop beside it, is called unfinished.**
`profile::path::prefix::Short::of` asks whether the prefix draws, never whether what it drew is simple. `wrong_among` validates only the closed loops.
- `at(0,0) → (4,0) → (4,2) → (2,2) → (2,-2) → (-1,-2)`: the fourth side runs through the first, and no later step moves either. It is quiet, and says only "not closed yet … end the last step at Start (close)". Following that recourse gives "crossing between loop 0 segment 0 and loop 0 segment 3".
- A closed square with an open chain whose middle side runs through it: the same.
- This breaks the PR's claim that what is called *unfinished* has nothing wrong in it. `NodeErrorKind::is_unfinished` (`eval/mod.rs:3132`), `Short::is_unfinished`, the profile README and `pncad.pyi` all say it.
- A fix has to leave out what a later step can still move: the last side (a fillet trims it) and the first (a closing fillet does). If you prefer to say a crossing only at the close, that is a fair choice, but then those four texts must say so.
- Red: `an_open_chain_that_crosses_itself_is_not_quiet`, `an_open_chain_that_crosses_a_closed_loop_is_not_quiet`.

**2. should-fix, sure. `outline_held_random` hardly reaches a closed outline, and nothing notices.**
- `drawn`, a profile whose every loop closes, was 0, 1, 2, 2, 0 and 1 in six default runs of 192 states, and 11 of 1920 at effort 10. It is counted and never asserted, though the module says that the run "asserts that it reached each of these ends" (`:23`).
- The rare floors hold only at `runs >= 240` (`:670`), which is effort 10. No workflow sets the effort for editor-core (the only `CAD_FUZZ_EFFORT` is 8, for `interval-transcendentals`), so **they never run in CI**. In the default run `stranded` was 0 in four of the six.
- So your question 5: yes, what is left can fail, but only on `unfinished`, `out_of_order` and `shells`. A generator that stopped reaching geometry refusals, pen steps, `beside` or strands would pass CI. Steering part of the runs to close would let `drawn` be asked at effort 1.

**3. nit, sure. A write can add a read of a deleted variable, if the profile reads that variable elsewhere.**
`edit.rs` `deleted_reads` keeps a set of variables, not of places. A new corner reading the same deleted `w` lands. The function's doc and the PR body say an edit that adds such a read is refused. It does no harm to the document, which still saves and loads.
- Red: `a_second_read_of_a_deleted_variable_is_refused`.

**4. nit, sure. Such a profile still cannot be drawn on another frame.**
`SetDrawnOn` goes through `check_written_node`, which passes an empty set (`edit.rs:8047`), so it is refused for a read it does not touch. Main has the same check, so this is no regression; the body's "can still be written to" is wider than the code.
- Red: `a_profile_with_a_deleted_read_is_still_redrawn`.

**5. nit, likely. "Only `MultipleOuterLoops` is held back" has one gap.**
`SliverLoop` and the orientation escalation are decided in `canonicalize_loop` (`validate.rs:2750`), after `MultipleOuterLoops` returns. So two separate closed loops, one a sliver, beside an open one stay quiet about the sliver. A sliver needs coordinates past ε's reach (about 10⁶ m at ε = 1e-12), so I do not expect a person to meet it. By reading, not run.

## Your list

1. **One judgement: held; its meaning: broken** (1, 5). The profile, the path, a family and the preview all ask `Short`. Every other refusal kind reads one loop or a pair, so it does stand whatever the open loop becomes. **The reordering** changes one answer on a closed profile: one with both faults now says the deep nesting, where main said the outer loops. That is right, since adding a loop can cure several outer loops and never a depth (green row).
2. **The analyses: held.** With an outline unfinished at the nominal and wrong at part of the box, Monte Carlo's readings are the same bits and the drive's leaves the same count as without it (green row). The reverse, wrong at the nominal and unread, still refuses, as the filed row says. Range has the lane's own test, green. Stackup, product, checks and clearance: by reading, no other test of every node.
3. **Words: held** in evaluation: all go through `Order`. Geometry refusals left, as you accept.
4. **Doors: held**, but for 3 and 4. A block whose index was deleted is still written to, and what each write leaves loads and says the same. I found no edit refused that main accepted. An undo restores a whole state, and the lane reports that no paste exists.
5. See finding 2.
6. **The merge: nothing lost that I found.** The four conflicts take main's `row`, `combo` and `offers_line_ui` with the lane's words and reasons. No function that main added to the viewer since the previous merge is missing by name. The offers line under a profile's row is now always `shown`; it was conditional on an untouched draft, and there is no draft left.
7. **My first tests are green.** The lane moved my random row's reach into its own generator, which I accept with finding 2. It made the drive row stricter.

## What I ran

- 201 editor-core tests, my first ones among them (`outline_held*`, `door_step_order`, `a_path_node`, `edit_set_program`, `edit_step_segments`, `switch_slots`, `intent_s6_c_trace`, `m4_pr6_refusal`, `load_door*`): all pass. `outline_held_random` also at effort 10: passes.
- `-p profile --test all`: 781 pass, 1 fails: `raw_door_census::no_production_source_writes_a_vertex_table`. In my first look it failed the same way in this container at the old merge base. I did not rerun it on the new one.
- Not run: Python, the viewer, clippy, the rest of editor-core.

## Style

- **Q5**: the texts named in 1, 2 and 3 promise more than the code does. This is the class that matters.
- **Q3**: `owed` in the random test calls the same `read_loop` that evaluation does, so an error in `Short` itself cannot show there. `no_prefix_of_a_chain_that_replays_is_wrong` covers "wrong" from outside; nothing covers "unfinished" from outside. "An unfinished chain has some continuation that validates" would have found finding 1.

