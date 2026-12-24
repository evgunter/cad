
**Verdict: NOT-MERGEABLE-AS-IS.** I found no crossing solid passed as `Embedded`. The false `Crosses` remains on two kinds of valid solid the body says are fixed or doesn't mention.

All runs: head 2ef08883cb4, f64, ε 1e-9, `embedded` with `geometric` (tier 3) passing first, unless said.

## Findings

**MAJOR 1. Whether a face counts as "beside the seam" or "across" depends on which half-edge its loop starts at; the wrong case still reads a false `Crosses`.** `crates/geom-brep/src/props/quad/cover.rs:258-291`. Sure, demonstrated.
- `loops` comes from `Lift::read`, which starts at the loop's anchor. An edge on the seam may be stored at `u = 0` or at `u = 1`.
- If the face over `[0.5, 1]` is anchored at its seam generator (stored at 0), it lifts to `[-0.5, 0]`. `before` is then true and the "beside" branch is skipped. The window is `[-0.75, 0.25]`, with the seam inside it.
- On the PR's own `CORNERED` wall, cut (0, 0.5): `Crosses`, stations `(-1.16e-10, 0)` and `(0, 0)`, 7.4e-10 m apart. That is the error the body says it fixed.
- Built through the public operators only: `mvfs`, `mev`, `mef`, with the seam generator as the **last** `mef` (`mef` anchors both loops at the new edge). It reproduces in `u` and in `v`. The other face is `Embedded`.
- On the PR's fixture, moving the anchor alone flips the verdict: 3 of 4 anchors give `Embedded`, 1 gives `Crosses`.
- By inspection, the same path also refuses such a face where it needn't: when the net doesn't repeat (unequal weights, period 1.1).
- The row passes only because `walled` happens to anchor its faces elsewhere.

**MAJOR 2. A seamless wall still reads `Crosses` across the seam, and nothing says so.** `crates/topo/src/clearance.rs:6356-6362`. Sure, demonstrated.
- Take the plain barrel wall with no generator: one face with two winding loops, between the two caps. Tier 3 accepts it.
- `boundary.closes` is false, so the window stays the whole domain. Answer: `Crosses`, stations `(0,0)` and `(1,0)`, distance 0, in both channels. This is exactly the title's defect, on the simplest closed wall.
- The comment "an outer loop that winds bounds no part of the cover" explains the branch but not its result.
- The body's "Each such face is now read `Embedded`" and its refusal list both omit it. No tracker row this PR touches mentions it, and the P1 row's "every face alone … is `Embedded`" doesn't hold here.
- It needs at least a typed refusal and a row.

**MINOR 3. A one-face wall cut once off the seam is refused, undisclosed.** Sure, demonstrated.
- Wall over `[0.3, 1.3]`, its generator a wrap edge used twice by the face. The window is right, `[0.3, 1.3]`.
- It answers `Uncertified { Departure }` at its own generator, for both periods, both channels, and also cut at 0.
- The body and the new P1 row speak only of *two* faces of one wall. The row's title and its "Done when" would not cover this solid.

**MINOR 4. `witness`'s point door can have a row.** `crates/topo/src/cell_region.rs:254-265`. Sure, demonstrated.
- `chart_clearance` is `None` where a face uses an edge twice, so the one-face wall above reaches that door.
- `witness` at `(1.2, 0.4)` answers `Inside`. With the cover reading undone it answers `Undecided`.

**MINOR 5. More branches have no row than the body names.** Likely: demonstrated for the mutant, by search for the missing rows.
- *The `lapped` branch of the motion path* (`clearance.rs:6487`). I found no row that reads a lapped face through a motion. With the branch undone, all four across faces I tried refuse ("does not refine"). As written it is right: the moved net matches the moved wall to 2.6e-14.
- *editor-core's `closest_pair`*. The only change to editor-core's tests is a signature, and I found no closed spline wall there. So "one of the three places … has no row" looks like two of three.

**NOTE 6. Stale statements.** Sure, inspection.
- `Window::record`'s doc (`clearance.rs:5836`) says two windows on one record hold one `surface`. A lapped face and its neighbour now don't. Its only reader is the sphere path, so nothing breaks today.
- `chart_cover/repeated.rs`'s header names two readers, the volume and the mesher; the clearance engine is a third. `laps.rs`'s list of `named`'s readers omits `eval_at_in_cover`.
- `cell_region` and `Stations` still say "stored chart" without the cover.

