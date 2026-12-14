---
id: a-slit-is-not-paired-at-the-symbolic-scalar
kind: issue
title: A slit's two edges are not paired at the symbolic scalar (Sym's same_value is always false), so a face the parting has slit still exhausts the region walk there
status: open
opened: 2026-12-10
priority: P3
cost: E
---

Found in the review of PR 8919 (lane `inside/region-arc-unsettled`).

## What

`region::mark_slits` (`crates/topo/src/region.rs`) pairs a slit's two
edges when their carriers and spans are one stated value on the value
channel: `Real::same_value` of `without_tangent()`, or one plain
constant. That holds at `f64` and `Interval` and, through the value
part, at the duals. At `Sym` (`crates/geom-core/src/sym.rs`,
`impl Real for Sym`) `same_value` is always false by design: a
derivation mints fresh unknowns, and no certificate is read by its
support. A `Sym` value is a plain constant only when it is a literal.
So at the symbolic tier a slit's two edges are not paired, every ray
from a point on their carrier ties on them, and the region walk
exhausts (`RegionRefusal::RayExhausted`) as it did before PR 8919. The
two sphere keels of
`a_closed_rider_lying_in_a_face::a_rim_on_a_sphere_divides_its_face`
would refuse there.

It is a refusal, not a wrong answer: an unpaired slit grazes.

## The repair

Pair a slit by something every scalar carries. The parting knows its
twins when it mints them (`boolean/slit.rs`, `part`): it could hand
them to the reading, or record the pair before any later arc's
`holding` reads the face. The other route is node identity at `Sym`,
which today has no generic spelling (`register_equal` is
site-allowlisted and records an axiom, which a verbatim copy does not
need). Measure first whether any symbolic run reaches a slit face.
