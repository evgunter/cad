# Review: a corner on record clears the touch, and not the wall

Common brief: `briefs/reviewer-common.md`. Tier: single, FULL. The PR number, the frozen head and the base are in your prompt. The base is PR 11106's branch (a rest whose area does not read is recorded; its review is `briefs/reports/review-pr-11106.md` where it is there): review only the difference. Row: `work/scalar/a-vf-record-defers-a-whole-curved-face-pair-at-the-backstop.md` (P0). The rule is DESIGN `[topology.records]`: "Touching is always recorded", "a meeting with no record is never blessed".

## What it does

The census's backstop (`census.rs`, `backstop_face_proximity`, arm 1) reads the pairs of faces of two solids that no exact sweep takes. A pair with a planar side was passed over whole as soon as one vertex of the other face was on record against the plane. So a wall that left its recorded foot and came back through the plate, or touched it a second time, was called sound. That shortcut is gone. In its place, where something of the wall `W` is on record on the planar face `F`, `census/stands_on.rs` asks whether `W` stands on the outward side of `F`'s plane `P` and touches it on record and nowhere else (`touches_as_recorded`):

- `W` is compact, so each connected part of it within the band of `P` holds a least point of the height, on `W`'s boundary or at a critical point of its carrier;
- the boundary: every edge's least height is decided above `P`, or on record (a vertex, an edge, or an edge of a seat);
- the carrier: the crest toward `P` (`carrier_crests`) is above, off the face, or on its boundary; the lowest ruling and the lowest circle, which are critical along a curve, have arms of their own (`ruling_between`, `circle_between`);
- a spline's inside and a spline edge: the Bézier cells, each clear by its control heights or by its rise in one channel, halved down to the band and up to `MOST_CELLS` (`rises`).

Anything else refuses as before (`Undecidable::MayOverlap`). With it go the corners and joints that PR 11106 asked for only to clear a wall (`Declared::stands_a_wall`, `brings`), so a seat's faces alone are enough.

**Known, and not a finding:** a wall that goes below `P` *beside* `F` (a hook, a clamp over the plate's edge) is not cleared, since the height is read over the whole plane. The PR body counts those that main accepted. A second PR reads the section of the wall with the plane for them. A self-touch inside one solid is nobody's arm here, and is traced after this lands.

## Claims to falsify

1. **No body whose wall meets `F` off the record comes back sound.** This is the P0. Attack it scene by scene, with nothing on record, the seat, its corners, both, and whatever the census asks for until it asks no more; both orders; turned out of the axes. Every kind of wall (cylinder, cone on either nappe and through its apex, sphere, ring torus, both spindle sheets, spline, revolved spline), and every way back: through the plate, to a point, along a ruling, along a circle or part of one, to a corner, across an edge between its ends, inside a face with no edge near.
2. **The least-point argument itself.** Is there a least point on neither the boundary nor a named crest: an apex that is no vertex, a pole, the seam of a closed chart, a crease of a spline, a chart side that closes to a point, a lone vertex, a wall with rings, a wall that is a whole closed surface? `crests_toward` names *one* point of a circle for a direction along the axis: is its reason (`carrier_crests`'s doc) still good here, where the band and the record come in?
3. **The band.** A Zero is a height within one zero. A part of `W` within that of `P`, joined to a recorded corner, is taken for that corner's touch, however wide it is: a cylinder of a large radius, a cone or a spline that leaves the plate at a tiny angle, a wall tilted by 1 to 10 ε over a metre. Say what is passed there, how large, and whether the kernel calls the same thing an area elsewhere. In `Cell::one_way` a coefficient of minus one zero counts as nought: build the deepest dip that passes.
4. **`rises`.** The two ways a cell answers, the four sides (`Smooth`, `Crease`, `End`), and the corners. Check `one_way` by brute force: random nets of degree 1 to 5 by 1 to 5 in both channels, random signs, a dense sampling of the height and of its least inner point. The same for the rational rise (`h′w² = H′w − Hw′`), with weights from 0.01 to 100. `sides_along` calls a knot of multiplicity `degree` or more a crease: is one of `degree − 1` smooth enough for what is claimed? `chart_ends` calls a chart open where its two sides are apart *somewhere*. A side that the trim window cuts is an `End`: is it, with a window from `Trim::of` that is short by a rounding?
5. **The record is the wall's own.** `Held` holds a vertex, an edge or a seat's edge. A record against another face on the same plane; one whose vertex stands on `F`'s boundary; an edge recorded that lies only partly over `F`; a stale one; a seat found and not recorded. Does any of them let a touch through that nobody is asked to record?
6. **A sound body is not newly refused.** The PR body has the count over the fast sets. Go past them: a dome on its rim whose cap is one face, a whole ball at one point, a half torus on two rims, a bell, a cup upside down, fillets that run out tangent into the plate, a lofted or swept leg, a leg with a spline outline; radii from 1e-3 to 1e3; three ε. For each refusal say which arm refuses, and what a user could record or change.
7. **The findings.** What does a user see now where the wall comes back: is the pair named, is the sentence true, does its recourse lead anywhere? `Stands` and `Unread` on the search's record: compare the decision log between the two trees on a few bodies that both accept.
8. **Time.** Up to 4,096 cells for each spline edge and face, in every pair with something on record. A lofted body on 1 to 40 legs, a net of 50 by 50, a wall that comes within a few ε of the plate and never touches it. Beside the whole of `validate_pseudomanifold`, before and after.
9. **`Interval`, `Dual` and `Sym`.** The reading at a box, and at a dual the base's answer.
10. **PR 11106's rows** that recorded corners and joints beside a seat, and now do not. Does the record that an operation *writes* still hold more than is asked, and is anything read by it later (a blend that carries contacts, a second operation)?

## Style

`docs/prompts/reviewer-style-lane.md`, by path. In particular: `stands_on.rs` beside the readings that part two faces (`face_pair`, `stand_clear`) and those of `cover.rs` that bound a height (`face_support_along`): is there a second copy of one rule? `spline_trim::curve_cells` and `Side` live in two modules that name each other. The long comments of arm 1 that the change left standing: are they still true?

## Runs

The lane ran the fast sets and its count. Do not repeat them. Run what bears on the claims, on both trees where a verdict could differ (a target directory for each worktree), and mutants: each arm of `touches_as_recorded`'s match to `true`, `one_way`'s four sides and four corners one at a time, `Crease` for `Smooth` and back, the window's `End`, each `None` in `edge_held` and `trough_held` to `Some(true)`. Three ε (1e-9, 1e-6, 1.37e-12) for whatever you add.
