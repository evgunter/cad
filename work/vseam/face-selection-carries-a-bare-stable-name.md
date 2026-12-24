---
id: face-selection-carries-a-bare-stable-name
kind: issue
title: FaceSelection, EdgeSelection and VertexSelection hold a bare StableName, so the kind of a pick is held twice and checked nowhere
status: open
opened: 2026-09-17
priority: P3
cost: M
---


Filed by EDIT's `edit/mate-head-kind` unit, which made a mate head's
entity kind a TYPE: a head is `editor_core::SitedFace` over
`editor_core::FaceName`, whose one constructor is the only way a face
name is made.

**The viewer's picked face is not that type.**
`crates/viewer/src/session/select.rs`'s `FaceSelection` carries
`pub name: StableName` — a face by its door's own rule (the picking
door refuses `SelectionRefusal::NotAFace` before a selection exists)
and not by its type, with every field public. So `placement.rs`'s
`picked_member` calls `FaceName::new` on a name the picker already
proved is a face, and has to say what it does when the constructor
refuses.

**What it does today**: it answers a typed arm,
`PlacementError::PickIsNotAFace { side, refusal }`, in every build —
the head constructor's own `NotAFaceName` carried rather than
restated, so the sentence a user reads names the kind. It is not a
`debug_assert`: the rule lives in the picking DOOR and the value is a
`pub`-field struct any caller of `PlacementEditor::pick` can build, so a
release build must refuse it rather than reach a head the type
forbids. Rows:
`crates/viewer/tests/rv_matehead_probes.rs`'s two.

**The fix is the same move one layer out**: `FaceSelection::name:
FaceName`, made where the pick is made (the picking door has the
kind in hand and already refuses the alternative), and every consumer
reading it through `Deref`/`AsRef`. `picked_member` then takes the
name it is given.

**What taking it removes**: the `FaceName::new` call in
`picked_member`, the `PlacementError::PickIsNotAFace` arm and its
rendering, and the two rows above — one refusal arm fewer in the
tool's closed enum, because the state it answers stops being
constructible instead of being answered.

Cited: `crates/viewer/src/placement.rs`'s `picked_member` and
`PlacementError::PickIsNotAFace`,
`crates/viewer/src/session/select.rs`'s `FaceSelection`.

## 2026-10-21 — re-banded

P1 → P3. Making an unconstructible state a type; nothing is wrong today, since `picked_member` refuses it in every build. Latent unsoundness, P3's band.

## 2026-11-02 — the placement editor's half is gone

Found by PLACING's `placing/mate-kinds` unit: the placement editor now takes a
face, an edge or a vertex (`placement::MatePick`) and reads each as its
NAME's entity kind, so it makes no `FaceName` and
`PlacementError::PickIsNotAFace` is gone; a name the chosen kind does
not read is `PlacementError::KindDoesNotRead`
(`crates/viewer/tests/rv_matehead_probes.rs`). What is left of this row
is the type itself: `FaceSelection::name` is still a bare `StableName`
for every other consumer of a face pick.

**A third instance of the shape** (same unit, its review's S2):
`VertexSelection` (`crates/viewer/src/session/select.rs`) is a third
`{ name: StableName, node, body }` struct beside `FaceSelection` and
`EdgeSelection`, each with an identical `tree::PickedEntity` impl
(`crates/viewer/src/nodes.rs`), and `placement::MatePick` is a sub-enum of
`Selection`'s three pick arms. The entity kind is held twice — by the
type and by `name.kind` — and the placement editor reads the second
(`MatePick::entity`). A fix that makes the name's kind a type would
also say whether the three structs are one generic pick.
