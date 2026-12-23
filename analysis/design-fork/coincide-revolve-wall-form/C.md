# Designer report: a revolve's wall form and the door's proof

## Recommendation (likely)

**Rule.** A structural proof holds only where everything it rests on holds across the family. A description a cell wears because a reading of the values came out Zero is the construction's function of its inputs only where that Zero is itself a polynomial identity. So the door reads such a description together with the Zero that chose it: a row is structural when its rung proves and every Zero that chose a description its cells wear is discharged too.

**For the revolve.** The wall classification stays a lane choice (the second of the two `[coincidence.door]` sentences governs). It makes no cells one, so it is not a coincidence and gets no finding of its own. The Zero that chose "cylinder" (or plane, or sphere) becomes a premise of every door reading of that wall.

**What the user is told.** Nothing about a lone revolve. Where a coincidence rests on the wall (the bore against the shaft), that row is unproven in both orders of the ends. Its finding carries the words the door already has ("read one Length for both radii, at both ends of each wall"). Where the unproven residual is one difference of two variables, it also offers the one-variable edit: make the slot reading `bore2` read `bore`.

**The one fork I think is Ev's:** whether a lone wall whose two ends are two equal values is also a finding (answer B below). I lean no.

Nothing was built or run; every claim below is from reading at `origin/main` 57fe319c2.

## Premise check

The brief is right about the kernel. Three additions:

1. **The door already has the right reading and overrides it.** `coincide/replay.rs` `one_cylinder` asks each wall's rims to be its radius and leaves `Component::Radius`. `carrier_verdict` then runs `kernel()` and accepts its `Ok` anyway. So the false proof is one arm in the door, and the rim check is a hand-written compensation for something the kernel does not say.
2. **The issue is evidence of a concept nothing represents: what a symbolic proof is conditional on.** `[coincidence.structural]` calls a proof "a theorem for every value at which the construction takes the decisions it took here (E12)". That is sound when those decisions are definite, since they hold on an open set of values. A decision taken as Zero holds on a slab of width about ε. A proof conditioned on an unproven Zero is a theorem about almost no member of the family. The replay is a deferring session: it takes every Zero as the numeric channel does and discharges only the margins a rung asks about, so the wall's Zero is never asked.
3. **The carrier's data is order-dependent.** `classify_segment` takes `radius: va.radius`, the first end in swept order. `surfaces::wall_surface` takes the plane annulus's origin from `seg.a` and projects the sphere's centre onto the axis, dropping its radial coordinate. Which variable the symbolic carrier shows depends on traversal order, which `[intrinsic.contingent]` rules out for a decision; that is why `split_bore(true)` proves and `split_bore(false)` does not.

## Which sentence this is, and the text

It is a lane choice in `[verdicts.consumers]`' sense. The body has one statement either way (the surface swept by the leg a–b), and the result has the same cells whether the kind is cylinder or cone. In band it refuses for want of a general lane, since a cone at half-angle near 0 is not conditioned. The body varies continuously through the Zero, so nothing glues or detaches.

The first sentence ("every coincidence the kernel infers from values is recorded") is about cells made one or found touching, and does not apply. The two sentences do not pull apart in substance. What is wrong is two words of the second: "records nothing".

**Provenance** (`gh api`, PR 5113, 2026-10-14/15): the lane-choice text is agent-written from two designers who converged. Ev approved it with "3 sounds good now", and added "i'm not completely certain that we won't change this later". It was argued from pcurve classes, described there as "a representation the user never sees". The revolve wall is a lane choice whose chosen form is a carrier the door reads, which that discussion did not consider.

