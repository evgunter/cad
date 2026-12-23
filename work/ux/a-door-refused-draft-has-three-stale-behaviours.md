---
id: a-door-refused-draft-has-three-stale-behaviours
kind: issue
title: a profile draft the door refuses is undone before later history, greys Undo on a fresh file, and is dropped when the selection leaves
status: open
opened: 2026-12-13
priority: P3
cost: M
refs: [9035]
---


## Finding

Found by both designers on PR 9035 (2026-12-13). The surviving drafts are
those the door refuses at any value: an unclosed chain, or a row with no
verb yet. Three behaviours stay from before the hold was withdrawn:

- Undo takes the draft first, even when the person did something else
  since (`ProfileEdit::take_back` runs before the history;
  `Drafts::undo_pending`).
- `Refusal::nothing_to_step` reads only the history, so Undo looks
  disabled on a fresh file that has a draft to take back.
- Selecting anything else drops the draft, with a notice
  (`DropWhy::SelectionLeft`; `Drafts::profile_edit` is one `Option`).

Each is low-stakes: an unclosed chain is short-lived. Whether the draft
should outlive the selection is a choice. Undo order and the disabled
Undo are defects.

**Closed of these**: the greyed Undo. The button is live wherever an
open editor takes the undo first (`ViewerApp::nothing_to_step`), with
`undo-is-grey-over-a-held-placement-draft`. The draft going before later
history, and the draft dropped as the selection leaves, stand.
