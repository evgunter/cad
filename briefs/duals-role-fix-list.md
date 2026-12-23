# PR 9907: the fix list, from its review

The review is `review/PR-9907/report.md` at `a00fc74e1c` (`oneround/review-duals-role-ef91b1c4`), on the frozen head `d543dca37d`. Read it in full. APPROVE-WITH-FIXES: no MAJOR, and 0 of 10,762 compared readings differ between base and head. Numbers below are the report's.

**3 and S1, taken together, by asking one question instead of tying two.** The panic is reached where `quad_lane()` is `None`; the walk avoids it where `reads_roles_at_base()` is true. Delete `reads_roles_at_base`, and let `members_at_base` ask what `Round::certify` asks (`volume_sign::<T>()` is `AtBase`). Then no scalar can have one answer without the other. What is left to tie is that a scalar with no lane answers `roles_at_base` with `Some`: turn `a_scalar_reads_at_its_base_exactly_where_its_base_answers` into that row, over the seven scalars of the report's row A. Do not add row A itself.

**S2, taken if it comes out simpler.** `deciding_walk` as one match on `volume_sign::<T>()`, its lane in hand, without the `unreachable!`. If it does not read better, leave it and say so.

**4, 5, taken:** rows B and C of the report. Row C lives where it needs no widened visibility. **Row D** too, if it costs under 0.25 s; else leave it out.

**1, 2, 6, 12, S4, S5, S6, taken as one sweep, not as instances.** Read for what is no longer true, in whatever words: a role read off the walk's own sums or a bound; `V/A` or a lever metering a sign; "names" for one name. Over `props.rs`, `validate.rs`, `solid_contain.rs`, `boolean/shell_witness.rs`, `loop_winding.rs`, `predicate-dimension-audit.md` and the Python census. The body's sweep section says what the second pattern was. In the audit, a dated passage that records what was decided then may stand; say which.

**8, taken.** Measure the two figures again with the defect planted as you mean it, or drop them.

**7, taken.** The open rows and plan lines that cite what is deleted: HONEJOIN's plan and charter, this track's dual-predicate row, ONECOPY's census row, BOXFINISH's anchor row. Correct the citation only; decide nothing for the owning program.

**9, taken.** One sentence in the body: PR 9501's text calls its diff the ratified text, its diff holds the reworded clause, and the rule in the clause is the section's opening, which stays.

**10 and S9, into the filed bracket item:** nothing reads `lever` or `ends()` any more, and half of `role_unread_rows` goes with the arm. Not in this PR.

**S3, taken as one line of comment** where the two names are minted: they are recorded names, kept so that a baseline can be compared across this change. **S7, taken:** a NaN volume must fail the two slid-record rows. **S8, taken as one sentence:** which of the bodies can feel the defect. **S10, taken.**

**No change:** 11 (older than this PR, a width and not an answer) and 13 (NEARPOINT's).

**Runs, on the head you push, listed in the body:** topo's fast set at the default ε, the edited rows at 1e-6 and 1e-12, the slow rows of the files you edit, clippy over the workspace and `pncad-py`, fmt, `run-gates.sh`, the Python census row, `work.py lint`. Deleting a trait method can break an impl in another crate: check the whole workspace, `demos/tour` and `demos/wild`. Merge main only if the PR conflicts.

Report any mutant that survives your new rows. Push once and send me the head and at most 25 lines. I read the delta myself; the reviewer is not asked again unless something beyond this list changes.
