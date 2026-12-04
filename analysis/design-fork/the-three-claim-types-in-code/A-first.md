## For Ev

**Recommendation (likely).** Put the three claims in `geom_brep`, beside `Reach`, as concrete types with private fields, and let one module mint them: the module that is handed a reach and the thing it is held against, and works out every bound itself. No door that is handed a length, a lever or a `Margin` mints a claim. `geom_core::k_stats::decide_across` stays arithmetic on two lengths and returns a `Sign`.

**Premise corrections.**

1. *`decide_across` is not where extent claims are made* (sure). Its callers are section classifiers: they read a row about two carriers across slack. At least six of its doors pass a swing that is a rounding charge or an in-band term dropped earlier: the scoping's four, plus `pair_section::cones::read_across` (swing `2 · rounding_charge`, four calls) and `st_coaxial_tube` (`s + rounding_charge`). `intersect`'s `pn_apex_section` passes a tilt-times-lever number as the *datum*, so a floor decided there is still the kind of number the text says proves nothing. The false claims in the row are written elsewhere: `decide(Margin::levered(..))` and the both-bounds doors, at the face-pair door, the split, the dihedral and the corners.
2. *The asked question ("what does the door take so the bound is tied to the cover") is one level too low* (likely). Every site computes a proxy, a tilt times a distance, and the types would then have to say what the proxy proves. The text names the function itself: a point's stand-off from the other carrier. `geom::cover::Cover` already bounds it in closed form over a cover (`range_along` a plane's normal, `range_about` a line, a point or a torus core), and a point's stand-off is a closed form too (`torus_distance` does it today). A door that reads the stand-off needs no lever from its caller, so nothing is left to tie.
3. *Known points already exist and are thrown away* (sure). `BoundaryStations` (each edge's ends and middle), `face_witnesses`, `edge_midpoints`, and the samples behind `LeverBounds::below` are all points on the extent. Each is folded to a largest distance, and the point and side are dropped. The torus witness is one case of this, not the exception.

**The design, as a final state.**

*Terms.* A reach is held *against* a plane, a line or a surface: the text's "other carrier". A *bracket* is an interval that every stand-off over a cover lies in. A *pose* is a decision about two carriers at a scale (parallel, coaxial, tangent), which licenses a formula to divide on its definite arm.

- **Home.** `geom_brep::claim`. `geom-core` has neither covers nor carriers, and the lever bullet already keeps both in `geom_brep`. The levered readings below `geom_brep` that I read (in `geom::curves`, `unit_vec`, `rigid_motion`) are poses, so no claim site is stranded (likely).
- **A reach holds its known points.** `Reach` gains the points known on it, placed by its own constructors from the geometry consumed: a boundary vertex, and an edge's carrier read inside its span (ends, middle, samples, a stated run out of a corner along a line edge). `Known<T>` has no public constructor, so a reader holding a bare `Point3` cannot make one. That answers "who vouches": the reach's constructor, as it does for the cover.
- **What each holds.** `AllZero` and `AllNonzero` hold the `Reach` and the decided margin; `AllNonzero` also its side. `SomeNonzero` holds a `Known` point and what decided its stand-off past the band.
- **Mint of the All claims.** `claim::all(names, &reach, against, band)` returns `AllZero`, `AllNonzero`, or an in-band refusal. It takes the bracket in one of two forms, both computed from the reach it is handed:
  - the cover's own range of the stand-off against the carrier;
  - a datum, plus tilts each with the site its turn passes through, where the door multiplies each tilt by the cover's far distance from that site (the text's form; `carrier_eq::coincident_over_extent` already has this shape per carrier kind).

  It decides far row and floor together through `decide_across_reported`.
