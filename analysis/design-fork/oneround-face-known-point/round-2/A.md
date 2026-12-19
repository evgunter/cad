(DESIGNER A, face-known-point fork, round 2)

I ran one throwaway test row on main at `4e37c73435` and reverted it. Nothing was committed or pushed.

**1. How to find the point: I take B's construction, and drop mine.**
- **Mine has no door to stand on (likely).** No certified door crosses a chart segment with an analytic face's edges. The face door (`contain::curved_face_containment`) reads sphere, torus, cylinder and cone regions in closed form (`sphere_region`, `torus_region`, `ruled_region`) and says "Nothing is read in a chart there". I found no chart-segment crossing in `pcurves`, `chart_region` or `geom-brep`. Mine would need a new door for each kind.
- **B's rides a door that already exists and decides `In` on every kind in the class.** I measured it with `contain::face_placement` on main, at `Band::linear(Tol::witness())`:

| face | point | reading |
|---|---|---|
| sphere cap (`sphere_cap(0.5)`) | south pole | `Trim(Some(In))` |
| sphere cap | north pole | `Out` |
| **lens** (that cap; the rim disc's carrier swapped to a unit sphere about (0,0,1), so both faces are spheres through one circle) | lower cap at the south pole | `In` |
| lens | upper face at (0,0,2) | `In` |
| lens | upper face at (0,0,0) | `Out` |
| cone cap (`cone_cap(0.5, 1)`) | point at mid-height | `In` |
| cylinder | — | B's bicylinder row (B measured it) |
| torus | — | the committed row `section_cert_rows::an_l_shaped_torus_face_reads_its_notch_not_its_hull`, which reads `In` on torus faces bounded by meridian and parallel arcs |

  So the door decides `In` on all four kinds (sure). It is cheaper (sure) and more often decided (likely: no extra crossing has to decide first).
- **Candidates:** B's, the middle of the face's chart window plus a step across each edge's middle. The rule stays "decided to hold". Build them lazily, only after every boundary point has read Zero.

**2. The sentence.** The one wording I would put to Ev:
> A point is known on it only where what places it proves it there (a vertex, a point of an edge's carrier inside its span, a point of the whole carrier of a face with no boundary, or a point of a face's carrier that the face's region is decided to hold), never on a caller's word.
- **Why "region … decided to hold" (sure).** On a sphere a boundary "encloses" both of its sides, so B's "encloses" is ambiguous there. My "loops" leaves out the face's sense. It is the region, sense included, that picks the side: on the lens's upper face, (0,0,2) reads `In` and (0,0,0) reads `Out`.
- **Yes, "never where a caller computes it" needs new words (likely).** B is right that a decided `In` is computed. The principle under the clause is that what places a point proves it is there, and nobody vouches for it. My words say that with "what places it proves it there" and "never on a caller's word".
- B's point that the fourth case generalises the third is right too. The third could fold into the fourth, but I would keep it: it costs nothing.

**3. The refusal's two causes: I accept B's (likely).**
- **They have different recourse.** "Tighten ε" helps a number that lies in the band. It cannot help a face where no point is known.
- **Today's sentence would merge them again,** although `SomeRefused` already keeps `NotKnown` and `InBand` apart.
- **My words:**
> Where none of the claims a verdict acts on is proved, the reading is refused: in band where a number it read lies in the band, and unread where no point it needs is known.

**4. How the point reaches geom-brep: a third position (unsure; any of the three is reversible).**
- **A decided `In` travels with the point.** `KnownPoint` says how it was placed (vertex, edge span, whole carrier, inside), and the inside case holds the containment decision's `Decided` margin, the way every claim type holds what proves it.
- **Why not B's token:** geom-brep cannot name topo, and Rust cannot limit a constructor to one crate. A token minted at "one topo site" is therefore held by a gate (`known-point-fence.sh`) whatever form it takes.
- **What carrying the proof buys:** the proof rides with the point to every reader and into any refusal, so nobody has to trust the call site.
- **Vertices should move to the same form.** B's off-question note stands: today they go in as bare points under a reason string, which is the "caller's word" the sentence forbids.

**5. The class.**
- **The lens is in it (sure, measured above).** Both faces are spheres, their whole boundary is the one circle, and each face decides `In` at a point well inside it.
- **The self-loop fixture is invalid and not in the class (sure, by reading).** In `review_m2_pr3::fixed_self_loop_dihedral_and_containment_have_teeth_at_rest`, the circular face claims y = 0 while its circle lies in z = 0, and the test itself expects `PlanarBoundaryResidual`. The seed face, on z = 0, holds circle points up to 1 off y = 0, so a known point exists. Whatever refuses there under U1b is outside this class; the lane's data should name the pair.
- **The kissing rows (likely).** `tier3_tests::kissing_cylinder_pillow` builds two faces, each wrapping its whole cylinder, bounded by two coincident edges on the kiss line. Each face's far side stands 2·r2 − 2 off the other carrier: 2 at r2 = 2, and 48ε on the in-band row, which is past Kε at K ≤ 48.
- **B's two cones' common solid: confirmed in part (likely).** The kernel's cone cap holds its apex inside and makes it no vertex (`cone_cap`'s own doc: "none of its boundary reaches it"). Two such caps on one circle therefore know no point off the circle; my run reads `In` inside the cone cap.
- **B's two tori sharing circles: plausible; I did not check it.** It is the series `torus_pair_witnessed` already followed, from vertices to edge middles.

On every other point of round 1 I hold my position.