**NOTE 7. `held_past`.** Sure, inspection.
- Its bounds on position, `S_u`, `S_v` and `S_uv` check out. The widening also covers `S_uu`, which the doc doesn't claim.
- "Its partials are enclosed" fails between a rounded knot and its exact place at a C⁰ or C¹ knot. It does no harm: the repeated net is the same surface, reparametrised.

**NOTE 8. CI on this head has three red jobs.**
- Lint fails on `breakpoints-by-hand`, `knots-f64-interim` and `system-libm-calls`. The named sites are lines this PR didn't write, so they look like main's.
- The kernel job fails its cost bar on two `part_distance` tests, because this PR edits that file. Main's slow list already names one of them.
- The demos job is red; I didn't trace it.
- Clippy and rustdoc on this head should be seen green before merging.

## The brief's claims, checked

1. **Window holds the face:** yes in every case tried, including both channels closed at once, faces lifted several laps off, and a full lap off the seam. The remaining strip, under one band's zero, is what main leaves too. Which window is chosen is MAJOR 1.
2. **Repeated net:** 24 windows of a torus net closed both ways, at 58×58 stations, over periods that round. The worst miss was 8e-17 (rounding of the comparison); the widest box was 1.1e-13.
3. **No crossing lost:** walls crossing beside the seam, on one side of it, and right at the window's two ends (stations 0.6001 and 1.3999) all read `Crosses`. No false `Embedded`.
4. **False crossings:** MAJOR 1 and 2. Besides the engine, I found one reader of stations past the domain, `closest_pair`; it is right by inspection.
5. **Band:** with a gap of ε/4 asked at finer bands, a face across the seam is refused and one inside the domain is `Embedded`. At a coarser band both are `Embedded`. Faces ending on the seam failed tier 3 with that gap, so they weren't tested.
6. **`ring_decks`:** the rule reads right. A winding outer loop gives the empty map, which leads to MAJOR 2.
7. **Analytic and open charts:** unchanged by inspection. The extra cost is a few comparisons; closure is asked only near a domain end or for a face with rings.
8. **Slow list:** all ten topo rows are slow, so `window_of`'s new branches and `ring_decks` have no fast row. Window-only rows would be cheap, and one over loop anchors would have caught MAJOR 1.
9. **`Band`:** the argument is reasonable, since closure is a decision. `face_in_cover`'s doc is readable, but "beside" and "across" are defined on a lift whose lap it never says is arbitrary.

## Ratings

- **Idiom and structure: 3/5.** Good reuse of the volume's net, but the main classification hangs on an arbitrary gauge.
- **Test quality: 3/5.** Strong net rows and named breakages; the solids come from one builder, so one anchor order.
- **Honesty of docs and comments: 3/5.** Unusually frank about weak spots, but "each such face" is untrue and two gaps are missing.

## Style

- **Q1 (likely):** `quad/cover.rs` and `chart_cover/repeated.rs` each have a `repeated_u` and the same "net over the touched laps" shape. This PR adds a third user with its own choice of laps (`face_in_cover`, `trim_in_cover`, `chart_over`). **This matters most:** three copies of "which laps does a face touch", and only the new one also asks which side of the seam it is on.
- **Q3 (sure):** `a_face_beside_a_corner_at_the_seam_is_embedded` can go red, but its builder leaves out the failing case. The class: every row here takes the anchor its builder gives.
- **Q4 (sure):** `Window::record`, NOTE 6.
- **Q5 (sure):** the test file's header says a face beside the seam "stops short of its other side". That is true for some anchors only.
- **Q7 (unsure):** `face_in_cover` returns `Option<FaceInCover>` holding `Option<net>`; three named cases would read more easily. `ClearanceLaneOf::windows` is `windows_at` with `None`, and both now carry the band.
- **Q2, Q6, Q8:** exercised, nothing further.

## Not checked

- ε other than 1e-9; the `Interval` lane end to end.
- A solid across both seams at once (net only); walls with a collapsed side past a rounded seam.
- A cap crossing the wall at the seam: tier 3 refused every body I built.
- editor-core and the demos, not run; the PR's own rows, not rerun; its mutation claims, repeated only for `witness`.
- The base's answers on my new bodies: not run, inferred from its whole-domain window.
