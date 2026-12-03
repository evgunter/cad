# Designer A, round 0 (verbatim)

## For Ev

**Recommendation: read the lens, with a second-order sign rule added to the departure arm's existing carrier separator. Where that rule cannot read, refuse with the existing `SecondOrder` refusal, not at `beside_curve`'s unread corner.** Confidence: *likely*.

**Terms.** At a node `V`, two equal cylinders with meeting axes touch tangentially, and their two section ellipses cross there. In the *lens*, both faces lie in the same sector between the two shared arcs: one face from each cylinder, coincident to first order at `V`. It occurs in the difference of equal rods, where each piece of the difference is a lens-shaped tip ending at `V`. A *carrier* is a face's surface as an implicit function `f` (zero on the surface). A *column* is a line in the face's chart.

### Premise check

1. **The separator already exists; what is missing is the reading.** `departure`'s separator 1 is the partner's carrier, signed on this face (`implicit_of`). On the cylinder-1 face, `f₂ = z² − sin²θ`, which is strictly positive inside the lens. The brief's signed sum `s₁f₁ + s₂f₂` asks for twice what is needed: if face 1 is strictly off carrier 2 except on the shared cell, the faces cannot meet anywhere else, so one carrier signing the other face is enough. That matters for scope, because a lens where only one carrier has an implicit (a quadric against a torus, say) can still be read. *Sure.*
2. **The two gaps are:**
   - (a) No presentation exists of a face's part of the cell whose zero is two shared curves through `V`. `corner_of` returns `None` for that case.
   - (b) `sign_on` reads the sign only from a first derivative across a zero. Across each arc, `f₂`'s rate falls to 0 at `V`, so no enclosure over a cell holding `V` gives a strict sign.

   This is the module doc's "second order", which it describes only for an edge. *Sure.*
3. **Typing the refusal needs no tangency decision.** Two faces on distinct carriers that share two curves through `V` must be tangent at `V`: surfaces that cross transversally meet in a single smooth curve. So "both shared at the corner" is structural, and the refusal reason holds without measuring anything. *Sure.*

### Option A (recommended): a second-order rule in `sign_on`, with a wedge presentation

**The lemma.** Take a function on a segment that is zero at both ends and has a strictly signed second derivative. Strictly between the ends, its sign is the opposite of that second derivative's. This is the next order up from the rule `sign_on` already uses ("zero on one side, so the sign inside is the derivative's across it"), and like that rule it is read over the whole rectangle with interval arithmetic.

**The presentation (`Zero::Lens`).** In an affine chart about `V`, the face is the region between its two arcs, each a graph over one axis. The column direction `e` is taken across that axis, roughly perpendicular to the sector's bisector. Most of this already exists in `present_curves_corner`, which shows that within the cell the face's boundary is exactly the two curves leaving `V` into one sector. What it adds:
- the exact region between the two curves (rather than the quadrant that contains it);
- each curve shown to be a graph over that axis, a decision of the `leaves_curve` kind.

**The sign rule.** The partner's carrier is zero on both arcs (read by value, as the carrier arm already does). Its second derivative along `e` is read over the rectangle as `eᵀ(Φ'ᵀ·Hψ·Φ' + ∇ψ·Φ'')e`. For a quadric, `Hψ` is constant.
- Why it holds at a node: the carrier's Hessian on the face's chart at `V` is indefinite, its two null lines are the arcs' tangents, and so `e`, which lies outside the sector, has the opposite sign to the lens interior.
- I checked this numerically for equal cylinders at 90° and at 50°, and for a cone and a cylinder sharing an inscribed sphere (a Monge pair). The Hessians were `±2`, `±1.29` and `±1.78`, the null lines were the arc tangents, and the rule reads every sector. *Sure* for these cases; this is not a proof for general carriers.

**Metering.** The decision is a sagitta, `|∂²|·arm²/2` in metres, at the pair's extent (`extent_of`), set against the band. That is the same quantity `tangent_second_order` uses (D4; DESIGN's "1/κ_rel for tangency" lever arm), so no new tolerance rule is introduced.

