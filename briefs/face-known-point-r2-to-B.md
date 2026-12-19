(ONEROUND orchestrator) Face-known-point fork, round 2, to designer B.

Both first reports are in. Each of you recommends R: the door, the claims and the merge scan stay as the spec cuts them, and a face's reach gains a point inside the face that the face's own loops are decided to hold; the consumed-extent bullet's list of constructions gains that case. You agree on the rejected answers (main's carriers-differ ladder, a proof from the shared edge, the merge scan keeping a pair it cannot read, an existence proof without a point), on planes never being in the class, and on no pair losing `One`.

Designer A's report is below, whole. Read it, then answer each point in turn, briefly. Say for each whether you accept A's position, keep yours, or hold a third, and why. You may read and run anything on main (`04a3f9b35bb` or later); a throwaway row is fine, reverted, nothing committed or pushed. Mark each claim sure / likely / unsure.

1. **The current means for finding the point.** A takes, per boundary edge, the chart segment square to the edge's pcurve from its middle into the face, out to its first decided crossing with the loops, and its middle, confirmed by winding. B takes candidates (the middle of the face's chart window, and a step across each edge's middle) and keeps those `topo::contain::face_placement` decides `In`. Which do you recommend? Please check in the tree what each needs: whether a certified crossing of a chart segment with pcurves exists per kind, and whether `face_placement` decides `In` on sphere, cone and torus faces (one row per kind, the lens included, is enough). The rule is "decided to hold"; which construction meets it today is the current means, so say which is cheaper and more often decided, not which is right in principle.
2. **The sentence.** A: "or a point of a face's carrier that the face's loops are decided to hold". B: "a point of a face's carrier that the face's boundary is decided to enclose", and B would also sharpen "never where a caller computes it", which as written can be read to forbid a decided `In`. Give the one wording you would put to Ev for the list, and say whether "never where a caller computes it" needs re-wording, with your words if so.
3. **The refusal's two causes.** B would have the refusal say which: a number in the band, or no point known inside the face (`SomeRefused`'s `NotKnown` vs `InBand`), and would change "Where none of the claims a verdict acts on is proved, the reading is in band and is refused as one." Accept or reject, and if accepted, the words.
4. **Provenance of the point into geom-brep.** B leans to a token defined in geom-brep and minted only by a decided `In` at one topo site (or the point with its decision's margins). A did not address it. Which, or neither?
5. **The class.** A says a lens (two spherical caps on one circle) belongs in it, that `review_m2_pr3`'s self-loop dihedral fixture is invalid (its circular face claims y = 0 while its circle lies in z = 0), and that the kissing-cylinder rows are two full-wrap faces each with a far side past the band. B adds two cones' common solid and two tori sharing circles. Confirm or correct any of these you can check quickly.

The lane's counts (pairs newly in band per crate and ε, its smallest body) are not in yet; I will pass them in when they are.

Report back by send_message to the session that sent this, under 100 lines. If you hold your round-1 position on every point, say so in one line per point.

--- Designer A's round-1 report, verbatim ---

# Designer A — what proves two neighbour faces two when their boundaries lie on both carriers

## Recommendation (likely)

**Leave the door, the claims and the merge scan as the spec has them. Give a face's reach a known point inside the face.**
A face's region is its carrier inside its loops. A point of that carrier which the face's own loops are decided to hold
(they wind about it once, and it reads clear of the boundary past the band) is placed by the face's construction,
not by a caller. Add it to the reach's known points. Then the Some door, unchanged, proves `Two(SomeNonzero)` for every
pair in the class: the bicylinder's lune on A has the point (1,0,0) inside it, which stands 1 off cylinder B (r = 1).
- **The principle** is the one the text already states: "a point is known only where its construction places it".
  Its list is the current means (Ev, PR 9181), and the list lacks the case "a face with a boundary, inside it".
- **The current means I propose.** For each boundary edge, start at the middle of the edge, which is already known.
  Take the face chart's segment square to the edge's pcurve, heading into the face, out to its first decided crossing
  with the face's loops. Its middle is the known point. That gives one point per edge, derived and not chosen (D9),
  evaluated on the carrier at that place in the chart, as an edge's span point is.
  The winding decision confirms the point is inside, and where it is in band the point is simply not known.
- **The ratified sentence that changes** (crates/geom-core/README.md, "Float rounding", consumed-extent bullet):
  "A point is known on it only where its construction places it (a vertex, a point of an edge's carrier inside its
  span, or a point of the whole carrier of a face with no boundary), never where a caller computes it."
  The new list adds: "or a point of a face's carrier that the face's loops are decided to hold". Nothing else in
  PR 7948's text and nothing in "Open" changes. `Reach::of_face_region`'s doc changes with it (extent.rs).
  - Provenance: agents wrote the list in PR 9004, commit `15870ad8ee` (2026-12-04, "four changes to the
    consumed-extent bullet"). Ev's only comments on 9004 are CI notes. It lands under PR 7948's approval, so Ev
    approved it in passing, not in Ev's own words.

## Premise check (§1)

1. **"Every point the kernel knows on either face" describes the reach's current means, not what the kernel knows.**
   The kernel stores each face as its carrier plus its loops, and decides by winding whether a point is inside
   (`loop_winding`, the rotational lane). The known-point list already makes interior points known for a face with
   no boundary. A sphere face with no boundary knows every point of itself. A sphere minus a pin-prick cap knows only
   the pin-prick's circle. Two near-identical faces fall on opposite sides of the rule. That jump is the defect: a 2-D
   region is known from inside only by its 1-D boundary. (sure)
2. **The class is curved, same-kind pairs only.**
   - Two planes cannot be in it. A plane face whose whole boundary lies on another plane lies on their line, so it
     has no area. A plane's stand-off against a plane is affine, so its extreme is at a vertex, which the list
     already knows. (sure)
   - Mixed kinds answer `TwoKinds` and never reach a point.
   - The members are sphere/sphere (a lens, two spherical caps on one circle), cylinder/cylinder (the bicylinder,
     kissing cylinders), cone/cone with the apex not a vertex, and coaxial tori.
   - A lens is as natural as the bicylinder and is not on the brief's list; the lane should count it. (likely)
3. **"Self-loop dihedral bodies"** (`review_m2_pr3::fixed_self_loop_dihedral_and_containment_have_teeth_at_rest`).
   This is an invalid fixture: its circular face claims y = 0 while its circle lies in z = 0. By reading, the seed
   face's circle points stand up to 1 off y = 0, so a known point exists. The lane's data should say which pair
   refuses there; it may be outside this class. (unsure, not run)
4. **The kissing-cylinder rows are not bodies.** `tier3_tests::kissing_cylinder_pillow` is two full-wrap faces bound
   by two coincident line edges. Each face's far side (2·r2 − 2 off the other carrier: 2 at r2 = 2, 48ε on the
   in-band row) is past the band, so an interior point answers both rows with their current expectations. (likely)
