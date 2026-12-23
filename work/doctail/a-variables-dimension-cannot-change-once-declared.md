---
id: a-variables-dimension-cannot-change-once-declared
kind: issue
title: editor-core: a variable's dimension cannot change after it is declared, even where every reader would still check
status: open
opened: 2026-12-04
priority: P2
cost: M
---


Filed by CHROME on Ev's request (in chat, 2026-12-04), as a hand-off: the edit door is DOCTAIL's ground.

## What happens

A variable's kind is fixed when it is minted (`crates/editor-core/VARIABLES.md` VR3: "a new kind is a new variable"). `DocEdit::DefineVar` refuses a definition of another kind with `EditError::VarKindFixed` (`crates/editor-core/src/edit.rs`, near :3208). The only way to fix a variable declared with the wrong dimension is to delete it and declare it again. The viewer's `New variable…` form makes the dimension a choice up front (`crates/viewer/src/pane/properties.rs` `add_variable_ui`), so the mistake is easy to make. The variable row's dimension dropdown (`dimension_picker_ui`) can only show every other dimension disabled.

VR3's rule was settled by an agent designer pair on 2026-10-03 (commit `ad0faba87a`; `work/intent/log.md`: "an elaboration of D10 that changes no ratified text, so it did not go to Ev"). Ev never ruled on it.

## What it should do

A request to change a variable's dimension (kind) is admitted exactly when the document that results would be admitted, and refused otherwise, naming what refuses it. Examples: the slot that reads the variable as a length, or a defined variable whose definition stops checking.

**Ev's requirement (2026-12-04): the change is revalidated through exactly the same code paths that validated the variable and its readers originally,** even if that means it is basically deleting and recreating the variable under the hood. Concretely:
- no second, hand-written checker for "would this kind change still type-check";
- the change goes through the door the same checks run at, under the same conditions: VR3 acyclicity and kinds, VR4 slot kinds, VR5's cached leaf kinds, the defined-variable definitions that read it, and load;
- whatever it refuses is the refusal those paths already give.

A delete-and-recreate under the hood must keep what a person sees as the same variable: its name, its value and unit where they still mean something, and every reader re-pointed. If identity (`VarId`) cannot be kept, the PR says what changes for a saved document and for references by id.

VR3's sentence changes with it. VR3 is agent text Ev never ratified (above), so the rewording lands with the change, and the PR body says so.

## Done when

- The door admits a dimension change wherever the resulting document checks, through the original validation paths, and refuses it otherwise with the existing refusal.
- Tests pin:
  - an unread variable changes;
  - a change that propagates through a defined variable (`t` to an angle, `w = 2 * t` with it) changes;
  - a change a slot pins (an extrude depth reading the variable as a length) is refused, naming that slot;
  - a round trip through save and load.
- `work/chrome/the-dimension-dropdown-offers-what-the-door-admits` is unblocked.
