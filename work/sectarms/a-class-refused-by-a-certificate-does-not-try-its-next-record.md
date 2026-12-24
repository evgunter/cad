---
id: a-class-refused-by-a-certificate-does-not-try-its-next-record
kind: issue
title: A class whose first spline record holds by the nets and fails by a certificate does not try its next record
status: open
opened: 2026-12-24
---

`[topo.one-record.refusal]` (`crates/topo/README.md`) says that every record
is tried, so that the order does not decide whether a class glues. For a
kept spline that is not so yet.

`one_record::mint` and `mint_across` choose the kept record on what every
scalar reads: for two splines, the nets' gap (`first_that_holds`). How far
each moved edge was from its own record is on its certificate, which only a
certifying scalar has, so `spline_cells_hold` reads it after the choice.
Where a cell then fails, the class refuses, and a later record that would
have held it is not tried.

What happens is a refusal and never a wrong body. It needs a class of
splines whose nets are within ε of the first record, an edge that is off its
own by enough of the rest of ε, and a later record nearer to that edge.

Trying the next record there is a choice made on what a certify half found,
which `geom-core`'s README rules out (DL5.3): a dual has no certificate, so
it would keep the first record where `f64` keeps the second. It needs each
edge's distance from its record as something that every scalar reads, or a
choice that the certifying scalar hands to the dual.

Found in the review of PR 10428.
