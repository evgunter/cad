Designer A — fork a-spline-wall-cut-in-two

## Recommendation (likely)

**Two faces on spline surfaces are one surface exactly where one of their stored nets holds the other face within ε over that face's region, decided from the values by a margin like every other coincidence. No rule special to splines.** That is DESIGN [coincidence.door]'s existing sentence ("Several faces become one only where some record they wear holds, within ε, every operand cell … That record is kept and none is fitted … Two distinct records at rest are two surfaces"), applied to a net. What is missing is only a *bound* for a net, not a principle.

Three parts:

1. **The ladder gains a spline description: the net itself.** Today's means of the bound: where two nets are one parametrisation (same degrees, knots and weights, up to the rectangle's reversals and transposition), sup‖F−G‖ ≤ max‖ΔPᵢⱼ‖ over the control points, by the partition of unity. Zero glues; in band refuses; anything else is *not shown*, and the pair goes on to the transversal reading it has today. (A large control-point gap is not proof the surfaces are apart, so it is never read as Distinct.) For a net read twice the margin is identically zero as a polynomial, so the lint is quiet with nothing added. The general form of the same bound (G's trimmed region carried into F's chart by a certified projection) is frontier and refuses by its own name.
2. **The readers do nothing new in kind.** The glue door decides the pair once (`Continuation` for aligned senses, `Rest` for opposed), and crossing, sector, join, merge and tier 3 read that class and measure nothing: topo README C4 ("A pair is decided once, where it is glued … every later step reads it from there and measures nothing") and the one-sided-cover clause ("An edge that lies in the surface … the question is whether the two faces are one surface, and that has its own door"). Stops 1 and 4 are both that door having no answer. The merge then lands the class on one record, and tier 3's check reads keys (`pair_continues`' one-key rung already continues a same-record spline pair inside one body).
3. **A wall that is a plane is stored as a plane** (likely, separable). The loft picks its wall's form at the mint: a lane choice in [verdicts.consumers]' sense, under [one-way]. Extrude already emits `Plane` for the same body. The degree-1 slabs then wear plane records and the ordinary join merges them, which is what Ev's 1b on PR 5913 asked for.

## Premise check

- **Confirmed, run:** halves of a loft united refuse in both orders at ε 1e-6 with `SplineCrossingUnsettled { why: Floor }` (stop 1): a degree-2 barrel cut along, and degree-1 prism and frustum cut across. The halves' wall faces hold the *same `Arc`* of the net (2 of 3 walls on the along cut, 4 of 4 across), so "same net, different trims" is exact.
- **Corrections to the brief.** (a) "Cut with a plane" is not `topo::split`: that refuses every loft (`CurvedBooleanUnsupported { kind: Nurbs }`). I cut by intersecting with a block. (b) My barrel cut *across* refused at the cut itself (`SplineCrossingUnsettled`, Floor), before any union; that is a separate defect, not this fork. (c) The degree-1 prism is geometrically a box, and cut-and-unite refuses on it: evidence for part 3.
- **Framing: partly rejected.** "What does the kernel hold of two faces on the same spline surface" has a ratified answer already; the texts do not pull apart in principle. One agent-written sentence states a gap as a rule. And the slab case is not the same question: two slabs' nets do not hold each other (each face lies outside the other net's domain), so by [coincidence.door] they *are* two surfaces unless they wear a description that covers both, which a plane does. Its fix is at the mint, not in the ladder.

## Ratified text I would change

1. `crates/topo/README.md`, "What else tier 3 asks": **"Two splines are never decided equal from their values."** Provenance: [ev] PR 7891, agent-written caveat inside ruling 1 ("spline records are never decided equal by value, so the loft's per-segment walls are not read"), listed as a sub-question; Ev's answer was "1 and 2 sound good", the sub-question unanswered. Approved in passing, not asked for; and Ev's own words on PR 5913 ("how does this case differ from other cases where we do merge coplanar faces?") point the other way. Replace with: *"Two faces on spline records are read as any pair is: one surface where one net holds the other face within ε. Today a net holds only a face on a net of the same parametrisation. Not yet: any other pair is unread and is not reported (row link)."*
2. Same file, `[topo.one-record.token]`: **"Where no bound exists, as for a spline, it refuses."** → "Where no bound exists it refuses. Today a spline record's bound is its control points', for a cell on a net of the same parametrisation."
3. `geom-brep` `carrier_eq::INVENTORY` doc ("A face on any other kind (a spline…) has no description to compare") follows the code.
4. `docs/DESIGN.md`: nothing. [coincidence.booleans] already says "a split's halves meet structurally, so … `h1 ∪ h2` glues it", on "a union … glues where an arm exists for the carrier pair". The spline arm is the missing arm. (Provenance of that sentence: I traced it to the 2026-12-23 prose pass `ea39c4180` and the fuller wording before it, not to its PR.)
5. For part 3, the loft's design page gains "a wall whose net is a plane is a plane". I did not find a ratified sentence against it. PR 5913's ruling was that the construction cuts at each section and the one join merges; this keeps both.