**What it concedes.** Within roughly `√(2·band/κ)` of `V`, the two faces are within the band of each other in metres. That is below the kernel's resolution, and stored geometry near a node does not settle it either: a perturbation of ε opens the node into an avoided crossing at that scale. This concession goes into the module doc's ε list as the second-order counterpart of "the touch". *Likely*; the exact bound is for the implementer.

**What it certifies.** Any two faces tangent at an isolated point, with two shared curves crossing there, whose partner carrier has an implicit (plane, cylinder, sphere or cone). That covers:
- equal cylinders at any meeting angle;
- Monge pairs (a cone or cylinder with a cylinder or cone, all tangent to one sphere: mitres, reducers);
- unequal cylinders internally tangent at a point (offset crossing axes, a lens with branches at `tan β = √(r/R)`);
- a plane tangent to a torus at a saddle point.

Unequal cylinders with meeting axes have no node, so for them the question does not arise. The arcs need not be conics. *Likely.*

**What stays refused, and why.** A Hessian whose `e`-derivative stays in band at every depth (a higher-order contact), or a lens on which neither carrier has an implicit (torus against torus), refuses `Uncertified { shared: Vertex(V), arm: SecondOrder }`. That is the variant the wedge-0 edge already refuses with.

**Cost.** One `Zero` variant, matched without a wildcard in `past_read`, `through_read` and `sign_on`; one presentation; one `sign_on` arm; one ε clause. The kind of argument is new (two zeros and a second derivative); the presentation is an extension of an existing one.

**What it gains.** 280 asks leave the lens. The equal-bore difference becomes certifiable, though whether it then reads `Embedded` is unmeasured: some asks may move on to later exits, as 40 did in PR 8052.

**It generalises one step further.** At a wedge-0 edge, the partner's carrier has a double zero along the edge, and the same lemma (at most two zeros counted with multiplicity under a signed second derivative), metered by the edge's `κ_rel` from tier 3 (whose `End` verdict already insists the jets separate), would read the edge refusal that stands today. That is a separate row, not this unit. *Unsure* on its details.

**Reversible:** yes, it is additive.

### Option B: refuse with a typed reason only

Where both faces are stuck at a corner whose two curves are both shared, `departure` refuses `Uncertified { shared: Vertex(V), arm: SecondOrder }`. Premise 3 makes this sound with no decision.
- **Pros:** about 30 lines, honest, and it reuses an existing variant.
- **Cons:** every difference of an equal bore and rod with meeting axes, and every Monge or tangent lens, refuses at the gate for good. Splitting cells does not help: every cell holding `V` holds both tips. The module would keep two second-order holes (edge and vertex) that one lemma closes.

B is a correct *interim*, and A contains it as its remainder, so landing B first costs nothing later.

### Ratified text

There is none to change. "Second order … is not built" is in `injective.rs`'s module doc, which is not a design page in DESIGN.md's companion table. Under A it becomes an arm; under B its "at a wedge-0/2π edge" gains "and at a vertex where two shared curves are tangent".

### The fork

Build A now, or land B and file A. I lean towards A: the lemma is the general form, it covers more than this witness, and the `SecondOrder` typing comes with it.

## For the orchestrator

(Abridged by the orchestrator to its substance.)
- Brief errors: the lens row exists only on main; the signed sum over-asks (premise 1); the original row's "`f₁ − f₂` has one strict sign on each wedge" is ambiguous.
- Nothing measured or built; 280 asks is a ceiling. The numeric check was finite-difference Hessians in a scratch script.
- For A: choose `e` from the interval tangents, strictly outside the sector and its negative, and pin a mutant that picks it inside; `p.jet()` returns only `fxy`, so `Φ_xx`/`Φ_yy` are needed; separator 1 runs only under `two && creased`, so check tier 3's classes on node arcs.
- Possible tier-3 defect (unsure): a `Crease` verdict on a node arc does not hold its margin near `V` if `interior_stations` excludes the ends.
- If B lands first, pin the refusal's reason in `a_nodes_corners_hold_and_its_lens_refuses`.
