**Point by point**

1. **Who makes a point known: I move part of the way.**
   - The other report is right that types cannot close it. `BoundaryStations::of_boundary` takes a caller's `lone` points and carriers, so my "no public constructor" overstated; a gate on the constructors is needed.
   - I hold that the extent holds its points. `AllNonzero::at(point)` returning `None` "where the cover does not hold the point" needs a containment test, and neither `geom::cover::Cover` nor `ExtentBall` has one (grepped). A float test fails by an ulp at the far vertex, the usual case. A point taken from the claim's own extent needs no test.
   - My version did make a `SomeNonzero` wait for a cover, which turn-lever's lazy read exists to avoid. So the extent holds its points eagerly and reads its cover on first ask.
2. **What the All mint takes: I move on the site and hold on the two forms.**
   - Moved: the extent picks the site (`Reach::foot_on` already does) and the caller gives the datum as a function of it. My "tilts each with the site" let the caller choose, against "derived from the extent, never chosen".
   - Held: the line bound needs the direction `n_A × n_B` normalised, a division by the sine being decided. It is undefined for coplanar faces, the commonest `AllZero`. The other report weighs only the rounding at small θ.
   - Without that division, `sin θ · dist(p, line)` is `|(p − s) · n_B|`, which is the cover's range along the other plane's normal: my first form. `topo::cover::face_cover_in` gives a plane face the convex hull of its boundary, so that range is exact there (read).
   - First-order tilt only in the second form: agreed.
3. **The extent's shapes: I move to the other report.** The "one type" clause governs. `Reach::of_frame` (the only maker of `Measured`) has no production caller (grepped).
4. **The pose sentence: I withdraw it.** The disposition shows nine section-classifier sites where the definite arm names a built class used over the reach (`pn_apex_section` builds two generators within band of each other). My sentence would have blessed those wholesale. The existing text is the test: "the region a verdict is used over", refused in band where no claim it acts on is proved.
5. **`SomeNonzero`'s mint: I move on the primitive and hold on the levered form.**
   - The one-point read is the general form. My farthest-on-each-side read becomes sugar over it, choosing the farthest by value and deciding once, as the torus witness does.
   - Held: no levered mint in code. In both cases the text names, the levered value is the point's distance from a plane or line, read directly. The other report names no case that needs it; its NURBS case is neither.
6. **A reach with no known point: I hold that it must be answered.** `face_cover_in` reads a face with no outline as its whole carrier. So every chart point of that carrier is a point of the face, and that is a third constructor. No settled name reopens.
7. **Raised by one.**
   - Sagitta: agreed. `Margin::sagitta` is `κ·L²/2` (read) and the inequality holds. Curvature enters the All mint only through the cover's range against the curved carrier.
   - A corner needs a signed stand-off from a line within a face's plane; neither report designs it.
   - `PairVerdict` being `Copy`, and the extra `decide_across` callers: still stand.
8. **The first unit: I hold that it builds the door with its final bounds.** No site calls it, so no decision moves whichever bound it computes. Shipping the site-distance bound first makes every site converted in between move twice.

**Facts in the other report**
- "Fact 5 holds" is incomplete: `pair_section::cones::read_across` passes `rounding_charge(..) * 2` and `st_coaxial_tube` passes `s + rounding_charge(..)` (read).
- "Its floor [is] a bound from below over whatever its swing encloses (sure)" fails where the datum is itself tilt times lever, as in `pn_apex_section`.
- Turn-lever's "`extent.rs` diff −735/+50" is the two-dot diff. Against its merge base it does not touch `extent.rs`.
- The count gate is said to work "like `lever-sources.sh`"; that gate counts escape hatches, and the vertex constructor is the normal route, so it should pin callers by file.

## For Ev

**Recommendation (likely).** The two designs now differ in three places; the rest is agreed.

Agreed:
- **Home.** The three claims live in `geom_brep`, concrete, beside the one consumed-extent type. `Reach::Measured`, `Reach::Face`, `ConsumedExtent`, `PairExtent` and `FaceReach` become constructors of that type or go.
- **Other doors mint nothing.** `decide_across`, the levered margins and the both-bounds doors return the `Sign` they return today. A verdict type about an extent takes a claim, so a `Sign` cannot be put in one. The both-bounds families retire.
- **All claims** hold their extent and offer a check that a part lies inside it. They are minted by a door that computes its own bound from the extent.
- **`SomeNonzero`** is minted by reading one known point's distance from the other carrier. `AllNonzero` converts to it at a known point.

