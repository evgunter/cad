---
id: two-arcs-of-one-circle-whose-axis-is-an-enclosure-get-two-planes-so-two-coaxial-walls-are-never-parted
kind: issue
title: Two arcs of one circle whose axis is an enclosure get a plane each, so two coaxial walls that share both are never parted at Interval
status: closed
opened: 2026-12-28
priority: P2
closed: 2026-12-28
---


A valid body refused, by the embedding question at `Interval`. Measured
2026-12-28 on main `405b44efc9d` and on the embedding gate `b9e4e59b09c`, which
read alike. Main's tests pass over it because main does not ask the question
when a body is finished. The landing census met it on the gate: the corpus
document `axis_projection` with its union's two members in the other order
(`viewer`'s `the_corpus_answers_as_a_run_from_nothing`, seed
`0xc5a948c3f1582c82`).

**The body.** Two copies of one bushing, spigot in socket along their axis, the
copy spun by 0.3, unioned as copy then original. Its volume at `f64` is the
closed form's, `2π·15/16`, to 1e-15. At `f64`, and in the other order, it is
`Embedded` with no split. Here it is `Uncertified`, `Departure`, bore wall
against bore wall across one of their shared arcs.

**The cause.** The bore's two walls share both arcs of the circle between them,
the seams of the two bushings being 0.3 apart. This order restates them in the
copy's frame, whose axis at `Interval` is an enclosure about `2e-15` wide.
`on_one_plane` (`crates/topo/src/injective.rs`) holds two conics in one plane
only as one value, so each arc gets its own plane, listing that arc alone. A
cell where the two arcs join has each wall's side along both, which neither
plane reads, at any depth. `on_one_plane`'s doc says so: "its bracketed circles
are still each on a plane of its own". Two parallel lines whose directions are
enclosures already get one plane, the second held to the band (`Banded`).

## Closed (2026-12-28): fixed

Every shared conic that is not shown to lie in a conic's plane is held to it by
the band, its side read by value. The body is `sweep`'s
`two_bushings_spun_on_one_axis_are_embedded_in_either_order`. It is one body of
`two-arcs-of-one-circle-are-one-plane-only-as-one-value-and-not-to-the-band`,
closed with it.
