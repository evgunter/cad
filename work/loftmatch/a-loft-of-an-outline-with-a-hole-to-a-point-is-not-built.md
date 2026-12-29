---
id: a-loft-of-an-outline-with-a-hole-to-a-point-is-not-built
kind: issue
title: A loft of an outline with a hole to a point is not built
status: open
opened: 2026-12-29
priority: P3
cost: M
---

A loft whose outline has a hole refuses where it ends at a point
(`SkinError::HoleBesidePoint`, raised in `crates/sweep/src/strut.rs`,
`resolve`). The body meant is known (`crates/sweep/README.md`, "How a loft
ends"): every loop runs to the point, and the hole's walls touch the outer
ones there and nowhere else.

**What it needs.** A body holds such a touch as one vertex a loop, all of
them sharing one point key (DESIGN `[topology]`). So the loft's assembly
(`crates/sweep/src/loft.rs`, `assemble`) lays a vertex for each loop, and the
finish reads the sides at the tie, which it does not yet
(`work/embedgate/a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate.md`).

**Until then** the refusal says what to do: loft the outline without its
hole, and cut it with a loft of the hole to a point of its own. A blind
tapered hole, whose point is short of the outer one, is that in any case.

**Done when** a ring lofts to a point, finishes, and holds the volume of the
one cone less the other.

**Band.** P3: it is a kernel refusal that names a way to the same body but for
the touch at its tip.
