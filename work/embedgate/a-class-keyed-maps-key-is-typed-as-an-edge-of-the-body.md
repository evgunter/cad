---
id: a-class-keyed-maps-key-is-typed-as-an-edge-of-the-body
kind: issue
title: A class-keyed map's key is typed as an edge of the body, so its name can be read as one
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

`boundary_of` (`crates/topo/src/clearance.rs`) keys `halves`, `Rim::key` and
the pieces by a class's name: where a record ties two edges end to end, both
are held under the least of them. The name is an `EdgeKey`, as an edge of the
body is, so nothing stops a reader from asking the body for the name's
carrier, span or ends where it holds a half-edge of another edge of the
class. The two edges may state their one curve on different parameters
(`one_parameter`), and an end that is one vertex by name may be two of the
body (`Rim::tied_ends`).

Merging main brought one such reader. `past_line`'s row, on its own edge's
parameter, was read against the carrier of the class's name; it reads the
half-edge's own edge now. The other readers in `boundary_of` were gone through
then: each reads a half-edge's own edge (`own_edge`), asks `one_parameter`,
or reads the name's own carrier over the name's own span.

## What is owed

A type for a class's name, which the body's doors do not take, with one door
that gives the edge a rim is read on. The reader above is then a compile
error.
