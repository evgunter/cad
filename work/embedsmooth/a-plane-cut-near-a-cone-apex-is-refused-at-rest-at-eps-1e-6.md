---
id: a-plane-cut-near-a-cone-apex-is-refused-at-rest-at-eps-1e-6
kind: issue
title: A plane cut beside a cone's apex reads its rim's crossing inside the band at eps 1e-6, and the cut is refused at rest
status: open
opened: 2026-12-21
priority: P1
cost: E
design: true
---


**What happens.** `a_plane_moved_to_the_apex_band_plans_the_ellipse_it_cuts`
(`crates/sweep/tests/a_plane_moved_to_a_cone_apex.rs:85`) builds its
fixture by splitting a frustum with a plane whose discriminant is
`−1/256` and whose gap from the apex is `1/512` (`cut_frustum`,
`:48`). The ellipse the split mints, between the plane and the cone, is
read whole by the contact reader. At ε = 1e-6 every piece reads a
crossing of least sine about `0.0039` (the plane leans nearly along a
generator), levered at the walk's crossing arm `0.00188` (the cone's arm
beside its apex, `WedgeWalk::crossing_arm`,
`crates/geom-brep/src/edge_wedge.rs:904`): a margin of about `7.3e-6`,
inside the band `[1e-6, 1e-5]`, so no piece is decided down to depth 10
(`classify`, `crates/geom-brep/src/contact.rs:765`). With an unread edge
refused at rest, the split fails (`Join(Euler(DescriptionUncertified {
… ContactUnread { … contact_crossing … } }))`, `:70`); before that the
edge was left unmarked and the split built. At ε = 1e-9 and 1e-12 the
same margin is past the band and the row passes. Evidence: hosted probes
50698949851 (ε 1e-6, red) and 50698947215 (ε 1e-12, green on this
row), and the probe-print run 50701861536 on branch
`embedsmooth/unread-refusal-dbg2`.

**Why it is not a reader gap.** The crossing is real and the reader reads
it, at D1's lever, as a margin inside the band at this ε: the fixture's
geometry, fixed in metres, is at the band's own scale when ε is 1e-6.
Refusing it is what PR 9374's question 2 rules for an edge no means
decides.

**The question.** Whether the fixture should be scaled with ε (its gap
and discriminant stated in multiples of the band, so the cut stays past
it at every ε the gate runs), or this row should hold the refusal at ε
1e-6 as its expected outcome. Either changes what the row asserts.

**Done when** the row states its fixture so that it is green at every ε
the gate runs, with the reason in its doc.

