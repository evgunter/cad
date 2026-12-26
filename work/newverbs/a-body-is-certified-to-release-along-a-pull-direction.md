---
id: a-body-is-certified-to-release-along-a-pull-direction
kind: unit
title: A checker certifies that a body releases from a mould along a pull direction (DRAFT-DESIGN DR6)
status: open
opened: 2026-12-23
priority: P1
cost: H
parent: a-mould-draft-cannot-be-applied
---

DR6 of `docs/DRAFT-DESIGN.md`: that a part leaves its mould is two claims
that its author makes, and the kernel answers each of a body.

Built, in `crates/topo/src/`:

- `topo::releases_along` (`release.rs`): whether every line along the pull
  meets the material in one stretch.
- `topo::least_draft` (`least_draft.rs`): whether each of a set of faces
  leans by at least an angle at every point.

Each answers that it holds, that it does not and where, or that it was not
decided and why. The arguments are in the module docs.

## Owed

- The bodies whose release is not decided
  (`a-body-releases-by-the-outline-of-its-shadows.md`).
- The two claims as assertions of a document, in Python and in the viewer
  (DR6; DESIGN `[assertions]`).
- Spindle and spline faces, whose lean nothing bounds
  (`a-spline-or-spindle-faces-lean-is-not-bounded.md`).
- **A face that leans by barely less than was asked, over a small part of
  it.** Off a sphere, `least_draft`'s bound from above takes the least lean
  over the whole length of the face, where the bound from below takes it
  over the part that is short, so a cylinder or a torus whose edge passes
  the asked angle by a hair can be left undecided where it holds.
