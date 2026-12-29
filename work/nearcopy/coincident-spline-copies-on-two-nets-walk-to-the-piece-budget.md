---
id: coincident-spline-copies-on-two-nets-walk-to-the-piece-budget
kind: issue
title: Two coincident splines on different nets (reversed, or with a knot inserted) walk to the piece budget and are not read as one run
status: open
opened: 2026-12-22
priority: P3
cost: M
refs: [a-boxed-lofts-census-walks-its-spline-edge-pairs-past-any-practical-memory]
---

C5 (`crates/geom-brep/README.md`) states that "a shared run is one curve
over both spans". The curve-pair walk reads that of two splines on one
basis, by their control points (`curve_pair/walk.rs`, `one_spline_run`). Two
splines that trace one curve on different nets, a copy reversed or with a
knot inserted, compare unequal there. No piece of such a pair clears, so
the walk halves the overlap until `geom_core::bisect::PIECE_BUDGET` (4,096
pieces) and refuses `Unsettled::Exhausted`, whatever meetings it had found
beside it. `census::curved::meetings_of` then reports the first interior
meeting as a crossing (`EdgeEdgeCross`), not the overlap C5 names.

Measured on a straight degree-1 rail against its copy, before the net was
read (2026-12-22, opt 1, one run each): the two-net pair takes the same
route, and was not itself timed.

| rail | walk | time | memory |
|---|---|---|---|
| `f64` | 4,096 pieces, exhausted | 32 ms | none |
| `Sym<Interval>`, nothing boxed | 4,096 pieces, exhausted | 10 to 17 s | +0.5 to 0.7 GB |
| `Sym<Interval>`, one end boxed `± 0.01` m | 4,096 pieces, exhausted, no interior meeting found | 16 s | 1.2 GB |

**Two more pairs take the same route**, each two copies of one closed
curve, and neither is read as a run:

- two copies of one periodic cubic (`Curve3::Periodic`): the parameters two
  spans share are read modulo its period, which `walk::common` does not do;
- a closed spline read with no ends (its start is no vertex) against a span
  of it with ends, or against itself from another start: what is left beside
  the run passes through the start, where a cut would make an end that is
  none. Two copies with no ends and one start are read as one run.

No boxed loft of the census rows meets either: every edge of
`square_loft_doc` has two ends (seen in its 68 walks).

**What done is.** A reversed copy and a knot-inserted copy each read as
one run at both scalars. Reversal is the net read backwards; a common
refinement of the two knot vectors would answer the other.

## A union that stops here (2026-12-29, `splice/torus-halves`)

The torus of radii 2 and 1 about `y`, cut by the plane
`x·cos 80° + y·sin 80° = 0.9`. Its one closed section loop is a whole spline of
426 control points on one half, with one vertex, and on the other two pieces of
214 and 218, with a vertex more where that half's meridian ends on it. Each piece
against the whole is `Unsettled(Exhausted)`, and the union refuses in both orders
at 1e-9, `CurvedPierceUnsupported`.
