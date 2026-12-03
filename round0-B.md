# Designer B, round 0 (verbatim)

## For Ev

**Recommendation (likely):** read the lens with an identity the two carriers already satisfy (the "pencil product" below), not with a new second-order machine. The one design choice in it is yours: whether to accept a new, explicitly stated concession. That concession is a ball about the node of radius about **√(band/κ)**, where κ is the rate at which the two faces' curvatures differ. Every tangent node that the identity does not cover refuses with a typed reason that names the tangency. If you won't accept that concession, the answer is option B: every lens refuses with that same typed reason.

**Terms used below**
- **Lens:** at a node, two faces of one solid lie between the same two shared arcs and touch the common tangent plane at the vertex V.
- **Carrier:** the surface a face lies on. F₁ and F₂ are the two carriers' implicit functions.
- **P₊ and P₋:** the planes the two ellipse arcs lie in.
- **Band:** the coincidence tolerance (about 1e-9 in the node rows).

**Premise check: four corrections**
1. **Below √(band/κ) of V, no reading can part the lens.** Sure. The faces are only κr² apart at distance r from V. Grow one cylinder's radius by δ ≤ band, keeping the stored arcs: both faces then contain the curve z² − y² = 2δ, which is not the shared arcs and runs √(2δ) from V. So a body that tier 3 accepts within its own tolerances can have the lens faces truly cross there. The f64 rounding of a turned pose alone makes this about 1e-8, already wider than the band. The kernel already resolves nodes only to √band: `work/sectarms/an-edge-within-root-band-of-a-tangency-node-…` measures seams building only from about 2·√band off a node. Every answer therefore either concedes that ball or refuses.
2. **The trace's f₁ − f₂ is the reading, not a dead end.** Likely. For equal cylinders with meeting axes, F₂ − F₁ = ((a₁−a₂)·w)((a₁+a₂)·w) exactly in any pose, where a₁ and a₂ are the axes and w = p − (the meeting point). That is P₊·P₋, the two ellipse planes. On face₁, F₁ = 0, so F₂ = P₊P₋. "One sign on both faces" is exactly what makes each face's carrier strictly signed on the other face. So the second order is carried by algebra: each factor is a first-order plane reading the module already makes.
3. **Unequal radii with meeting axes make no node.** Sure. The curves are disjoint. With unequal radii, nodes come from offset axes (a rod tangent inside a bore). There the intersection does not split into conics, so the identity does not apply.
4. **The refusal names the wrong thing.** Sure. Today the lens falls to `beside_curve`'s "unread corner", which reads as a missing presentation. It is in fact a tangency: the point version of the wedge-0 edge, which `departure` already refuses as `SecondOrder`.

**Ratified text this touches.** The `injective.rs` module doc ("second order … is not built", and the list of ε concessions) was written by an agent (EMBED commit `95c34fe3b`), not in your words. Option A adds a seventh concession that is wider than the band. That changes what "embedded" certifies at a tangency (DESIGN's finished-body clause), so it is your call.

### Option A, recommended: the pencil product with a node concession
- **What is read.** Take the carrier arm: one face's carrier, signed on the other face. On face y, F₁ = −(μ/λ)·P₊P₋ − R/λ, where:
  - λ and μ are scale factors picked in f64 (pickers only);
  - R is the residual of the identity, enclosed and decided within the band (that is the decision).
  - The sign of P₊ on face y's part is read on the presentation that reads arc₊ alone, with arc₋ placed on the face side (`leaves_curve`, node-corner's one-shared reading). Likewise P₋. Each is read by `sign_on` under a plane, which vanishes on its own arc by construction (no value is read).
  - Together these give one strict sign for P₊P₋ off both arcs. Nothing reads a Hessian, and no new kind of presentation is needed. One face suffices, as in the carrier arm today.
- **What it certifies.** The two faces meet only on the arcs, outside the region where |μP₊P₋| ≤ band. That region is a ball of radius about √(band/κ) at V, plus strips of width band/(κr) along the arcs. The strips are the ordinary sliver a band-zero side already concedes. The ball is new: within it the solid is thinner than the band, so the stored data cannot settle it (correction 1). It replaces `parts` banding there, because the opening at V is zero by nature.
- **How far it reaches:**
  - Any two quadrics whose pencil (the family F₂ − λF₁) contains a pair of planes. That is, intersections that split into two conics through a node: equal cylinders with meeting axes (all 280 asks), and cylinder/cone or cone/cone sharing an inscribed sphere (the planar-mitre fittings).
  - Two quadrics tangent along a conic (wedge-0 edges, whose pencil holds a double plane P²). The same reading, with P₊ = P₋, would retire today's `SecondOrder` edge refusal for quadric pairs.
  - Not covered: nodes whose intersection does not split (offset-axis internal tangency, a torus).
- **Cost.** One new separator kind, the identity check, and the lens presentation pair. Reversible: drop the arm and the typed refusal of option B remains.
- **Worked example.** Rod x²+y² ≤ 1 minus bore x²+z² ≤ 1: the upper lens z > |y|. On the rod's face, F_bore = (z−y)(z+y) > 0. On the bore's face, F_rod = −(z−y)(z+y) < 0. Each factor is a plane transverse to both walls at V. This is equal-tube coping, the fish-mouth end with knife tips at the nodes.

### Option B: refuse the lens, typed
- `departure` refuses `Uncertified { arm: SecondOrder, shared: Vertex(V) }` when both faces are tangent at a shared vertex with their material on one side. Tier 3 or the presentation would class the corner, as `EdgeClass::End` classes an edge.
- **What it makes true:** no concession, and an honest reason.
- **What it leaves:** every `∖` of two equal cylinders with meeting axes fails at the gate (a finished body must be certified embedded). That includes equal-tube coping, a common fabrication cut. The only remedy for the user is to change a radius or an axis by more than about √band, so the node opens.
- **Reversible:** A can be added later on top of it.

**Either way:** the non-split tangent nodes refuse under B's typed reason, never at "unread corner".

**Confidence:**
- Choosing A or B is likely to be the whole fork (likely).
- The pencil identity for equal cylinders with meeting axes is sure (algebra).
- Monge's theorem and the double-plane case for tangent quadrics: likely.
- That the existing `leaves_curve` presentations sign P± on lens faces: likely, not run.
- No split at the node can certify the lens, since every cell about V holds both arcs and both faces: sure.

## For the orchestrator

(Abridged by the orchestrator to its substance.)
- No probe built; claims from code at `325be1e81c` and algebra. A useful measurement: the census door's 280 asks under a pencil-arm prototype at f64 in turned poses, to see whether R decides zero at the band (estimated rounding residual about 1e-16 in units of scale²).
- `parts`'s robustness model covers faces turned about what they share by ε, not a carrier translated by ε, which at a tangency opens √ε. Worth one sentence in `parts`'s doc either way.
- Brief errors: "unequal radii" (correction 3); "no first-order separator exists" is true but the wrong frame, since a product of two first-order separators works.
- For the implementer: the cone's `Psi::Carrier` is not quadratic, so the pencil needs the quadratic forms; the carrier arm's `turn_read` against tier 3's crease turn must hold per arc; `parts` cannot band the product at V, and the node concession replaces it there.
- Possible tier-3 defect (unconfirmed): tier 3 classes node arcs `Crease` though their wedge falls to zero at V; option B needs a corner class from tier 3 or the presentation.