- **Mint of `SomeNonzero`.** `claim::some(name, &reach, against, band)` reads each known point's stand-off as a distance and returns the farthest one past the band on each side, if any.
- **Conversion.** `AllNonzero::at(known)` takes only one of the held reach's own known points, so the point is in the cover by construction. The result holds the floor, not a stand-off read at the point.
- **Use.** An All claim stands over a part only by `claim.over(&part)`, which checks that its cover holds the part's. This is what the cut ruling's graze and `SameCarrier::carried` lack today. A `SomeNonzero` stands over a reach that lists its point.
- **A reading that proves none.** At the two mints it is the in-band refusal, built as today's torus straddle is. Everywhere else it is a `Sign`, as now: `k_stats::decide*`, `decide_across`, `Margin::{levered, sagitta, …}`, and the both-bounds doors mint nothing. Their `Sign` is a pose's. Verdict types about an extent take a claim (`Two(SomeNonzero)`, `One(AllZero)`), so a `Sign` cannot be put in one.
- **The both-bounds doors.** `LeverBounds` with `decide_at_lever`, and `ReachBounds` with `decide_at_reach`, exist to serve a definite sign at the bound from below. Under the approved text that proves a claim only where it is a known point's own stand-off, and then `claim::some` reads it directly. So at every site that acts on an extent they are replaced: the bound from above becomes `claim::all`, and the bound from below becomes the point it came from. Whether any pose still needs them afterwards I did not establish.

**What it leaves possible.** A caller can state a wrong datum or tilt (a wrong formula). It cannot state a lever, a cover or a point. A new verdict type that holds a bare `Sign` about an extent is held only by review. A gate in the existing lever-gate idiom, pinning decisions of a levered margin outside `claim` with their reasons, is the backstop.

**Worked example: the row's strip probe.** A tool face 80 × 0.6 rests on a strip, turned 0.5ε per unit about the strip's side.
- Today: the sine times the ball's lever (about 50) gives 2.5e-8, the door reads `Apart`, and union refuses.
- Under this design: `claim::some` reads the tool face's vertices and edge middles against the strip's plane. The farthest is 0.3ε, which is Zero. `claim::all` reads the tool face's cover against the strip's plane as [0, 0.3ε], and the strip's against the tool's likewise. The far row is Zero, so the door returns `One(AllZero)` and the operation answers.
- Turned ten times harder, a far vertex stands past the band and the door returns `Two(SomeNonzero)` at that vertex with its side. Between the two it refuses in band.

**Text I would change** (all in the consumed-extent bullet).

1. "`SomeNonzero` [holds] its point and that point's stand-off" contradicts the conversion beside it. Reword: it holds its point and what decides that point's stand-off past the band, which is the stand-off read there or the floor of an `AllNonzero` whose reach holds the point.
2. "A reach holds its region as a cover and no carrier" lacks the points. Add: and the points known on it, which only its construction places. The session-box bullet already says a region is read "from inside off points known to lie on it".
3. Missing sentence: the claims are minted only where a reach is read against what it is held against. A tilt times a lever decided on its own is a pose of two carriers at that scale, it licenses a division, and it is no claim about the extent. The text says such a number "proves none of them" but not what it is, and the many sites that stay need that said.

**Alternatives.**

- *Generic claims in `geom-core`* (`AllZero<C>`, minted by `decide_across` taking a swing branded with its cover). One home under every crate. But `geom-core` cannot compute a bound from a cover, so the brand is the caller's word, which is the present defect with a type on it. It retypes eighteen calls that are mostly not extent claims, and a type parameter reaches every verdict. I would not.
- *Retype every levered margin so its decision is not a `Sign`.* This is stronger against a new false verdict. But a pose's sign is real (a side, the arm a division is licensed on), so a new type would rename it rather than remove it. It can be added later without reshaping the claims. Lean no.

**Confidence.**
- The recommendation: likely.
- `decide_across`'s callers are as described: sure for the eight doors I read; the rest not read.
- `Cover` has the range methods: sure. They are tight enough on a face's cover for a true `AllZero` to decide: unsure, not read. Where loose, the result is a refusal, never a false claim.
- Every later unit converts without reshaping: likely for the face-pair door, the split and line-edged corners. Unsure for the dihedral along a curved edge, which is the text's Open item.

## For the orchestrator

**Errors in the brief.**
- The brief says the base is level with main; the facts file's own fact 1 says it is 148 commits behind. I designed against the worktree.
- Problem 2's "four" callers is low: add `pair_section::cones::read_across` (four calls through one door, swing `geom_core::rounding_charge(..) * 2`). The facts file's "14 hold a `Reach` or ball (likely)" is therefore wrong by at least one door. I did not read `intersect.rs`'s other three calls, `torus_arms::signs_across`'s callers, or `locus`'s swing source.
- `intersect`'s `pn_apex_section` passes `Margin::levered(discr, extent).value()` as the datum and `apex_gap` as the swing. That is a class (d) number inside `decide_across`, which the scoping's S1 row classes as (a)/(b). It belongs on the row as its own finding; I filed nothing (read-only lane).

