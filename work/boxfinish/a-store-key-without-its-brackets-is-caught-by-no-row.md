---
id: a-store-key-without-its-brackets-is-caught-by-no-row
kind: issue
title: A store key without its brackets is caught by no row: both rows that name the mutant stay green on main and on PR 9656
status: open
opened: 2026-12-20
priority: P3
cost: M
refs: [9656]
---


Found by PR 9656's delta review and measured by its implementer lane.

**The mutant.** `editor-core` `eval/store.rs` `ReadSets::key` builds a
`StoreKey` whose `brackets` are empty, so a node's held result is
keyed without the brackets of the variables it reads. A leaf can then
be served a record that was built over another box.

**Who names it.** In `crates/editor-core/tests/a_drive_serves_a_node_result_once.rs`, two rows say the mutant reds them:
- `a_node_result_is_held_under_the_brackets_of_what_the_node_reads` (R2's bracket at `1e4·ε`);
- `every_held_entry_forced_into_a_duplicate_changes_nothing_a_reader_sees`.

**Measured (local, test profile, ε 1e-9), with the mutant applied:**

| tree | fixture in the forced-duplicates row | `a_node_result_is_held_…` | `every_held_entry_forced_…` |
|---|---|---|---|
| main `bd01af7b21` | R2's bracket (as on main) | green | green |
| PR 9656 head (after its fix pass) | the pad at `1e7·ε`, at 64 terms | green | green |

So the catch was lost on main, before PR 9656. On the PR's tree the
reviewer saw the same at both term budgets, with the touch's identity
on and off. PR 9656 corrects both "Mutant:" lines to say they do not see
it. No row in that file is red under the mutant.

**Not measured:** which merge lost the catch, and whether any other
file's row catches it. The sweep was this file's two naming rows.

**The test that says it is closed.** A row whose drive serves a node
across leaves that read it over different boxes goes red under the
empty-brackets mutant, and its "Mutant:" line names that mutant.

## Band (2026-12-24, tracker clean-up)

Moved from P2 to P3. This is a test that would miss a silent bug and not a known defect, and `work/README.md` puts tooling that prevents silent bugs at P3.
