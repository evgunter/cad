---
id: a-second-refused-text-replaces-the-first-unsaid
kind: issue
title: text refused in one value field goes without a word when another field refuses text
status: closed
opened: 2026-12-24
priority: P3
cost: E
branch: ux/outline-held
pr: 10160
closed: 2026-12-24
---


## Finding

One text is held refused at a time (`Drafts::expr_target`,
`crates/viewer/src/drafts.rs`). Type `zz` in one row's x and press Enter,
then `yy` in another row's: `yy` stands with its reason, the first field
shows its value again, and nothing says that `zz` is gone.
`Drafts::hold` replaces the text "in place of any before", and the profile
editor does the same in `edit_door_ui` (`crates/viewer/src/pane/profile.rs`).

## Closed

Each field keeps its own refused text, in one store for values, variables,
counts and the placement editor's fields (`Refused`,
`crates/viewer/src/drafts.rs`), and a profile's goes with its step.
