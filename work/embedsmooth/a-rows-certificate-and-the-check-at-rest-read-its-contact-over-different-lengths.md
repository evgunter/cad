---
id: a-rows-certificate-and-the-check-at-rest-read-its-contact-over-different-lengths
kind: issue
title: A shared row's certificate and the check at rest read one junction's contact over different lengths, so a junction smooth at rest is refused at the certificate
status: parked
opened: 2026-12-23
priority: P1
cost: M
blocked_on: [10099, a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps]
---


`crates/geom-brep/README.md` (C7) says that one reader decides an edge's contact class and that every user of the class asks it. Two users ask it with different lengths:

- **The certificate**, `row_contact` (`crates/geom-brep/src/row_contact.rs`), levers both the crossing and the touch by the edge's own extent.
- **The check at rest**, check 4's fold, levers a touch by the wedge's reach, and a crossing by that reach folded with each wall's curvature arm.

**What goes wrong.** On a rod of four arcs, radius 10 mm and 1 m long, with one bulge off by 1e-9, the junction is smooth at rest. The certificate reads 1.7e-9 m there, in the band, and answers `NotTransverse`. Today a loft hides this by describing the junction on one wall instead, which is `a-lofts-junction-is-described-by-what-its-certificate-answers`; that row's census lists the bodies.

**What closes it.** The certificate asks with the length that check 4 asks with, from one place, so that the two cannot part again. That length changes when RESTFRONT's `check4-meter` lands (PR 9727) and in the build of `a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps`, and both users then move together. The rows to write are the census's rod and slot bar: certificate and check at rest answer alike.

Found by the census of 2026-12-23, by probes run on main `c0ebea16df` and with PR 9707 merged, alike on both.