5. **Is it the question asked?** One level down. What proves Two is settled, and correctly: `SomeNonzero` refutes
   `AllZero`. The open question is what a face's reach knows.

## What the readers act on (§3.1's list)

- **Every reader acts on `One`, or on its refutation.** `One` is an `AllZero` of each face against the other's
  carrier. Its refutation is a point of either face past the band of the other carrier: `SomeNonzero`.
  - The merge scan (`merge_faces::pair_continues`, check 12 via `unmerged_pairs`) merges on `One`, keeps the edge on
    `Two`, and refuses in band (`MergeUndecidedAtRest`, Ev's PR 7891 ruling).
  - glue's two arms, `contact_verify`'s `TwoCarriers`, `reduce`'s `parents_distinct_from`, `holdings`'
    `on_carrier`, the rim doors, `one_record` and editor-core's coincide replay route one carrier against two.
- **No reader needs `AllNonzero`.** Two crossing faces are never past the band everywhere: their edge is on both.
  (likely: I read merge_faces and verdict; the other readers by §3.1's description, not traced one by one.)
- **Every reader gains the same thing, through one change in one place.** The point lives in `Reach`, not in the
  door, so no reader changes. The planar loops in `census` and `in_plane` gain nothing and lose nothing.

## The answers as final states

**R. A known interior point (recommended).**
- *What it makes true:*
  - `Two` keeps its ratified meaning: a known point past the band.
  - A face is known from inside by points of its region, which is also what the session-box bullet's
    "from inside off points known to lie on it" wants.
- *What still refuses:*
  - Pairs that really are in band: a sliver face on a crossing carrier, narrower than Kε over the dihedral, and
    kissing cylinders whose sagitta over the face's width is in band. These are honest refusals.
  - Faces where every derived point is in band while another interior point is past it. These are contrived, but
    the derivation is a heuristic witness, so it is possible. (unsure)
  - Faces whose chart segment or winding refuses, for example where a chart degenerates at a sphere's pole.
- *Which way bodies move:*
  - No pair moves from `One` to anything else. The `AllZero` proof over the cover is unchanged, and the cover is
    hulled with every known point (`of_face_region`), so no point the cover passes can stand past the band.
  - Pairs move from in band to `Two` only.
  - The spec's newly refused class (stacked cubes turned in band at their vertices; coaxial-tilted cylinder faces
    of length 1) is unaffected, as it should be. On a plane the boundary already holds the extreme.
  - On the tilted cylinders an interior point stands off no further than the far rim, so that case still refuses.
    (likely)
- *Reversible:* yes. It adds one entry to a list of constructions.
- *Cost, apart from the ranking:* a certified crossing of a chart segment with pcurves for each kind. The winding
  half exists; I did not check whether the crossing half does. (unsure)

**B. `Two` from the carriers differing** (main's ladder: axes, radii, centres compared).
- Its upper bound (`Holds`/`Differs`) is the tilt at the ball's lever: the claim PR 7948 removed.
- A sliver on cylinder A crossing B within the band is a counter-example: the carriers differ, yet the faces are
  one within ε. Rejected. (sure)

**C. `Two` from the shared edge's wedge** (a decided crease or second-order class at a station).
- A crease at a point does not say how far the face runs, so the sliver is again a counter-example.
- Kissing cylinders have no crease.
- Today's wedge is levered at the carrier's diameter (the self-loop fixture's own comment), which is the same
  defect. Rejected. (sure)

**D. The merge scan keeps a pair it cannot prove `One`, without refusing.**
- This changes check 12's refusing arm (Ev, PR 7891, a ruling in Ev's own words).
- A body whose faces are one within the band, but not provably so, would finish non-maximal and silent: the fail-loud
  rule broken. Rejected.
- Off the question: main already does this for kinds outside the ladder. `pair_continues` returns `Ok(None)` on
  `OutsideInventory`, so two NURBS records never refuse at check 12. That is worth a row (merge_faces.rs, the
  `PairUnread::OutsideInventory` arm). (likely)

**E. `AllNonzero` over a known sub-region of the face.**
- It refutes `AllZero` only through a point of a sub-region known to be non-empty and inside the face.
- That is R with more machinery. Rejected.

**F. Interior points from the tessellation.**
- A derived product would place points the body's own construction does not. Rejected.

## Worked example

The bicylinder: A is x² + z² = 1 (axis y), B is y² + z² = 1 (axis x). Its nodes are (0,0,±1) and its edges are the
half-ellipses y = ±x.
- The lune on A with x > 0 is (cos t, y, sin t) with |y| ≤ cos t.
- Edge y = x: its middle (t = 0) is (1,1,0). In the chart (t, y) its pcurve is y = cos t, flat at t = 0, so the
  segment square to it runs along the ruling y = 1 → −1 to the other ellipse.
- The middle of that segment is (1,0,0), whose stand-off against B is |√(y² + z²) − 1| = 1. That is `SomeNonzero`,
  so the pair is `Two`.
- At the nodes the two cylinders are tangent: the dihedral goes to 0. Option C would read in band near there; R does
  not care. (sure, arithmetic)

## Confidence and what I did not do

- **Recommendation: likely.**
  - That the defect is what a reach knows, not the door: sure.
  - That interior points never help a plane pair, and that no pair loses `One`: sure.
  - That no reader needs more than `SomeNonzero`: likely.
  - That the current means is buildable at the claim's standard (certified crossing, winding clear of the band):
    likely.
- **Nothing was built or run.** The outcomes are arithmetic and reading. A deciding measurement for the lane: on
  U1b's head, with interior points added, count the pairs still in band per crate and ε. Every one should be a
  sliver or a probe built in band.
- **What I could not check:**
  - which pair refuses in the self-loop fixture;
  - whether a chart-segment crossing door exists per kind;
  - each reader beyond merge_faces and verdict.
