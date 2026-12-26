---
id: a-readme-edit-marks-every-test-file-that-spells-readme-md-as-edited
kind: issue
title: check-fast-set-times reads a README edit anywhere as an edit of every test file whose string literals spell README.md
status: closed
opened: 2026-12-05
closed: 2026-12-24
priority: P4
cost: E
---


Found by BOXFINISH's unit-vec2 fix pass (PR 8364, 2026-12-05). The
PR edits `crates/profile/README.md` and nothing in `crates/viewer/`
but one line of `src/pane/viewport.rs`. Its hosted `test (app)` job
failed the fast-set time bar on
`viewer::all frame_policy::a_mate_refusal_draws_every_copy_it_does_not_reach`
(0.376 s alone against the 0.25 s bar for an added or edited test; all
5303 tests passed), which the diff never touched.

The mechanism is `scripts/check-fast-set-times.py`'s `edited_tokens`:
"a Rust file whose string literals spell the name of a non-Rust file
the diff edits counts as edited too". It matches the non-Rust file by
its **basename** (`PurePosixPath(p).name`), and `_git_referrers` greps
every `*.rs` in the tree for a string literal spelling it. So a
`README.md` edited anywhere marks every test file whose literals spell
`"README.md"` as edited, and its every `fn` falls under the 0.25 s
bar. `crates/viewer/tests/frame_policy.rs` spells `"README.md"`.

The PR moved the row into the slow set, which the rule asks of an
edited test over the bar; whether the row is edited is what this item
is about. Repair shape: match a data file by its path (or by a
literal that resolves to it from the referring file), not its
basename.

## Closed (2026-12-24, tracker clean-up): merged into `a-declared-module-name-marks-unrelated-tests-new`

One lane would do both in one change. What this row asks for is carried there.