## Why it is right in meaning

- [intent.geometry]: "a coincidence decided Zero glues whether or not it was intended. A body is the same whatever intent was stated." So the reading must be on values; lineage may only quiet the lint.
- C2's identity lemma already covers splines: "A spline is rational by pieces, so this holds one knot span at a time." One net read twice agrees on every span.
- "None is fitted" and "two distinct records at rest are two surfaces" give the tier 3 check its meaning for splines without a new rule: mergeable means *a kept record holds both*. A smooth seam between two different nets is legal, as the C¹ cut's seam is.
- It makes `(A ∩ B) ∪ (A ∩ C)` and a body cut and rejoined come out as A, with A's faces, independent of history ([intrinsic.contingent], maximal faces' "unique complex").

Worked example. A barrel loft, wall net N, cut by x = 0.1 and united. Today: an edge of half 1 on N is walked against half 2's whole N, lies in it, floors. Proposed: the glue door reads the two wall faces' nets, same structure, max‖ΔP‖ = 0, Zero, `Continuation`; the crossing stage reads the edge as on the surface; the cap pair on x = 0.1 is `Rest` by the plane ladder and goes; the merge mints its token because N holds both faces, keeps half 1's record, and the cut edge and its two vertices join away. Result: the original faces.

## Alternatives

- **Identity by key, pointer or content hash across operands.** The `Arc` is shared, so it would work on this case. Wrong: a placed or mirrored copy has different bits (census README: "Two copies of one part have descriptions whose bits differ"), two lofts built apart on the same sections would not glue although their values coincide, and bit-identity as a coincidence test is what [verdicts] bans ("no bit-equality, which would be a predicate with no margin"). It is fine as a shortcut that returns the same answer the margin would, never as the rule.
- **Keep "never decided equal" as the rule, and teach the stages to pass an abutting same-net pair without a verdict** (e.g. through `spline_known`'s shared rows). The result keeps the cut edge, so a body remembers that it was cut; stops 1 and 4 need to know the sheets coincide anyway; and it works only where the cut is an iso row.
- **The ladder reads a planar net as a plane, the store keeps a net** (the tracker row's "canonical form"). The merged face then has no kept record that holds it: slab 1's net does not cover slab 2, so a plane would have to be fitted, against "none is fitted". And a plane keeps two spellings.
- **A general same-surface reading for any two nets first** (reparametrisation, degree elevation, knot refinement, analytic continuation past a domain). It is the general form of part 1's bound, and I state the principle so that it fits; but nothing in the tree needs it, and continuation past a domain contradicts "none is fitted". Frontier, refused by name.
- **The loft emits merged faces itself.** Ev ruled this out on PR 5913 ("only one of these can be standard").

## Open points and limits

- Knots and weights are compared as structure, not by a margin. Under a symbolic scalar a loft's knots may depend on variables; for one net read twice they are identical. If a case arises where two nets' knots differ by rounding, the bound should be taken after refining both to the union knot vector rather than by widening equality. unsure; no case found.
- Part 3 at a twisted or scaled degree-1 loft: coplanarity of four corners is a margin; in band takes the net. Cylinders from lofted arcs are the same principle and frontier.
- The same-surface lanes downstream of the glue (the arrangement of two trims in one spline chart, the merge's act on a spline class) I did not read in depth: each may be unbuilt and should refuse by its own name. Stops 2 and 3 I did not examine.

## Ran / read

- Ran (main at the fork branch, f64, ε 1e-6, one probe test in `sweep`, since removed): four lofts cut by block intersections and united both ways; `topo::split` on the same four; `Arc::ptr_eq` and value equality of the halves' nets. Results above.
- Read only: DESIGN [verdicts], [coincidence], [topology]; topo README C2, C4, one-record, tier 3; `carrier_pair.rs`, `carrier_eq.rs` inventory, `merge_faces::pair_continues`, `reduce::parents_distinct_from`, `spline_known.rs`; PRs 7891 and 5913 with all comments; the COINCIDE row.
- Confidence: part 1 principle sure, its current means likely; part 2 likely (read, not traced through every stage); part 3 likely; the provenance of the tier 3 sentence sure.

Tree is clean; nothing pushed. Available for reconciliation.
