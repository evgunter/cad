# Split-wall fork, round 3 — designer A

Read-only; nothing run. I agree with B's round 2 apart from the wording in (1) and one addition in (2).

**(1) Within ε, not K·ε.** The bound on how far the face stands across from S must be decided Zero or of S's sign. An excursion between ε and K·ε refuses in band. My reasons:
- The claim says of each point "its stand-off is Zero or on side S". Each half is a band verdict, and no band verdict covers the stretch between ε and K·ε. A claim that let it through would say of a point something no reading of that point could say.
- Held to S and held to the other side, together, must be `AllZero`. At K·ε they would only give "every point within K·ε", which is not that claim.
- At K·ε the claim and its refutation (`SomeNonzero` across, past K·ε) would meet with no gap. Two readings of one face at slightly different levers could then flip between "held" and "refuted", which the band exists to prevent.

So B's "not past the band across" should read "decided Zero or on S". The claim is then the same sentence for both forks.

**(2) B's offset correction is right, and there is a second offset of the same kind.**
- The tilt bound is an interval about what the datum reads at the vertex, so the vertex's own stand-off from the plane is a term of it. The number decided is that offset plus tilt times far distance.
- The convexity step ("the wall lies inside its tangent plane") holds at a point of the carrier. If a vertex may sit off its face's carrier, its stand-off from the wall is a second term. I did not check whether a vertex is exactly on its carrier here.
- Both terms are read stand-offs, not rounding bounds, so PR 8299 is not touched.

**(3) Accept B's direction; R is the wall's own run along it.**
- **Direction.** The edge the cut would leave runs along `n_plane × n_wall` at the vertex. Across it, within the wall, is the plane normal's projection onto the wall's tangent plane, which is B's "direction the plane leans across the wall". So it is check 4's across-edge direction, not an extension of it.
- **Curvature.** `κ_rel` is the wall's normal curvature in that direction, not its greatest. A turn about a ruling reads `1/r`; a tilt along the ruling reads 0, where the parting is tilt times run.
- **No lean.** The parting is at most 0 in every direction, so it is a tangency and needs no direction. B is right.
- **R.** The cut face does not exist yet and will run as far as the material does, so the narrower run is the wall's: how far the face's region runs from the vertex along that direction, on the side or sides the face occupies.
  - Both outcomes are acted on (tangency refuses, a crease lets the cut go on), so R is read from below and from above, in band where the two disagree.
  - R only matters where the peak `sin θ/κ` lies past it, or `κ` is 0. (likely)
- **Limit to state in the clause.** This reads the wedge at the vertex only. The rest of the new edge is tier 3's to read, so the split's knife edge is an early refusal, not a guarantee.

**(4) Nothing else in B's round 2 is wrong in my view.**
- The D-hole row (`a_plane_along_a_reflex_flat_to_wall_edge_cuts_through`) does refute my round-1 knife edge. I had conceded the wedge in round 2 on a different example.
- I agree with: no default, no claim for a crossing wall, the in-band curved patch going with its material, the join keeping `wall_section`, and the named claim with the tilt bound as a second proof.
- I also agree with B's note that `edge_wedge` and the knife edge should call whatever one door check 4's meter gets. Neither of us found a function computing it in the tree.

Nothing of design is left between us. The one thing for Ev from this fork is the named one-sided claim, at ε, with the topo clause.

