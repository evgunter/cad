---
id: a-face-limb-two-reading-clears-a-carrier-on-the-other-nappe
kind: issue
title: The edge certificate's limb 2 on a cone face can clear a carrier lying on the other nappe: a part whose nappe lever refuses reads √|f|, the double cone's distance
status: closed
opened: 2026-11-21
priority: P2
cost: M
closed: 2026-12-24
branch: oneround/nappe-beside-its-apex
---


Found by SECTCONE's `the-search-certificate-reads-limb-two-through-the-edge-reader` lane (PR 7350), 2026-11-22. It predates that PR.

`pcurve_cache/projected.rs` `Meters::certified` (its apex reading, `Meters::apex_root`) reads a cone part whose nappe lever is not certified positive by `√|f|`. Here `f` is the canonical composite `cos²α·ρ² − sin²α·z²`, which vanishes on BOTH nappes, so `√|f|` bounds the distance to the double cone, not to the face's nappe. A Face reading (`Limb2Locus::Face`, the nappe taken from the window's middle) of a carrier lying on the other nappe can therefore clear. The lane's first version of the double-cone row did, at 1.2e-8.

**What would close it:** a Face reading's apex part bounds the distance to its own nappe, or refuses. Pin a carrier on the opposite nappe that the Face reading must refuse.

**How far it reached.** On main the edge's own door certified a ruling run
`1.1` ε, `35` ε and 1 mm past the apex, as the section of the cone and a
plane through its axis. In a body, a cone notched along a ruling with the
notch's tip past the apex, the edge certified alike, and tier 3 then refused
the body by the apex lying inside an edge. So on that body the false
certificate did not reach a finished one.

**Closed.** A nappe's part is read by `Meters::nappe_reading`, which
reads how far a part's foot is behind the apex with its distance from the
nappe's line, so an edge that runs onto the other nappe reads its distance
from its own
(`limb_bound_rows::a_ruling_run_past_its_apex_is_read_from_its_own_nappe`,
`limb_bound_rows::a_nappes_reading_is_over_its_parts_distance`,
`a_slit_tip_past_the_apex_is_on_the_wall_only_within_eps` in `topo`).

**What stays open.** The nappe is the window's middle's, so an edge that lies
wholly on the other nappe is read from that one and certifies
(`work/pcert/a-cone-faces-nappe-is-the-edge-middles-so-an-edge-on-the-other-one-certifies.md`).
Check 4 has this row's shape for an image that ends at the apex
(`work/pcert/check-four-divides-by-a-cones-lever-with-its-foot-behind-the-apex.md`).
