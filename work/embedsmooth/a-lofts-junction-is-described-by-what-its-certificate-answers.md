---
id: a-lofts-junction-is-described-by-what-its-certificate-answers
kind: issue
title: A loft states a junction on one wall where the shared row's certificate refuses, so an undecided class picks another description
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: embedsmooth/a-junction-is-stated-as-its-row
---

`state_junction` (`crates/sweep/src/loft.rs`) first states a junction as the row of both its walls. Where that description's certificate refuses (`ContactTurns`, `NotTransverse`, or an escalated `Transversality`), it writes the junction again as a curve of one wall. So a certificate's verdict selects a construction, which `crates/geom-core/README.md` forbids in those words.

**What goes wrong.** Over a box of parameters the class may be undecided where the `f64` witness decides it. The box then builds another description than its witness, and the leaf is lost. At one scalar, an undecided class passes with no finding.

**What closes it.** The junction is always stated as the row that it is by construction. An undecided or mixed class is then what the certificate says: a typed refusal, or an escalation over a box. Some lofts may build today only through the fallback, so take a census first (`sweep`'s loft rows, the tour's lofts cell, klein, the ducts, the teapot): which bodies reach the second write, and by which of the three answers.

Found by a designer weighing C7's rule on two copies of one row (PR 9843's question). Read, not run.
