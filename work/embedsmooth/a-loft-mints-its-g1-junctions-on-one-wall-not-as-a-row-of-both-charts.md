---
id: a-loft-mints-its-g1-junctions-on-one-wall-not-as-a-row-of-both-charts
kind: issue
title: A loft or sweep mints a wall-wall junction as one wall's chart image, never as a shared row of both charts
status: closed
opened: 2026-12-17
priority: P1
cost: M
design: true
closed: 2026-12-20
pr: 9677
branch: embedsmooth/loft-shared-row
---

Filed by the contact-reader lane (2026-12-17), from the check the reader's brief asked for before building.

**What the builders mint.** A loft's wall-to-wall strut is described as an iso of one wall's chart (`EdgeDescriptionSpec::iso(wall_key, …)` in `crates/sweep/src/loft.rs:1587`), and an interior section's rim as one chart's image (`EdgeDescriptionSpec::chart_image(chart, image)` at `crates/sweep/src/loft.rs:1268`). Neither is a `SharedRow` description. The only spline pair minted as a shared row is `topo`'s `seam_intersection` (`crates/topo/src/pcurves/mint.rs:590`), reached from booleans (`crates/topo/src/boolean/ops.rs:3966`) and splitting (`crates/topo/src/splitting/finish.rs:2671`); an analytic pair is minted as one by `geom_brep::analytic_shared_row` (`crates/sweep/src/swept.rs:1868`, `crates/sweep/src/blend/surgery.rs:6666`).

**Why it matters.** The contact reader's net identity (`crates/geom-brep/src/contact.rs`, C7) proves a tangency along a row of both faces' charts. Check 4's fold reaches it through the faces' own row images wherever both faces' pcurves are rows with the same net, whatever the description says. The edge certificate reads a shared row's contact only under a `SharedRow` description, so a G1 junction a loft or sweep builds certifies as one wall's chart image and its tangency is read by the fold alone.

**The question.** Whether a builder that knows its junction is a row of both walls' charts should state it as a shared row (D2's structural selector), so the certificate and the fold read one identity.

## Closed

The loft states each wall–wall junction as a shared row of both walls' charts where the two nets hold it value for value and neither wall collapses across it (`one_row` in `crates/sweep/src/loft.rs`). That covers each strut, which is the column `pin_strips` shares, and each line rim of an interior section at v-degree 1. The certificate certifies each wall's image and reads the contact through the net identity: a smooth junction reads touching, a crease reads crossing. On the demo lofts at `f64`, every wall–wall edge is a shared row:

- the lily's lens blade: 2 crossing tips;
- the Klein loop: 8 touching junctions;
- the projectbox square coil: 4 crossing corners;
- the projectbox round coil: 4 touching joints.

`a_lofts_arc_junction_is_one_row_of_both_walls` pins the description. The pcurve mint leads a shared row's schedule with its image (`nurbs_iso_derive` in `crates/topo/src/pcurves/mint.rs`), as it leads a wall seam's with the neighbour's column.

Four kinds of junction keep one wall's image:

- A strut whose nets hold the column in other weights. This is recorded on `a-shared-row-whose-charts-hold-different-nets-reads-no-touch`.
- An interior section's arc rim. This is filed as `a-shared-row-on-iso-arc-images-is-not-read-by-the-net-identity`.
- A junction on a wall that collapses a side across it (a pinned corner). The shared row refused on the pinned-corner lofts (`pinned_corners_build`), so `one_row` keeps those junctions on one wall.
- A junction whose shared-row certificate refuses with a contact it does not read (`state_junction`). At a dual or `Sym` scalar this includes every smooth junction, filed as `a-smooth-shared-row-is-not-read-at-a-dual-or-symbolic-scalar`.

No other builder mints spline wall–wall junctions: the path sweep's analytic walls already rest as shared rows (`swept::rest_shared_row`).

Two pins moved by rounding: the lens blade's volume and pad (`a_lofted_lens_blade_certifies_its_sign`), and the twisted approx loft's re-attach threshold for `d = −D` (`offc_r1_probes`). The `+D` value holds bit for bit. The approx re-attach fixture now measures and reads a shared row's images on both walls (`crates/sweep/tests/common/approx.rs`).