**Proposed text:**
- `[coincidence.structural]`, after the E12 sentence: a decision taken as Zero holds on no open set of values, so a proof resting on one is structural only where that Zero is an identity; a description chosen on a Zero is read together with it.
- `[coincidence.door]`: "infers no coincidence and records nothing" becomes "infers no coincidence and is no finding; the Zero that chose a form the door reads is a premise of every proof read off it".
- `[verdicts.consumers]`: "A lane choice records nothing" takes the same qualification.
- **Clarification to propose separately:** `[intent.checked]` opens "Where the kernel decides something from values that the document does not establish, a lint says so". Read literally it covers every lane choice, which `[verdicts.consumers]` contradicts. I did not check its provenance (`git log -S` stops at the graft). It should state its scope: decisions that make cells one or apart.

## The recommended final state (A: premise)

- **What it makes true.** "Structural" is closed under dependency, as `[verdicts.closeness]` already claims ("cells are one only by topology or by structure; both are transitive"). No proof holds on a thin set of values. The answer no longer depends on which end is first.
- **Today's means.**
  - The operation that chooses a description on a Zero returns that decision with the cell: `sweep` returns, per wall, the `Decided` of `LineRadial`, `LineAxial` or `ArcCenter`.
  - The minting node's value keeps it under the cell's name.
  - `prove_row` conjoins, for each cell of a row and whichever rung proves it, the premises of the description that cell wears. It finds them by the origin walk rung 1 already does and discharges them in the replay like any deferred margin. `MarginDiag::jointly` already exists for a decision that stands on two entries.
- **What goes.** `one_cylinder`'s rim check, and `prove_row`'s withholding of the one-variable edit where a cylinder component is left. Both were this hole patched at the door.
- **What it leaves possible.** A site that chooses a form on a Zero and does not return it. That obligation is per site under every answer here.
- **Reversible.** Yes. The lone-wall finding (B) can be added later by linting the same premise records.

**Worked example** (`shaft_and_bearing::split_bore`). The housing's bore leg runs from radius `bore` to radius `bore2`, equal in value; the shaft has radius `bore`.
- *Today, `bore2` at the top:* the cylinder's radius is `bore`, the verdict margin `bore − bore` is identically zero, and the row is "structural". Move `bore2` and the wall is a cone.
- *Today, `bore2` at the bottom:* the radius is `bore2`, and the row is unproven.
- *Proposed, either order:* the wall's premise `bore2 − bore` is not an identity, so the row is unproven. The residual is that one difference, and the finding offers "make the slot reading `bore2` read `bore`".
- *A lone housing:* no finding.
- *`revolves_on_one_axis`* (each wall typed by two literals): the residual is three independent differences, so no single-variable edit exists and the finding keeps the radius words. That is today's output, now derived instead of special-cased.

## Alternatives

