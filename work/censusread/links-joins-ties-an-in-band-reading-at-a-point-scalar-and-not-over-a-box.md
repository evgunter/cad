---
id: links-joins-ties-an-in-band-reading-at-a-point-scalar-and-not-over-a-box
kind: issue
title: link::joins ties two points on an in-band reading at a point scalar and never over an enclosure, so the lanes can take different pieces
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by BOXFINISH's corner-gap unit's sweep. Read from the code, not
driven to a document.

`topo::link`'s `joins` (`crates/topo/src/link.rs`), which
`Link::lowest_on` reads its ties through, answers an in-band reading by
the scalar: a segment whose coordinates are all points (`point_value`) is
joined, and an enclosure is not. So where a tie reads in band, `f64` and a
box can keep different pieces, and what they decide next can differ. The
in-band reading is on the frame as an escalation in both lanes, so a leaf
that meets one bisects rather than certifying; what is not checked is a
box whose reading is definite beside an `f64` reading in band, or a caller
that answers past it.

**What done is.** The tie answered one way at every scalar, or a row
showing that no certified leaf can stand on it.

**An untraced neighbour, in `geom-brep`.** `spline_incidence_as`
(`crates/geom-brep/src/pcurve_cache/spline_incidence.rs`) drops samples
whose fractions are one `f64` (`fractions.dedup_by`), the fractions taken
off the brackets' middles, so two lanes can read different numbers of
samples. Whether a sample leaves anything on the record was not traced.

**2027-01-02.** `joins` is gone with the ties it pruned. `EdgeLink::lowest_on` (`crates/topo/src/link/edge.rs`) keeps the
same rule in `Run::joined`, which only a dual asks, and only for the least's tangent: no value and no refusal rests on it.
What is left of this row is whether the tangent's two lanes may differ so, and the neighbour above.
