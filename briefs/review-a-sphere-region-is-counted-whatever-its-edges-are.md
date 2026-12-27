# Review: PR 11763, a sphere's region is counted whatever its edges are

Tier: **single, full**. A count that was dropped in silence now refuses, so a sound body may be refused newly; and it
stands between a turned body and a wrong volume.

- Branch `scalar/a-sphere-region-is-counted-whatever-its-edges-are`, frozen head `266489e32b`, merge base with main
  `deb9561035e`. Row: `work/scalar/a-turned-sphere-face-with-an-edge-that-is-no-circle-is-not-counted.md`; brief of the unit:
  `briefs/a-sphere-region-is-counted-whatever-its-edges-are.md`.
- Code: `region_cover_by_area` (`crates/geom-brep/src/props/quad/rotational/region_cover.rs`, was `torus_cover.rs`),
  `read_seam_regions`, `seam_refusals` and `cover_by_area` in `crates/topo/src/props.rs`, `region_cover` in
  `crates/topo/src/props/quad_lane.rs`, check 6 in `validate.rs`.

## Claims to falsify

1. **No sound body that main builds is refused.** The lane compared 113 random bodies at ε 1e-9. Go where it did not:
   ε 1e-6 and 1.37e-12; a gap between the faces in or under the band beside a long rim (a rod of a few ε in radius, a
   sliver, a tool that touches the ball along a curve that is no circle and removes nothing of it, so that the gap is
   *zero*, which reads `Unresolved` here and passed in silence on main); a region in three pieces of which one is thin; a face
   whose boundary touches itself; a hole tied to a pole by a piece of the seam (PR 11362's body); balls in a union, an
   intersection, and as a void; an imported ball in lunes (`step-import`, foreign pcurves). Compare builds of main and head.
2. **No turned body passes that main refuses**, and the row's do not pass: every subset of the faces, all three ε. The torus
   beside it: PR 11325's second review found that *two* faces that close the whole surface across a rim with no gap claim it
   once under either bit (`briefs/reports/review-2-pr-11325.md`). Is there such a sphere region here, and what is said of it?
3. **The circles' reading is taken where it reads, and says the same as the areas.** Where both read, compare
   them on many regions, right and turned, one pole inside, both and none. A disagreement matters whichever is right.
   `times` differs between them by design: is any caller or message wrong by it?
4. **A lune through both poles has the area of its own bit**: the half sphere for an odd turn about the axis, corners in the
   band of a pole, two corners at one pole, a pole inside the face, a lune wider than half a turn.
5. **A refusal of the census is now reported where it was dropped.** Which refusals can that be (`Escalated`, budget, unread
   chart, `QuadratureUnsupported`), and on which sound bodies that main builds? At `Interval` and `Sym` as well: the
   count is not exercised there by any body, so read what the door says when the lane is absent.
6. **The torus's answers are unmoved**: `a_torus_is_claimed_once` whole, slow rows as well, on both trees, and the
   renamed decisions (`RegionClaimRead`) keep their messages, k-lint names and places in the census.
7. **`EnteredFaceQ::enter` reads round 0 with the entry**: is anything read twice, or skipped by check 7 that it must read?
   Time a whole Boolean suite, not one ball.
8. The two rows of the refused spheroid and of one face turned alone: does tier 3 still name what the lane says?

Mutants beside the lane's five: the refusal reported as over-covered; the areas asked first; the pole count of a face
off by one; `whole` of the other surface. Style lane on the whole diff and the PR body.

Do not review the merge with PR 11325; that is done when the second of them lands. Report as `reviewer-common.md` says. A
sound body that is newly refused, or a turned one that passes, is sent at once.
