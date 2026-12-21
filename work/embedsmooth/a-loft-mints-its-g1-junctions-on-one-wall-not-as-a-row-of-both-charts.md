---
id: a-loft-mints-its-g1-junctions-on-one-wall-not-as-a-row-of-both-charts
kind: issue
title: A loft or sweep mints a wall-wall junction as one wall's chart image, never as a shared row of both charts
status: dispatched
opened: 2026-12-17
priority: P1
cost: M
design: true
---

Filed by the contact-reader lane (2026-12-17), from the check the reader's brief asked for before building.

**What the builders mint.** A loft's wall-to-wall strut is described as an iso of one wall's chart (`EdgeDescriptionSpec::iso(wall_key, …)` in `crates/sweep/src/loft.rs:1587`), and an interior section's rim as one chart's image (`EdgeDescriptionSpec::chart_image(chart, image)` at `crates/sweep/src/loft.rs:1268`). Neither is a `SharedRow` description. The only spline pair minted as a shared row is `topo`'s `seam_intersection` (`crates/topo/src/pcurves/mint.rs:590`), reached from booleans (`crates/topo/src/boolean/ops.rs:3966`) and splitting (`crates/topo/src/splitting/finish.rs:2671`); an analytic pair is minted as one by `geom_brep::analytic_shared_row` (`crates/sweep/src/swept.rs:1868`, `crates/sweep/src/blend/surgery.rs:6666`).

**Why it matters.** The contact reader's net identity (`crates/geom-brep/src/contact.rs`, C7) proves a tangency along a row of both faces' charts. Check 4's fold reaches it through the faces' own row images wherever both faces' pcurves are rows with the same net, whatever the description says. The edge certificate reads a shared row's contact only under a `SharedRow` description, so a G1 junction a loft or sweep builds certifies as one wall's chart image and its tangency is read by the fold alone.

**The question.** Whether a builder that knows its junction is a row of both walls' charts should state it as a shared row (D2's structural selector), so the certificate and the fold read one identity.
