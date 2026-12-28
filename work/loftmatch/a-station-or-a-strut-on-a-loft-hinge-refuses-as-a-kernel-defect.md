---
id: a-station-or-a-strut-on-a-loft-hinge-refuses-as-a-kernel-defect
kind: issue
title: a loft refuses as a kernel defect where a station or a strut stands on a side that its two sections share
status: open
opened: 2026-12-24
priority: P2
---


Two sections that share a side whole (a loft turned about it) hold it as a
**hinge**: no wall stands there, and the two caps meet along it. A vertex
inside the hinge cuts it into two edges on one line, and the body refuses:

> the lofted body is not a finished body: two edges meeting at a vertex lie
> on one curve and are one edge, so the operation that finished the body did
> not join them. There is no way through: this is a kernel defect or a
> damaged file; report it

The match is legal, so nothing is there for the author to report.

**Witnesses**, at the default ε, v-degree 1, the square with corners
(±1, ±1) from (-1, -1), turned 0.5 rad about its side x = -1
(`hinge` in `crates/sweep/tests/pinned_corners_build.rs`):

- `in_order`, with the station (-1, 0) as a fifth vertex of both sections.
  Main at `faf799acdb1` says the same. So do three sections, turned 0.3 and
  0.6 rad.
- `struts`, one through each corner and one half way along side 3 of both.

A strut at 0.4 of the hinge on one section and 0.6 on the other also
refuses, and rightly: the sections would touch along the side with their
points apart. Its sentence asks to move section 2 clear of section 1, which
is not the change that builds. That change is one fraction for both.

**What closing it takes.** The assembly (`body_from_walls` in
`crates/sweep/src/loft.rs`) joins the two edges of the hinge, or lays one
in the first place. The record of the cap rims, `Lofted`, and the names
that a document gives those rims
(`crates/editor-core/src/names/emit_sweep.rs`) then have two pieces for one
edge, as an extrude's run has. That is why it was filed and not fixed
where it was found.
