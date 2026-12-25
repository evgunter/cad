# Fixes: the rest of a closed surface (PR 11121), and what goes to PR 11137

The review is `briefs/reports/review-pr-11121.md`: APPROVE-WITH-FIXES. On a torus, a sphere, a spindle's sheet and a spline closed both ways, 1,500 random pairs and 600 ringed faces read right, and 9,234 readings are wrong with the question taken out. Its probes are on `scalar/review-the-rest-of-a-closed-surface` @ `8b7432db3a8` (`crates/topo/tests/rv.rs`).

**The frozen head is released.** Your `-fixes` branch goes to the PR's branch. Do section 1, run what it names, and tell me the head: I merge at once.

## 1. PR 11121, before the merge

- **Finding 1**: done on `703729b7cc2`. The body names it: one face that is a rest, asked against itself.
- **Finding 3**: a spline closed both ways, as a row. With such a spline taken for open every row stays green, and 1,920 of the reviewer's readings go wrong. Take the ring of `rv.rs` (an octagon's control polygon in both channels) into the PR's own row file, for a patch against a rest elsewhere, inside the hole and across the edge. It is red with the spline arm of the question off.
- **Finding 4**: the user's sentence is false for a washer whose hole is stored as the outer loop. Something like "a face on a closed surface lies outside what its outer boundary bounds, which the check cannot yet read as a region", in the three places that say it (the finding's text, the variant's doc, the module doc).
- **Style 5**: the ringed case asserts the refusal by name, and not only what the answer is not.
- **Style 6**: the gate row's table says of each kind whether its surface closes, and no list of names beside it.

**Rows to write** (search first):

- **The rest of a closed surface is not read, it refuses** (finding 6): CHARTTAIL's slate. P2, and say why it is not P1: in the fast sets of `topo` and `sweep` one pair outside this PR's own rows meets it, and no finished body does. It holds finding 5 as well: which of two faces is named first can pick `Escalated` or `RestOfSurface`, and `one_record_overlap` stops at the first and goes on from the second.
- **`work/sectarms/a-point-query-on-a-spline-chart-closed-both-ways-stops-on-its-work-cap.md`** (finding 2): whoever lifts that cap has to read the sense in the same change. `Trim::place` counts a ray's crossings and never asks which side the face is on, so for a rest it says `In` of the hole; the census then has *no finding* for a rest and a patch that share an area. The cap is all that stands before it. Name the other readers that take the trim for the face: the mesher's spline arm (`crates/mesh/src/trimmed.rs`, "unchecked"), `none_within` and `farthest_inside`, the ray test in `solid_contain.rs`, `boolean/slit.rs`. Two of them were read and the rest only searched: say so. And correct the comment in `census.rs` ("is a certificate on either path"), which is not so for a spline's rest.

**Runs**: `chart_region::`, `pole_slit_tests::`, the PR's rows and the new one, the rows that pin refusal text, clippy on `topo`. No other run: your 7,562 of 7,579 stands. The 15 on main go on beside it and hold nothing up.

## 2. PR 11137 (its review runs; on its `-fixes` branch)

It rewrites `ScaledFace::build`, so these go there and not into PR 11121:

- **Style 1**: `if uv.sense == AGAINST { outer.reverse() }` spells out the rule that `geom_brep::polygon_orientation` calls itself the one statement of. Ask it (`PolygonOrientation::of_face`).
- **Styles 3 and 4**: "closed surface" has two meanings under one name (`geom_brep::props::closed_surface` has no spline; `seam_gate`'s list does), and the gate hands the fact on as a bare `bool`. One name for each, and the fact asked of the surface at the place that needs it, or a type that says what it is.
- **Style 8**: "on an open surface the other side has no end, so no face is it" is a premise. With `SenseInverted` on open surfaces it is now enforced: check that the text says what the code does.
