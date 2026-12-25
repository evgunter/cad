---
id: a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease
kind: issue
title: A margin that dips into the band between an edge's ends is refused, though the edge is a crease to within ε
status: open
opened: 2026-12-23
priority: P3
cost: M
---

**What happens.** By the rule Ev answered yes to on PR 9884, a crease's
sign is a claim about distance: the faces part past the band on its
side, and nowhere lean the other way by more than ε. An edge whose
margin falls into the band between its ends and comes back on the same
side satisfies that, and is refused as mixed
(`crates/geom-brep/src/contact.rs`; `MixedDihedral` in
`crates/topo/src/validate.rs`). The refusal asserts nothing false; it
refuses more than the rule does.

**Why it is not folded into the end reading.** An end is read one order
down from its vertex. A dip between the ends has no vertex, and a
station that reads smooth there does not tell a dip from a stretch of
real tangency. Reading it needs a bound on how far the faces lean across
the dip. No body that needs it is known.
