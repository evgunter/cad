---
id: a-door-refused-draft-has-three-stale-behaviours
kind: issue
title: a profile draft the door refuses is undone before later history, greys Undo on a fresh file, and is dropped when the selection leaves
status: closed
opened: 2026-12-13
priority: P1
cost: H
refs: [9035, 10075]
branch: ux/outline-held
closed: 2026-12-24
pr: 10160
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

## Driven on 2026-12-23: the dropped draft is not low-stakes

Driven at 1280×800 on main `0561d22df` (exploratory drive 3), from a fresh start each time, and replayed with the same result on `4e28e7d0e`. The band goes from P3 to P1 for the third behaviour alone.

"An unclosed chain is short-lived" does not hold for a first part. The
knob's outline is eight corners, each a round of ☰, `Insert step after`,
`pick a verb`, `line to` and two numbers, about fifty presses, and it is
unclosed until the last. **One click on empty space in the picture throws
all of it away**:

```text
window 1280 800
click "Add"
click "New profile"
settle
click "Add path loop"
settle
click "pick a verb"
click "start at"
settle
click "☰" 0
click "Insert step after"
settle
click "pick a verb"
click "line to"
settle
clickat 600 700
settle
dump
click "Undo"
settle
nodes
```

- The picture goes empty, and the status says "Profile 1: the changes
  pending in the profile editor were discarded — the selection left the
  profile". That is a true sentence, after the loss.
- Undo does not bring it back. It undoes the creation of the profile, so
  the person now has nothing. Redo returns the empty profile.
- The click is a likely one: clicking in the picture is how other
  programs draw a path, and the pane does not say how to add a step
  (`nothing-shows-how-to-add-a-paths-next-step`).

Any of these would do: an unfinished chain is kept with its profile and is
there when it is selected again, Undo takes back the discard, or a click on
empty space does not leave a profile that has pending changes.

## Decided (2026-12-23)

**The document holds an outline as far as it is written** (Ev, PR 10075), so
there is no draft to lose. The rule is DESIGN `[recipe.doors]`: what a person
writes in several edits is not judged between them. None of the three answers
above is built, since each is a rule for a draft's lifetime. The larger cost
is the doors and evaluation, in `editor-core`.

## Closed (2026-12-24)

PR 10160. The document holds an outline as it is drawn: each step is one undo step, is saved, and is there when the profile is opened again. One that has only not closed yet is quiet until something reads it, and a step that cannot follow the one before it fails at that step.
