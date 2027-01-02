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

A document claims either of a body (`Claim::Releases`, `Claim::LeastDraft`
in `crates/editor-core/src/measure.rs`), and Python asserts both and reads
the verdict (`Node.releases`, `Node.least_draft`). The viewer's assertion
tool makes both (`crates/viewer/src/mouldtool.rs`), and the picture draws
the line or the point that a failed one shows.

## Owed

- The bodies whose release is not decided
  (`a-body-releases-by-the-outline-of-its-shadows.md`).
- Spindle and spline faces, whose lean nothing bounds
  (`a-spline-or-spindle-faces-lean-is-not-bounded.md`).
- A round face that leans by barely less than was asked over a small part
  of it (`a-round-face-short-of-its-draft-by-a-hair-is-not-decided.md`).
- A refutation that a move of the body can lose
  (`a-moved-body-can-lose-its-refutation.md`).
