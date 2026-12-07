---
id: a-post-unioned-onto-a-tubed-ball-refuses-the-extent-scan-the-other-order-builds
kind: issue
title: A post unioned onto a ball already joined to a tube refuses the extent scan (Unread); the post-first order builds
status: open
opened: 2026-12-06
priority: P2
cost: M
---


Filed by the SPLICE lane that fixed the teapot's keys-only mint
(branch `splice/keys-only-mint-on-the-spouted-fold`), found while
looking for a small reproduction of it. A union whose outcome turns on
member order is a defect in its own right: the material is the same.

## What

Three solids, measured 2026-12-06 in release at the default ε
(`Tol::witness()`), on a throwaway probe in `crates/sweep/tests` (not
committed):

- the ball: `conic_edge_curved_face::ball(1.0, [0, 0, 0])` (a revolve
  about y, radius 1);
- the post: `common::germ_pair::cyl(0.1, 0.25)` (a z-axis cylinder,
  radius 0.1, half-height 0.25) translated to `(0.35, 0.1, 1.05)`;
- the tube: `cyl(0.5, 0.5)` translated to `(0.2, 0.0, 1.0)`.

Both cylinders stand through the top of the ball. The post's root on
the sphere lies inside the tube's.

| order | outcome |
|---|---|
| `(ball ∪ post) ∪ tube` | builds |
| `(ball ∪ tube) ∪ post` | refuses: `FallbackExtentUnsupported { operand: A, face: FaceKey(3v3), what: <boolean::section_cert::Refusal::Unread's text> }` (`crates/topo/src/boolean/section_cert.rs`, "has a component that winds about the face's surface … the face's boundary … could not be read") |

The same probe's other placements built in both orders: two posts
side by side, a centred or off-axis post inside a centred tube, and a
post beside a bar through the ball.

Not localised. `operand: A` is the tubed ball, so the scan reads a
face of the first step's result against the post. The post stands
wholly inside the tube's material above the sphere, and that is the
difference from the shapes that built.

## Fix

Localise the face `3v3` and the vertex the scan could not read, and
build the union in both orders. Pin it in `sweep`'s tests, where the
ball and the cylinders are built.