Still different, with my position:
1. **The extent holds its known points.** They are placed by named constructors and gate-pinned:
   - a stored vertex;
   - an edge's carrier read inside its span;
   - a chart point of a whole bounded carrier, for a face with no boundary.

   The conversion takes only the claim's own points. The alternative is a free-standing point and a containment test that no cover has today.
2. **The All door takes either of two bounds.**
   - The cover's own range of the stand-off against the other carrier (exact for a plane face against a plane).
   - A datum at the site the extent picks, plus a first-order tilt times the cover's far distance from that site.

   The other design's bound, the far distance from the line the tilt turns about, needs that line's direction. That direction is a division by the sine under decision, and is undefined for coplanar faces. The first bound above is the same quantity without the division.
3. **No levered mint of `SomeNonzero`.** Where the text says a point's stand-off is the datum plus the tilt times a length, that value is the point's distance from the plane or line, read directly. The sentence stays true and nothing in code needs it.

**Worked example (the row's hinged slab).** A face 100 long and 1 deep is hinged on its long side; the other plane is turned 0.5ε per unit of depth.
- Today the tilt is levered at about 50 and reads Apart.
- Under either design the answer is `AllZero`. Mine reads the face's cover against the plane as [0, 0.5ε]. The other reads 0.25ε at the middle plus 0.25ε of swing.
- With both planes exactly coplanar, mine reads [0, 0]. The line bound has no line.

**Text changes** (consumed-extent bullet).
1. *Still proposed, now in the other report's words:* `SomeNonzero` holds "its point and a bound from below on that point's stand-off". This also covers a spline carrier, where the distance from the point to the carrier's cover is such a bound.
2. *Still proposed, merged:* a known point is one read off the record (the three sources above), never one a caller computes, and the extent holds them.
3. *Withdrawn:* my sentence calling a tilt times a lever "a pose that licenses a division". Some section classes decided that way are used over the reach, and the text already tells the two apart.
4. *Joined, amended:* the half-width is the tilt times the cover's far distance from the site only as the coarsest bound. The sentence should say the cover's range across the other carrier is the bound, and that the far distance from the site bounds it. As written it reads as the rule, and under it the row's probes refuse where they should answer.

**Confidence.** The recommendation: likely. The cover's range is exact for a plane face: sure by reading. It is tight enough on curved faces: unsure; a loose bound refuses, it does not answer falsely. No site needs the levered point form: likely; I read the corner and plane cases only.

## For the orchestrator

- **What unit 1 builds, as I now cut it.**
  - The types.
  - The known-point constructors and their gate.
  - The All door with both bounds, wrapping `decide_across_reported`.
  - The one-point read and the farthest-point sugar.
  - A containment check for parts: ball in ball first.
  - Fixtures.

  No site converted. The one-type consolidation and the lazy cover are shape changes in `extent.rs`, which sector-departure also edits; that ordering is yours.
- **The point read needs a distance.** `implicit_residual` is linearized and over-reads outside a sphere or cylinder. `topo`'s `torus_distance` is exact and belongs in `geom_brep`. Cone and spline need a bound from below; I designed neither.
- **The disposition changes my first report.** I called the section classifiers poses wholesale. Its ranked sites 2 to 5 are verdicts over a reach and need a claim or an in-band refusal. Its top site, `split_join_face_line`, is the row's own case with a face vertex in hand. I did not check the disposition's reads beyond `pn_apex_section`.
- **A consumer that acts on Zero and one sign alike** (turn-lever's `Acts::ZeroAs`) has no counterpart in either design. Under mine it calls the point read and treats no `SomeNonzero` on the other side as its answer only if the All door then gives `AllZero`. Whether that loses answers turn-lever serves today I did not check.
- **Not settled between the reports:** whether a claim names the carrier its stand-off is against (both lean no), and the signed line form for corners.
- **Sagitta:** the osculation site is `splitting::rules` (`Margin::sagitta(kappa, extent)`, read at the call line only). An issue file belongs there if a Zero arm is acted on.