**B. The classification is a recorded coincidence, linted on its own** (the tracker's first suggestion). This is A plus a finding on a lone wall; without A's premise rule the downstream row would still read "structural" while false across the family.
- *For:* `[intent.checked]`'s first sentence read literally; parity with "two radii typed alike"; the user learns earlier.
- *Against:*
  - Nothing coincides: no cells become one, and moving one end gives the cone the document describes.
  - Every revolve of a profile typed in coordinates gets a finding per axis-parallel leg, per axis-perpendicular leg and per on-axis arc centre. That is the "confirm what I already said with numbers" noise `[intent.structural]` wants cut, with no "I wasn't warned" case behind it.
  - An extrude makes no such report about its profile.
  - It needs "leg parallel to the axis" as a new species of coincidence, with profile cells named in a row.
- Defensible; I lean A. PR 5113 rejected "treating every class gate as structural" for the same noise reason.

**C. The symbolic carrier carries both ends** (the tracker's second suggestion; for example radius = the mean of the two). It fixes the order dependence and shows the verdict the second variable. It lost because it is a detail without a rule:
- a shaft whose radius is written `(bore + bore2)/2` proves against the wall, and the wall is still a cone once `bore2` moves;
- it has no analogue for the plane's normal, the sphere's projected centre or a merged face.

**D. No classification: a general frustum surface.** There would be no Zero to rest on. But every consumer of a cylinder (the carrier ladder, sections, pcurves) would then face the general kind and make the same choice itself, in many places. Worse as a final state, and separately infeasible in size.

**E. Generalise the door's rim check** (a face's boundary certificates must be identities). This is a proxy: it reads the face's extent, not the choice. It would turn rows loud wherever a boundary edge is a numerical routine's output, against "a rung added there may only turn a finding quiet". It also keeps per-kind hand code at the door.

**F. Carry the premise inside the symbolic scalar** (a `Sym` node marked "taken on Zero k"; every margin built from it inherits k). Automatic for every reader, but the subject of a premise is a description, not a number: a wall's being a plane has no scalar to mark. Premise sets would also have to survive cancellation, because `(bore | k) − bore` must still need k. A possible means for A; I prefer the record on the cell.

**G. Leave it** (the proof is "conditional per E12"). Incoherent: "structural" then means "at these values", and the answer depends on traversal order.

A one-line patch — `carrier_verdict` not accepting `kernel()` once `one_cylinder` left a component — flips the pin for cylinders only and keeps the compensation. It is not the answer.

## The class: where else a description is chosen from values and read as stated

Found by reading; none run.
1. **Plane annulus and sphere**, same site (`LineAxial`, `ArcCenter`). Covered by A.
2. **A revolve's on-axis vertex** (`VertexClass::pinned`). `r` read Zero makes a pole instead of a rim, and the vertex is placed on the axis with `r` dropped. This changes cells, so by `[verdicts.consumers]` it is a structural act that owes a recorded row. `crates/sweep/src/revolve` records none (its only row is `coplanar_caps`). A "vertex on the axis" row would prove falsely by the same route. To file, with a noise question of its own: a typed `0` is a variable.
3. **A partial revolve's coplanar caps.** The neighbour row: recorded by `sweep`, read by nobody. It has the same shape (two faces on one record by a value Zero) and needs the same plumbing as A: a sweep's own decisions about its result cells reaching the document layer by name. Build them together.
4. **A sweep's collapsed run** (`swept::cosurface`, `collapse_runs`). Consecutive legs decided collinear by value become one wall on the first member's carrier, with no row. Unsure it is reachable from a document today: the path lattice refuses an undeclared tangent junction, so a run may arise only from `ContinueTo`, which states it. Worth one check.
5. **A boolean's merged face.** The region that came from operand B wears A's kept record. The merge is recorded, but I did not verify that a later row reading that region conjoins the merge row. Under the rule it must; `a-merged-face-of-one-construction-reads-as-that-construction` is adjacent.
6. **A section curve's closed form** (circle against ellipse), read later by a margin-identity rung for a point meeting. Same shape; not traced.

`the-coincidence-doors-construction-facts-have-no-one-source` is the same concern from the other side (the door must never certify what the code does not hold). The premise record is a fact the construction's own code emits, not a second description, so it fits that row's constraint.

## Confidence

- The rule (a proof rests only on definite decisions and proven Zeros): **sure**.
- The wall kind is a lane choice, and sentence two governs: **likely**.
- No finding on a lone wall: **likely**. This is the fork for Ev.
- `carrier_verdict` accepting `kernel()` over `one_cylinder` is the proximate hole: **sure** (read).
- Premises found by the rung-1 origin walk survive booleans by name: **likely**, unverified.
- "The description the cell itself wears" is the right premise set for edge and vertex cells: **unsure**.

## For the orchestrator

- **Not checked:**
  - the provenance of `[intent.checked]`'s first sentence;
  - whether `SliverAxisClearance`'s in-band ending is lever-only, as PR 5113's ruling ("B") requires of a lane choice with no general lane;
  - how many corpus walls are typed with two values.
- **To file:** class items 2 and 4, and item 5's check.
- **The pin** `a_wall_whose_two_ends_are_two_variables_is_not_one_radius` flips to unproven with the radius component in both orders, matching the tracker row's "Done when".
- **Housekeeping:** my worktree is removed; no target directory was made. The main checkout has an untracked `coincide-ev-poses/` that is not mine.
- **Memory:** nothing new worth saving, and nothing in this report came from memory.
