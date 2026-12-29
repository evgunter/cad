---
id: ssi
kind: program
title: SSI — the intersection search and its certificate: what is searched, how a branch ends, what each limb reads, and what it costs
status: active
opened: 2026-12-26
group: kernel/geom/ssi
prefix: ssi/
tag: (SSI orchestrator)
paths: [crates/geom-brep/src/ssi.rs, crates/geom-brep/src/ssi/*]
keep_out: [merged 2026-12-26 from SSIEDGE and SSIARITH (docs/doc-ledger/ssiedge-and-ssiarith-merge-into-ssi.md) - SECT SECTARMS SECTCONE LATHE and SCALAR all build on these files by design - what is owed is awareness while a lane is LIVE, so run scripts/work.py territory on your branch and say in the PR where the changes are coupled]
---
The search that finds where two surfaces meet (`geom_brep::ssi`) and
the certificate that every edge on a fitted curve carries. Its rows are
places where:

- the search is bounded by something that is not geometry, or ends a
  branch by where a step happened to land;
- a certificate proves twice what is proved once, or reads a number less
  carefully than it claims (an `f64` point read as an enclosure, a chart
  length read as metres, a lever read as a size);
- a budget, a ladder or a schedule is a constant that nobody asks the
  certificate about;
- a refusal names the wrong thing.

The design is C2 and C3 in `crates/geom-brep/README.md`. An earlier
program of this name closed on 2026-10-08
(`docs/doc-ledger/ssi-closes-into-three-successors.md`), and older text
cites its closed rows by `work/ssi/` paths that resolve at the SHA there.

Order: `work/ssi/plan.md`. Narrative: `work/ssi/log.md`.
