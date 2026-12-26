---
id: curve
kind: program
title: CURVE — what one curve is: a conic read from the point it stores, the spline layer's doors, and the certificate of a spline edge
status: active
opened: 2026-12-26
group: kernel/geom/curves
prefix: curve/
tag: (CURVE orchestrator)
paths: [crates/geom/src/curves/conic.rs, crates/geom/src/curves/conic/*, crates/geom/src/curves/on_carrier.rs, crates/geom/src/curves/on_carrier/*, crates/geom-brep/src/curve_face/conic_oracle.rs, crates/geom-brep/src/curve_face/conic_oracle/*, crates/geom-core/src/spline/*, crates/geom/src/curves/fit.rs, crates/geom/src/curves/nurbs.rs, crates/geom/src/surfaces/nurbs.rs, crates/geom-brep/src/edge_nurbs.rs]
keep_out: [CPAIR owns how two curves meet (crates/geom-brep/src/curve_pair) and this program owns what one curve is, the conic readers live in geom-brep topo sweep step-import and mesh so that ground is shared with CPAIR SECTCONE SECTTORUS PCERT and the boolean tracks by design, ENCL holds the certified-enclosure half of the spline layer and QUAD owns props/quad/, crates/geom-brep/src/edge_nurbs.rs is shared with SELECT and LATHE's open elliptic-cylinder stack edits it, the ratified contract for conics is the conic clauses of crates/geom-core/README.md Float rounding (Ev on PRs 7258 and 7523)]
---

**One curve's own representation, and what may be read from it.** Three
programs that each held one or two P1 rows are one here
(`docs/doc-ledger/conic-nurbs-and-isotail-merge-into-curve.md`):

- **Conics** (from CONIC). Every reading of where a conic is, is read
  from the point that the conic stores: one opaque position, one
  polynomial along a conic, the centre a datum that no decision reads,
  and a conic made from a conic a map that keeps its placement. What is
  left is the four mints that still store a centre that can run off, and
  the readers that still take the centre as a position.
- **Splines** (from NURBS). The spline, net and fit doors in `geom-core`
  and `geom`: one home for each piece of spline logic, and doors that
  refuse only for reasons that are the geometry's.
- **A spline edge's certificate** (from ISOTAIL). The plane × NURBS and
  NURBS × NURBS lanes of `edge_nurbs.rs`: what they refuse, what the
  refusal says, and what they log.

How two curves meet is CPAIR's.

Slate and order: `work/curve/plan.md`; narrative in `work/curve/log.md`.
