---
id: a-ring-composites-walk-leaves-its-cuts-on-the-record
kind: issue
title: The ring composite's walk leaves the readings of its cuts on the record, decided and open, so a box parts from a member that is cut elsewhere
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found beside `a-tangent-pairs-walk-leaves-every-cut-it-tried-open-on-the-record`, by reading and not by
a document.

`crates/geom-brep/src/curve_face/composite/walk.rs` bisects a span's distance from a surface, as
`half_angle::subdivision` does round a conic's turn. Its readings go on the record as it makes them
(`CompositeRead::PastTheBand` at each piece, `BracketBand`, `RootOn`). Where it cuts depends on the
box, so two members may record differently with one answer between them, and a piece that it could not
clear and cut again stays open though its halves settled.

`half_angle::subdivision` and the spline face's lines (`curve_face/line_patch.rs`) leave nothing of an
answer. A window holds what was left undecided on the way to it (`k_stats::Wanting`), and
`curve_face::cross::Standing` carries it to the refusal.

`line_patch.rs` and `spline_face.rs` keep windows beside what they went without in types of their own. One
type for the three walks would let a window be handed on in one way.

**Not measured:** a document that stops on it.

**Closes when** a closed box of a spline edge against a face records as its members do, by a row like
`a_closed_box_of_an_edge_and_a_face_reads_as_its_members`, which draws conics alone.
