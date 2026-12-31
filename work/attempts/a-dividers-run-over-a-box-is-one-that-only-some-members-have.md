---
id: a-dividers-run-over-a-box-is-one-that-only-some-members-have
kind: issue
title: A cone's first reference is drawn from a divider's run, which over a box is one that only some members have
status: open
opened: 2026-12-30
priority: P2
cost: M
---

By reading, on `main` at `2034e83280`; no pose, and no box is known to certify wrongly by it.

- `star::run::face_run` (`crates/topo/src/star/run.rs`) gives how far a face runs along a corner's
  divider. Where some values' ray meets an edge of the face and others' does not, the run is bounded
  from below by the nearest such edge (`LeverBounds::first_exit`). A member that misses that edge has
  a longer run.
- `Dir::on_its_face` (`crates/topo/src/link/dir.rs`) reads a divider over that run, and
  `Picture::references` draws a wedge's first reference to the midpoint between its two rays' far
  points, each at the bound from below. So the reference's **direction** is fixed by a length that
  only some members have, and another member's first reference stands elsewhere in the wedge.

**What it can cost.** The box answers by its own first reference with nothing open, and a member whose
reference is elsewhere may be refused it, or read by it another class. That is harmless only where
every reference of the cone reads one class, which fails where corners share material
(`work/honeone/a-cones-parity-reference-is-off-its-sectors-plane-by-the-tie.md`).

It also stops the rule that would take a refused reference off the record
(`a-reference-in-band-stays-open-at-a-point-though-the-next-one-answers`): a reading in band throughout
at the box's reference says nothing of a member's.

**Done when** the reference is one that every member has, or a box whose run is not every member's says
so and is split; or a reason is written at `Picture::references` that neither is needed.
