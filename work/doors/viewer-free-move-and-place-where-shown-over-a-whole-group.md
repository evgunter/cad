---
id: viewer-free-move-and-place-where-shown-over-a-whole-group
kind: issue
title: viewer: widen G3's free-move probe to a whole group, draw an unplaced group where last shown, and add a one-edit 'place where shown'
status: closed
opened: 2026-10-03
priority: P1
cost: M
closed: 2026-12-04
---


Filed by the PLACE orchestrator as P3 of `docs/doc-ledger/edit-placement-spec.md` ("P3: viewer"), now that P2 has merged. It realises Ev's ruling on `[ev]` #3441: an unplaced group lives in its own space, and the viewer draws it where it was last shown, as display state that no logic reads.

## The work

- G3's free-move probe is widened to a whole group.
- A group that becomes unplaced (its gauge deleted, its offset cleared, its placing mate deleted) is drawn where it was last shown. The probe is seeded from the prior draw and discarded when the group's key changes, undo included.
- "Place where shown" authors a mate and values the user types, and never reads the display frame (`docs/INTENT-STAGE3-SPEC.md` §3, Viewer; DI5 in `crates/editor-core/IDENTITY.md`). The mate reads poses off geometry. Keeping a position means stating it, and no gesture writes the display frame into the document.
- The kernel side exists: `SetOffset`, `SetGauge`, `Promote`, `Fold`, and `Evaluation::unplaced_groups` in document order.

Related: `work/offer/viewer-free-move-decides-rigidity-by-its-own-predicate.md`, the free-move rigidity predicate. It should read `topo::check_rigid`, the one predicate the kernel's doors use.

## Closed (2026-12-04)

Its premise was retired before it was dispatched. The kernel side it lists (`SetOffset`, `SetGauge`, `Promote`, `Fold`, `Evaluation::unplaced_groups`) was removed by the intent refactor's stage 3 (`e16557648c`, 2026-10-16; `docs/INTENT-STAGE3-SPEC.md`: an unplaced group becomes copies placed against each other, a loose space). The free-move over a whole space and the draw where last shown are delivered by the space-keyed display frame (DI5; `display.rs`'s `FrameKey`, pruned when the key stops naming a picture). The "place where shown" gesture is not on main and is undesigned: it moved to `place-where-shown-has-no-gesture` (P3, design). Found by the DOORS lane `doors-group-move`, which wrote no code.
