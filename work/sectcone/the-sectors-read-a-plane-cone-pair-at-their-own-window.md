---
id: the-sectors-read-a-plane-cone-pair-at-their-own-window
kind: issue
title: The sectors (boolean/sectors.rs) read a plane × cone pair at their own window through the closed form, not the held value
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Filed by the pair's-own-reach unit (`sectcone/pair-own-reach`), as one of the other readings of a held pair inside the Boolean that `[ev]` PR 10628's designers named.

## What

`crates/topo/src/boolean/sectors.rs` `section_span` (from line 393) reads a divider's section against a cone with `geom_brep::intersect::plane_cone_section(&plane, surface, window, band)` (`sectors.rs:446`), at its own window, and takes only a circle or an ellipse from it. Where the plane and the cone are a pair the section table holds, that is a second reading of the pair. It reads only closed conics and declines every other pose (`None`), so no pose the unit's rows reach is read differently; the defect is the reading itself.

## Done when

Where the divider's plane and the cone are a held pair, the sectors read the held section; the closed form is read here only for a plane the table does not hold.

## The other kinds have the same shape (2026-12-29, from HONEONE)

`section_span` reads a divider's plane against a sphere, a cylinder and an
elliptic cylinder in the same way, each at its own window, and a refusal there
falls through to the charged reading. By reading, the plane is usually one that
the sectors construct, through the vertex and holding the divider and the
face's normal, so no pair the table holds. Then the reading is no second choice.
Whoever takes this row should settle the four kinds together.