**What unit 1 builds under this design, moving no decision.**
- `geom_brep::claim`: the three types, `Known<T>`, an `Against` (plane, line, surface), `claim::all`, `claim::some`, `AllNonzero::at`, `over`, and test fixture doors.
- Known points on `Reach`. `Reach` is an enum with public variants, built at about 36 production sites (`Reach::Ball(` 11, `Reach::Region(` 2, `of_span` 16, `of_face` 7 by grep). Holding points means a struct around it or a field per variant: a shape change at those sites, no decision. `BoundaryStations::of_boundary` (6 sites) is the existing placer and can become the reach's.
- A stand-off that is a distance. `geom_brep::implicit_residual` is linearized (`(q² − r²)/2r`), not a distance, and reads larger than the distance outside a sphere or cylinder. `claim::some` needs the distance or a lower bound of it. `topo`'s `torus_distance` is exact and belongs in `geom_brep`.
- All claims cannot be minted over `Reach::Measured` or `Reach::Face`, which hold a caller's length and no region. `work/boxes/reach-readme-says-no-vouched-length-but-two-variants-are-one.md` and `work/oneround/reach-lever-from-reads-no-pivot-for-a-measured-or-face-reach.md` already cover those variants; the mint should refuse them by type.

**Dependence on the units in flight.**
- `sector-departure` moves `decide_at_lever` into `geom_brep::extent` as "the one both-bounds door" and adds `EdgeReach` (371 lines there). `turn-lever` adds `geom_brep::reach` (`ReachBounds`, `Levered`, `Acts`, `decide_at_reach`). Both are built on "a definite sign stands at the bound from below", which the approved text now says proves no claim. Under my answer they land as they are and mint nothing; the units that convert the corners and the dihedral then replace them at each site that acts on an extent. If either is still open when unit 1 starts, the cheapest point of contact is `extent.rs`, which all three edit.
- `turn-lever`'s lazy read of the bound from above maps onto calling `claim::some` before `claim::all`, which is why I kept two mints rather than one door returning the strongest claim. Its `Acts::ZeroAs` has no counterpart here and may need one: a consumer that acts on Zero and one sign alike.
- `verdict-use` is not in the clone. I assumed it leaves `PairVerdict` in `topo` with a payload a claim can replace. `PairVerdict` is `Copy` today; a claim that holds a `Reach` ends that unless the reach is shared (an `Arc`, or a borrow as `ReachBounds<'r, T>` does). I did not weigh those.

**Not checked.**
- Whether `face_cover_in` / `face_extent` covers give a tight stand-off range on a face.
- The scoping's S9 to S13: I assumed the offset doors and section classifiers are poses, from the facts file's descriptions and three sites read (`section_axes_tilt`, the spiric regime, `cylinders::decide_stance`).
- Whether every reach has a known point. A whole sphere or torus face has no boundary; the bounded-carrier constructor would have to place points itself. If that is unwanted, the conversion has nothing to convert at there, and the face-pair door's `Two` needs `AllNonzero` admitted beside `SomeNonzero` for such a face. That would reopen a settled name, so it wants a look before unit 1.
- Provenance: `git log -S` puts "holds what proves it" at `60558ec724` (2026-12-04), consistent with the brief's PR 8214. I did not open the PRs.

**Open points in my own answer.**
- The claim does not say what the stand-off is against; the verdict that wraps it does, as `PairVerdict` is of its two faces. A claim against one carrier used as if against another is not stopped by the types. I chose not to add it; a second designer may disagree.
- Corner readings need a signed stand-off from a line within a face's plane (which side), so `Against` needs a line-with-normal form. I did not design it.
- `claim::all`'s second bracket form trusts the caller's model (that the stand-off varies over the extent by these turns about these sites). It is the same trust `coincident_over_extent` carries today, moved behind one door.