---
id: a-placeholder-in-a-torus-faces-loop-abandons-its-chart-window
kind: issue
title: "A placeholder in a torus face's loop abandons the face's chart window for the whole tube: cover::face_window_steps reads the strict lift on the boolean's working copies"
status: open
opened: 2026-11-30
priority: P3
cost: E
refs: [lily-wall-8s-leaf-wall-lifts-no-closed-trim-at-the-pierce-pass]
---

Filed by SPLICE's `splice/leaf-wall-closed-lift` (PR 7872), from its
review's sweep finding.

## What

`cover::face_window_steps` reads each loop of a face through the strict
`Lift::read`. Its own doc says it runs on at-rest bodies and on the
boolean's working copies. The strict lift refuses any loop with a
placeholder in it (`LiftGap`): mid-boolean, that is the sweep's null
edges at crossing vertices, or a pierce ring of one null edge. A refused
loop gives every step `None`, which abandons the torus chart window for
the whole tube.

The trim reads the same loops with `Lift::read_past_placeholders`, which
skips a placeholder exactly. There the skip is exact: the joints into a
placeholder's halves are the identity (`Lift::read_past_placeholders`'
doc). So a torus face pierced mid-boolean gets a coarser cover than the
same face at rest.

## Not measured

Abandoning the window is sound, only wider. No consumer was measured
refusing on it, hence P3. Lily wall 8's pierced face is the stem's torus
wall, so its pierce pass is the place to look, if a reading there ever
turns on the torus window.

## What would close it

Read the window's lift past placeholders where the body is a working
copy, keeping the stored rows' certified envelopes for the halves that
have rows. Or measure that no working-copy reader consults the window,
and narrow the doc.
