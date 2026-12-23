# Designer A, round 1

## B's unverified claim: confirmed (sure, by reading the code; nothing run)

- A lens arc is an ellipse between two cylinders, so `contact::conic_reaches` holds and `decide_cover` reads the whole edge.
- The faces' sine vanishes at V, so the piece at V cannot be decided off zero. An arc can pass as `Crease` only through `end_read`.
- `contact_class` then returns only the sign and drops that reading.

So the reading exists, and tier 3 already refuses an arc whose closing doesn't decide. My round-0 "tier 3's half was never built" was too strong for the lens.

## 1. Where the fact comes from: I hold, with one concession

**Concession:** B's finding gives the cleanest way to detect the case. Along a shared crease the two corners overlap exactly where the faces close *folded* (outward normals opposed). I adopt that.

**Why the curvature itself should still be read at the vertex:**
- **The closing read answers a different question.** `end_read_factor` tries order one, then order two, and returns the same sign for either. At a lens, a sine that closes at order two means the relative curvature is zero at V: third-order contact. So "check 4 read the end" doesn't show that the tangency is jet-determinate. It would have to return its order and value too.
- **Composition covers only some shapes.** It needs a shared edge for one term and an edge tie for the other. If the two own edges leave along different rays, there is no edge tie at the far rim. If no edge is shared, there is no closing rate.
- **One formula covers all of them.** The relative curvature over the sector is `b₀(1−t)² + 2b₁t(1−t) + b₂t²`, with `b = 0` along a shared edge. `link::second_order::kind` already computes this from the two surfaces.
- **The code already says whose it is.** `contact.rs`: how the faces close there "is the vertex's to read, not the edge's".

**Cost correction:** `kind` is tied to the link's sectors and horns, so it can't be called as it stands. Extract its three-number form (`FaceBend::section`, polarised) into one function that both call. That is modest work.

**What would change my mind:** if shapes with at least one shared crease and a common far rim are the only ones a finished body can reach. Then B's composition is complete once the closing read returns its order, and it is cheaper. The two agree on every lens, so building B's first is safe if the fact is defined over the sector.

## 2. The text: I move on two edits and hold on the third

**I withdraw my item 3 legality clause, because it is wrong.** It required the curvature to leave zero across a shared edge at a decided rate. Take a plane tangent to a cylinder along a shared line. The curvature leaves zero there quadratically, yet that edge is a legal *end*. (`kind` has this exception.) I also drop my bullet edit as unnecessary, and take B's "of two edges or of two faces".

**B's sentence has a similar gap.** "Past the vertex they part across it at first order" is false on an end edge. "One number over the corner" is true with two shared arcs, but with one the rate across the edge varies over the corner.

**B's sentence does not cure the depth formula (sure).**
- Read across the edge, the second derivative is a constant μ, so the denominator is fixed. The numerator is not.
- The numerator is the largest first derivative *on what is shared*. Along the arc, at distance `b` from V, that is `μ·b`: the faces really do part at first order there.
- The depth is then `(μb)²/2μ = μb²/2`. With μ = 1/m that is 5·10⁻³ m on a cell reaching 0.1 m, against ε = 10⁻⁹ m. It is within ε only for cells smaller than about 4·10⁻⁵ m.

**The text must also say what is conceded.** `R` is not a depth, but the clause says "At order two the conceded distance is the depth". PR 8533's body told Ev that the lens concedes at most ε, unchanged. The clause never said how.

## Final recommendation (likely)

- **Tier 3** keeps one fact per vertex and pair of faces whose corners overlap in one tangent plane: the side, and the relative curvature. It reads them at the vertex with the shared three-number form. It refuses where the sign does not decide, and reports a crossing where it changes within the sector.
- **The question** looks the fact up and holds the side it proves to it. `pencil` and `arc_pencil` keep the factors' signs, `R` and the turn check, and lose every reading levered at the extent. Without the fact it refuses, as PR 9753 says.
- **PR 9903** reads this fact, not the edge tie alone.
- Land the fact and the switch together. Don't refuse lenses meanwhile.

**Exact text, `[topology.tiers]`:**

(1) Item 3, and again at "(an end, a tied vertex)":

> a **tied vertex**, of two edges or of two faces

(2) After "the depth is how deep they could cross beside it.":

> Where two faces also share an edge at the vertex, both hold its curve, so their relative curvature is zero along it: that zero is what they share. Their side is its one sign over the other directions their corners share, and where it changes sign there the faces cross. Where that edge is a crease, the faces part across it at first order away from the vertex, so no depth is read over a cell that holds the edge and the vertex. The offset of one face from the other's surface is read there as a product of factors, each zero on the face only on what the two share and each leaving it at order one. Each factor is decided one sign, and the distance conceded is how far the product stands from that offset, decided within ε.

This needs Ev's sign-off: its last three sentences change how a ratified clause reads a cell.

**What would change my mind on (2):** a reading of the lens cell that meets the depth formula as written, on cells of ordinary size.

Designer A
