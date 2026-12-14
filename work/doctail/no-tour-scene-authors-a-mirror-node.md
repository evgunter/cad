---
id: no-tour-scene-authors-a-mirror-node
kind: issue
title: No tour scene authors a Node::Mirror: the recipe's reflection is used by no demo
status: closed
opened: 2026-12-10
priority: P1
cost: M
closed: 2026-12-12
pr: 8971
branch: doctail/tour-mirror
---


`Node::Mirror` (`crates/editor-core/src/node.rs:1874`, constructor
`Node::mirror` at `:3774`; `docs/MIRROR-DESIGN.md` P4) landed on
2026-10-22 over `topo::mirror_body`, and no document the tour builds
holds one. A search of `demos/tour/src` and `demos/wild` for
`Node::Mirror` and `Node::mirror` finds nothing.

The tour's only reflection is the lily's second short leaf
(`demos/tour/src/lily.rs:1595`ff, `lily::across_the_stem` at `:910`).
It is built at the finished-body level through
`FinishedBody::moved_by(&Isometry::Improper(..))`. That is the right
door for a body outside a document (`topo::mirror_body`'s doc says a
finished body mirrors through `moved`), so the lily is not the gap.
The gap is the recipe: none of the document scenes
(`bracket`, `plate`, `chain`, `heatsink`, `impeller`, `teapot`,
`assembly`, …) shows a person authoring half a part and mirroring it.

**What would close it.** In order of preference
(`memories/demo-purpose.md`: the demos are the library's usage oracle):

1. An existing document scene whose body has a plane of symmetry and
   is written whole today is rewritten to author one half and mirror
   it, if that is the simpler spelling. Its digest may move.
2. Failing that, a new montage stop that does so, narrated beside the
   other recipe verbs.

Either way the scene's narration names `Node::Mirror`, and any
awkwardness met while writing it is gap-commented at the site and
filed here.

## Closed (2026-12-12, PR 8971)

Option 2: a new montage stop, `clevis` (`demos/tour/src/clevis.rs`),
authors half a clevis (half the foot, one ear, its outward hub) and
mirrors it with `Node::mirror` across the foot's start cap read as a
plane, then bores the pin through both ears. No existing document scene
had a plane of symmetry whose half-and-mirror spelling read simpler.
The stop checks the part's volume against its closed form and its
symmetry about the mid-plane vertex for vertex (which a slid copy
fails). The half is itself symmetric in x, so a half-turn copy would
build the same part; the narration says so rather than claiming the
mirror is the only door. Filed:
`work/selfref/a-face-read-as-a-plane-has-no-constructor.md`.
