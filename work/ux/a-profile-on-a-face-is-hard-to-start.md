---
id: a-profile-on-a-face-is-hard-to-start
kind: issue
title: starting a profile on a face takes a pick, then a button whose effect is a grey line, and the empty profile it makes fails
status: review
opened: 2026-12-10
priority: P1
cost: M
pr: 8981
branch: ux/viewport
---
## Finding (Ev, in chat, 2026-12-10)

"I'm not sure how to create a profile on a face; the buttons to create
it are greyed out and I'm not sure what is wrong", and "the 'use the
picked face' buttons don't seem to do anything when clicked".

## Driven

`Add feature` → `New profile on a face…` opens a form
(`crates/viewer/src/pane/create.rs`, `trace_rows` at about line 1803):

```
on    none picked  [use the picked face]
trace none picked  [use the picked face]
[New profile on a face] [Cancel]
no face to draw on picked yet
```

What a person has to work out, and where each step goes wrong:

1. **That the face is picked in the viewport first, then the button
   is pressed.** The button reads like "start picking". With nothing
   selected, both `use the picked face` buttons are disabled
   (`add_enabled(picked.is_some(), …)`, `create.rs:1821`) and say
   nothing on hover; `New profile on a face` is disabled with "no face
   to draw on picked yet" only. A click on a face while the form is
   open selects the face but does not fill the form (the blend and
   boolean tools take viewport picks directly; this form does not).
2. **That the pick has to be a face.** A click on the top face near
   its boundary picks the rim edge instead (driven on the startup
   plate at `vclick 0.2 0.5`: the selection reads "the end rim edge
   over loop 0 step 1 of Extrude …"). The buttons stay disabled, with
   no "that is an edge; pick a face".
3. **That the button worked.** With a face selected
   (`vclick 0.70 0.43` on the startup plate, or the top of a fresh
   extrude) the button does latch it: the `on` row's dim grey text
   changes to "the end cap of Extrude a59299af4a92, on Place
   c406b50f2f37", and on a long name pushes the button half out of
   the pane (`s30b.png`: the row runs past x = 1400). Nothing else
   changes, so the click reads as doing nothing.
4. **What `trace` is.** An optional second face, unexplained in the
   form.
5. **The created profile fails while empty.** `New profile on a face`
   on a fresh extrude's end cap inserts "Profile 2", which at once
   reads FAILED:

   > the face's chart's turn cannot be levered over what it carries:
   > the body this node, carried through a frame's turn, has no faces,
   > so it has no extent to lever a verdict over. Recourse: mate a
   > part that has a body

   An empty profile on the XY plane evaluates Ok; adding a circle
   loop makes this one Ok. The refusal is for the empty case and its
   recourse is about mates.

## Direction

The form takes the face the person clicks while it is open (as the
tools do), lights the latched face in the viewport and says it in the
row in normal weight, explains an edge pick ("an edge was picked; pick
a face"), labels `trace` ("optional: a face to trace the outline of")
or folds it, and an empty profile on a face is the quiet "no loops
yet" state the XY profile has. Simpler still, "New profile on a face"
could appear beside the selection while a planar face is selected, the
way `Extrude` and `Revolve` appear beside a selected profile.

## Landed (`ux/viewport`)

- A flat face clicked while the form is open is latched as the face
  drawn on, with no button pressed, each later one re-pointing it
  (`Drafts::selection_landed`); a curved one is not latched and the form
  says it is curved, until it is latched as the face to trace.
- An edge or a vertex picked says "an edge is picked: pick a face".
- The latch button comes first and the latched face is said in normal
  weight after it, wrapping, so a long name no longer pushes the button
  out of the pane; a disabled button says "click a face in the viewport
  first" on hover.
- `trace` reads `trace (optional)` with a hover saying what it is.
- The withheld commit says "no face to draw on picked yet: click one in
  the viewport".
- An empty profile on a face evaluates (editor-core `loops_reach`: a
  profile with no loop reaches nowhere, so its lever is zero).

Not done: offering "New profile on a face" beside a selected planar
face (the row's "simpler still"), which is the one-path question the
layout rows hold.
