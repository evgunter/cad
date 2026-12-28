---
id: an-off-anchor-reading-ends-four-ways-and-a-witness-off-the-anchor-is-dropped-silently
kind: issue
title: an off-anchor reading ends four ways, and a witness off the anchor is dropped silently
status: open
opened: 2026-12-19
---


Found in PR 9607's review (U15, the door's re-posing; both reviews). One
condition, a value read about the pose's anchor that lies outside the
anchor's reach (`ssi::pose::Anchor::snapped` or `snapped_box` answering
`None`), has four endings:

- a fitted carrier: `SsiError::UnsupportedCertificate { what: CARRIER_OFF_GRID }`
  (`crates/geom-brep/src/ssi/ends.rs:206`–`:215`);
- a cell's box: `LoopTubeRefusal::OffAnchor`, which ends as the kernel's
  defect (`crates/geom-brep/src/pair_section.rs:3807`, `:3841`;
  `crates/geom-brep/src/pair_section/spline_implicit/cells.rs:282`);
- a node frame: `NodeFrame::on_grid` answers `None`, and the node refuses
  as `Pinched { NODE_BOX }`
  (`crates/geom-brep/src/pair_section/spline_implicit/sweep/critical.rs:130`);
- a witness: `Box3::centre_and_reach_on` answers `None`
  (`crates/geom-brep/src/ssi/enclose.rs:129`), and its callers
  (`crates/geom-brep/src/pair_section/spline_implicit.rs:1026`,
  `crates/geom-brep/src/ssi/pair.rs:953`) drop the witness **silently**.
  A dropped witness is not fail-loud.

No in-box pair reaches any of them once the anchor is chosen over the
pieces (the reviewers' 144 far-pose rows met none; the unit rows reach
the snap's `None` only with a coordinate of 1e20 m). The ask: one
ending for the condition (it is the kernel's defect where the anchor was
chosen over the pieces read), and the witness refusing rather than
vanishing.

**Schedule**: after PR 9607 merges, as a oneround follow-on to U15; no
row is red on it, so it waits behind the track's reds.
