---
id: a-fold-that-parts-the-walls-by-less-than-the-band-is-refused
kind: issue
title: A loft is refused for a fold beside a wall's point that parts the walls by less than ε
status: open
opened: 2026-12-30
priority: P1
cost: M
design: true
---


**What happens.** Beside a wall's point the turn reader lets a stretch go
where the sine's lean, times the width of the narrower wall there, is decided
to be within the band (`signs_past`, `crates/geom-brep/src/contact/change.rs`).
At the point the wall's direction as it stands is zero, so the lean has no
bound on the piece that holds the point, and that length never says so. The
reading then tells the fold, or leaves the turn undecided, and the loft
refuses.

The contact reader divides the vanishing factor out of that direction
(`AtAPoint::Limit`, `crates/geom-brep/src/contact.rs`), which bounds the lean.
Given to the turn reader too, these are left whole, at 1e-9, 1e-6 and
1.37e-12 alike:

| Row of `sweep` | the walls part by, at the turn | asks for |
|---|---|---|
| `a_fold_within_a_band_of_a_struts_end_is_its_vertexs`, 2 bands of a strut 1 up | 0.27 ε | folds |
| `a_fold_at_the_end_of_a_long_strut_is_refused`, 30 and 300 bands of a strut 900 up | 0.007 ε and 0.67 ε | folds |
| `a_turn_that_is_not_told_stays_whole_within_the_band_alone`, a side 0.12 wide | not worked out | undecided |

The first two are the lean times the narrower wall's width where the walls
cross, by the fixtures' own numbers. The same rows still refuse 30 bands of
the strut 1 up, where the walls part by 60 ε. So the turn reader keeps the
undivided direction (`AtAPoint::AsItStands`).

**What the refusal costs.** Seen on 2026-12-30 with the limit read by both:
of 288 wraps between regular polygons and circles and 280 lofts tilted about a
point on one outline, 14 that are refused would build, as undecided turns or
as pinched walls. They are a pentagon wrapped to a triangle turned by 0.3, a
pentagon to an octagon, and twelve circles tilted about a point on them. Each
passes the at-rest check, meshes closed and has the volume of its sections (for
the three at v-degree 2, with the middle section where the net has it).

**The question.** The sweep README ("Beside a vertex, an edge is left whole")
says that an edge is whole where "the walls are within the band of each
other", which reads as if these were. It also says that a fold is told from a
lean of about ten ε, and the rows refuse them. Which is meant? A body whose
walls pass each other by less than ε is right to within ε, so the
recommendation is to leave the edge whole there: the page's first sentence
stands, its lean of ten ε goes, and the rows ask for a fold that parts the
walls by more than the band.

**Read PR 11433 first.** It meets this from its own side: a strut whose round
walls become cylinders passes by 0.07 of a band there and stands, held by
`a_loft_whose_walls_pass_by_less_than_a_band_stands`, so the first of the rows
above changes there too (told by SECTARMS's orchestrator, and not read here).

**Done when** the page and the rows say one thing.
