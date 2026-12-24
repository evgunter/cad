---
id: a-plane-datum-through-a-named-edge
kind: issue
title: A DM1-style plane datum through a named edge (plus a normal) would let a split through that edge carry its declaration structurally
status: closed
opened: 2026-10-03
closed: 2026-12-24
priority: P3
cost: M
---


From PR 3960 (2026-10-03). Today `SplitPlane` carries bare values, and
`verbs/split.rs` reads only `DatumValue::Plane`. A datum shaped like
`Datum::FaceFrame` (REFERENCES.md DM1), e.g.
`PlaneThrough { at, edge: StableName, normal }`, would reference the
pinching edge by name. The Split node could then emit the declaration for
that edge itself, with no value inspected.

This is Ev's "we literally declared that the tip lies on the plane",
written as a reference. Waits for the split declaration seat.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: It exists to emit the split's on-plane declaration; under D10 a plane read from an Edge variable is a structural coincidence, decided at stage 4's door (the declaration retires). (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Slate triage (2026-10-26, CLEAVE)

- Moved to COINCIDE (`work/coincide/`) by `git mv`, id and body unchanged: whose charter is the coincidence door and its unproven-coincidence lint after stage 4. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

## Closed (2026-12-24, tracker clean-up): moot

The datum was wanted so that a split could emit its own declaration, and the split declaration is retired: a split records what it meets in `SplitResult::coincidences`. A plane read off a named cell is now a pose read, and proving such a split is `a-split-plane-built-through-a-vertex-is-unproven-at-rung-one`.
