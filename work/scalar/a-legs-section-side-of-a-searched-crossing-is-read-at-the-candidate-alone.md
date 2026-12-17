---
id: a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone
kind: issue
title: A leg's section side of a spline edge's searched crossing is read at the candidate's point alone
status: closed
opened: 2026-12-03
closed: 2026-12-14
priority: P1
parent: a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge
pr: 9176
branch: scalar/a-legs-section-side-reads-every-candidate
---


Found by the two reviews of PR 7746 (their m2 and F4), which named the reader; filed by that PR's fix pass, 2026-12-03. BY-INSPECTION: no fixture was built, and no answer was seen to flip.

`crates/geom-brep/src/curve_pair/on_surface.rs`, the `keep` closure of the edge-against-leg reading (near line 1358): each meeting of an edge with a leg's plane is kept or dropped by the side of the leg's section its point stands on (`curve.section_of(point, row, band)` or `section.of_its_own(point, row, band)`), decided at the band. For a meeting a search proposed the point is the candidate's, handed out by `Place::decide(|_, point| ..)`, and the meeting is handed on as `OnEdge::Inside { t: m.place.value() }` with `m.place.point()` beside it (near 1367 and 1387).

A spline edge's crossing of the leg's plane is the ring composite's proposal, and it states its reach (`Proposal::along`). The section's bound is a place along the edge's carrier, so a candidate elsewhere on the stretch that reads ON can stand on the other side of it: `Positive` (kept, sided), `Zero` (kept, on the bound) and `Negative` (dropped) are three answers the candidates of one crossing can give, and the reader gives the proposed one's. This is the unit's defect at a reader the unit did not reach: the door hands the reach on (`Proposal::along` is public beside `Place::decide`), and this reader does not ask it.

What it needs: the section's side decided for every candidate within the reach (a margin from `section_of` to decide `chord − reach` and `chord + reach` on, as `Along::decide_every` does for a span end), or the refusal (`Unsettled::Reach`) where it is not; and a row, a spline edge crossing a leg's plane shallowly within its reach of the leg's end. Circle and oval sections read across their surface and are likely robust; the half-plane sections and a cone's mirror decision on height read position along the edge.

Also on this reader: a conic's bisected root, which states no reach, is read here on the candidate alone like every reader of that door (`work/splice/a-bisected-conic-root-and-a-lines-spline-chart-cell-are-stored-with-no-reach.md`).

*2026-12-04:* that sentence does not hold. The reader crosses a leg's plane, and a conic's and a line's crossings of a plane are closed forms, so no bisected root and no line × chart cell is proposed here: only the ring composite proposes on this reader (the comment at `on_surface.rs`'s `keep`, PR 8161). The row's subject, the composite's stretch, stands.

*2026-12-13, measured on the base `4c9c76dfd` (PR 9147's head):* the reader read `m.place.decide(|_, point| section_at(point))`, the candidate's point alone, as the row says. At `f64` a fixture whose two adjacent bracket scalars read different sides was built (`crates/geom-brep/src/curve_pair/section_side_rows.rs`): a straight spline edge whose parameter runs over `[10⁹, 10⁹ + 1]`, so one scalar of its parameter is `2.4·10⁻⁷` m along it, crossing a cylinder generator's plane `2.5·10⁻⁸` m from the axis. The candidate alone reads the mirror half and the meeting was dropped; the bracket's other scalar reads the generator's own half. At `Interval` every composite bracket of the rows is a stretch to `Place::decide_each` (`work/scalar/an-interval-crossings-bracket-is-a-stretch-at-every-reader-of-every-candidate.md`).

*2026-12-14, on PR 9147's final head `4f4c808c5`, merged into PR 9176:* the reader reads a joined end's meeting at the end's own point alone, as the unit's brief kept it ("a joined end's meeting is read as now"). On 9147's final head a shallow crossing at an end the band reads ON is joined with its band bracket (`Closing::Joined`), which 9147 says a reader takes as the vertex's answer only by reading the whole bracket, never by default. A probe at this reader over the `ci` profile of `geom-brep`, `topo` and `sweep` (11 072 passed) found six readings of a joined meeting a search proposed:
- `torus_region::tests::a_crossing_beside_a_spline_end_is_never_lost` (4);
- `sphere_region::tests::a_crossing_beside_a_spline_end_is_never_lost` (1);
- `sphere_region_spline_rows::a_crossing_joined_to_the_vertex_by_a_shallow_run_is_the_vertexs` (1).

All six were steep brackets of adjacent scalars whose every reading agreed with the end's (`Positive`). No shallow joined bracket reached this reader. A joined band bracket here would be read at the end alone, so the gap stands only for that case, unbuilt. The face reading's version is 9147's P2 design row `a-joined-shallow-bracket-wholly-inside-the-face-refuses`.

*2026-12-14, closed by PR 9176:* a leg's section side of a searched crossing is read at every candidate of its bracket (`Place::decide_each`), and a reach that holds two sides refuses as a window over the candidates. A joined meeting is still read at its end's point, as the unit's brief kept it. No built fixture brings a shallow joined bracket to this reader; that case is on `a-joined-shallow-bracket-wholly-inside-the-face-refuses`. A kept crossing's place along the leg is `a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone` (PR 9241).
