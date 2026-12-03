## For Ev

**Recommendation (revised): read the lens with the pencil product, not with my earlier second-derivative rule. Accepting the concession it needs changes what DESIGN's finished-body clause certifies, so the decision is yours.** If you decline that concession, the lens refuses with a typed second-order reason. Confidence: *likely*.

**Terms.**
- **Lens:** two faces of one solid between the same two shared arcs, tangent at the node `V`. It occurs where a rod has an equal bore cut through it with meeting axes.
- **Carrier:** a face's surface as an implicit function `F` (zero on the surface).
- **`P₊`, `P₋`:** the planes of the two section ellipses.
- **Band:** the kernel's coincidence tolerance, K·ε.
- **`κ`:** how fast the two faces' curvatures differ at `V`.

### 1. Mechanism: the pencil product, not the second-derivative rule

Earlier I proposed a new presentation (the face as exactly the region between its two arcs) and a rule that reads the partner carrier's second derivative across it. The other proposal is an identity: `F₂ − λF₁ = μ·P₊·P₋ + R`, with the residual `R` decided within the band. For equal cylinders with meeting axes it holds exactly in every pose. On face 1, `F₁ = 0`, so `F₂ = μ·P₊·P₋ + R`. The sign of each factor is a first-order reading the module already makes.

Each plane is transverse to the face at `V`, so its rate across its own arc stays bounded away from zero right through `V`. There is no degeneration to read around: the second order is carried by the algebra, not by a new reading.

**Compared as final states:**
- **Parts that already exist.** The conic planes are `planes_through`'s own, and they vanish on the arcs by membership, not by a value read. Each factor's sign is read on the one-arc presentation node-corner already builds (`leaves_curve`). The only new parts are a pencil separator and one decision, the residual. My route needed a new `Zero` variant, a new presentation, a new kind of sign rule, a second chart derivative, and zeros on the arcs read by value. Fewer new arguments, and the ones it adds are algebra rather than calculus. *Likely.*
- **Reach.** The pencil covers intersections that split into two conics:
  - equal cylinders with meeting axes (all 280 refused asks);
  - cone/cylinder and cone/cone pairs sharing an inscribed sphere (Monge pairs: mitres and reducers);
  - with `P₊ = P₋`, quadric pairs tangent along a conic, the wedge-0 edges that `departure` refuses today.

  My rule also reached nodes whose intersection does not split: a rod tangent inside a bore on offset axes, or a plane tangent to a torus at a saddle. No witness of those exists. "Don't build for an imagined case" decides it: they refuse typed (below).
- **Reversible.** If a non-split node ever appears, the second-derivative rule can be added then as a second arm. Its numeric check still holds (indefinite Hessians with null lines on the arc tangents, for equal cylinders at 90° and 50° and for a Monge cone–cylinder). It is a fallback, not a rival. Building both now would be two readings of one fact for one witness class. **Not both.**

**What survives from my earlier report:**
- One carrier signed on the other face is enough; the other proposal uses this too.
- The refusal typing needs no tangency decision: distinct carriers sharing two curves through `V` are necessarily tangent there.
- The concession bound (next).

### 2. The concession, checked against mine

The other designer's premise: grow one radius by `δ ≤ band` and both faces then contain `z² − y² = 2δ`, which lies about `√(2δ)` from `V`. That is the same bound as my `√(2·band/κ)` with `κ` of order 1 (I normalised `κ` differently). **Agreed; sure.**

Within that ball the solid is thinner than the band, and the stored data cannot settle whether the faces cross. Every answer either concedes the ball or refuses.

### 3. Ratified text: I was wrong

I said no ratified text changes, because "second order … is not built" lives in the module doc. That missed DESIGN's `[topology.tiers]` finished-body clause.

**What the clause says.** Where two faces meet, the question reads them "through the angle between the two faces (across an edge, the wedge …)". The narrower face's run from what they share, "times the angle's sine … passes by more than the band".

**Why the lens fails it.** At `V` the angle is zero, so run × sine is zero, and the clause certifies nothing there however the module reads it. Certifying the lens needs the clause to say that at a tangency, the parting is the sagitta `κ·run²/2` and the ball of radius about `√(band/κ)` about the tangency is conceded. That is the same quantity tier 3 already meters second order by (`tangent_second_order`).

That is a change to what "embedded" certifies, so it waits for you. **The other designer is right; sure.** I could not trace who wrote the clause: the checkout is shallow, and `git log -S` stops at the merge of PR 7928. It is in DESIGN.md, so it is yours either way.

### The fork for you

- **A: accept the tangency concession.** Amend `[topology.tiers]` as above; build the pencil arm.
  - What it makes true: the ∖ of two equal cylinders with meeting axes (equal-tube coping) certifies, and Monge mitres are in reach. Every other tangent node refuses `Uncertified { arm: SecondOrder, shared: Vertex(V) }`.
  - Cost: one DESIGN sentence, one separator kind, one decision, one stated concession.
  - Reversible: yes.
- **B: no concession.** Every lens refuses with that same typed reason, not at today's "unread corner".
  - Cost: about 30 lines.
  - What it leaves: every such ∖ fails at the gate. A user's only way out is to move a radius or an axis by more than about √band, so the node opens.

**I lean A** (*likely*): the ball is below what the stored data can resolve, and the kernel already meters tangency at the sagitta elsewhere. Either way, B's typed refusal is the remainder, so landing it first loses nothing.

---

## For the orchestrator

- **What moved me.**
  - On mechanism: the factor planes are transverse to the face at `V`, so they read first-order uniformly through the node. That removes the only reason for a new presentation.
  - On ratified text: re-reading the clause's "run times the angle's sine". My earlier "none changes" looked only at the module doc. Retracted.
- **What still stands from round 0:** one carrier is enough; the structural typing of the refusal; the concession bound; the possible tier-3 endpoint defect (node arcs classed `Crease` while their wedge falls to 0 or π at `V`; `interior_stations` may skip the endpoint). That defect is still unconfirmed.
- **Gaps in the pencil route for the implementer** (not run):
  - Today `corner_of` returns `None` for a both-shared corner, so the one-arc presentation of a lens face has to be admitted there: arc₊ read alone, the shared arc₋ decided onto the face side.
  - That presentation's curve runs past `V` along arc₊'s own conic, and `sign_on` reads such a past curve only through `past_read`. Under the pencil a factor's sign is a value claim, not a coincidence argument, so the arm needs its own soundness note rather than `past_read`'s guard.
  - The product is signed on the intersection of the two one-arc presentations, both supersets of the face. State that.
  - `R` must be enclosed over the face's image in the cell, not just at `V`.
  - The cone's `Psi::Carrier` is not quadratic, so the pencil needs quadratic forms (the other designer flagged this).
- **Measurement worth asking for:** an f64 prototype of the pencil on the census door's 280 asks in turned poses, recording whether `R` decides within the band and how many asks move to later exits. As in PR 8052, some may.
- **Nothing built or pushed.** My branch `embedchart/design-lens-A` has no commits. The numeric check is at `/tmp/claude-0/-home-user-cad/ed80f286-b801-5297-b4d1-c2187cdf9038/scratchpad/lens.py`.