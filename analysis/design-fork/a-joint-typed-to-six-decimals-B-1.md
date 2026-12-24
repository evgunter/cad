# Designer B — a joint whose walls part by less than the band and are not parallel

Nothing was built or run: every claim below is read from the tree, PR 9727 and PR 10099's body and comments before 15:00Z.

## Recommendation (confidence: likely)

**Build the body. The kernel holds two separate facts about the edge and lets neither stand in for the other.**

1. **Of the faces: they do not part past the band.** This is PR 9727's meter `m`, unchanged. The edge is not a crease, and no reader is given a convexity sign.
2. **Of the description: the stored curve is the curve of its two surfaces that the selector names.** Here that is a crossing, which is exactly where it is stored.

Legality comes from where the material lies, not from a tangency certificate:
- **Outward normals aligned** (wedge within the band of π): legal at any angle. Nothing about the body is undecided.
- **Outward normals opposed** (wedge near 0 or 2π, a cusp or slit): legal only where second order decides, as today. This is the case `SliverJoin` is named for, and it stays.

**Why.** "Not a crease" and "the surfaces touch along this curve" are different claims with different levers. PR 9727 gave the first its right meter. The second cannot follow it, and should not. What refuses today is the rule that glues them: not a crease, therefore owe a tangent description. That rule is a means written as a rule, which is Ev's own comment on PR 9727. The body's point set is correct to within ε on every reading.

## Premise check

The brief asks what class the edge has and so what becomes of the body. The class should not decide the body. The issue is evidence of two flaws.

**A. One verdict means two things.** `DihedralClass::Smooth`, `ContactMark::Tangent` and the README's "a tangency within it" each stand for both:
- (a) the faces lie within the band of one sheet over the room both have. This is a fact of the point set, levered by the faces' runs: `m = max(sin θ·s − ½|κ_rel|·s²)`.
- (b) the surfaces' normals agree along the stored curve. This is a fact of the description, levered by where the curve is: `d = sin θ·min(R, 1/|κ_rel|)`, PR 9727's question 2.

On main both were read off one fold lever, so they agreed. PR 9727 separated them, and `m ≤ ε < K·ε < d` is a wide third regime: θ from about K·ε·κ to √(2εκ). At κ = 1 that is 1e-8 to 4.5e-5 rad, which contains every joint typed to 5 or 6 decimals.

**B. The description's variant is a stored copy of the class.** The variants are `Intersection`, `TangentIntersection` and `OnPair`. The class now depends on face width, which changes in operations that never write the edge. That is brief item 2.
- `[edges]` already rules this out: "Whether the surfaces cross or touch is read, not stored", with the three variants marked *Not yet*.
- It also says "a construction never classifies its own joins by measurement". `sweep::swept::rest_by_wedge`'s own doc calls itself interim against that sentence.
- Provenance: Ev's decision, PR 5216 (commit `ba2ac2ed367`, "[ev] revise to round 5", 2026-10-16). The SELECT program builds it; its status is `ready`.

So the fork is the unfinished part of PR 5216 surfacing through a tightened meter. Item 3, the lathe issue, already says so: "A π seam's legality does not hinge on its walls' relative curvature… What the in-band arm leaves undecided is the edge's DESCRIPTION."

**One correction to PR 9727's worked example.** It called the stored curve "a description too far from what it describes" because it sits 1e-7 from the tangency. That holds only if the description must name a tangency. The stored description names the crossing, and the crossing is exactly there.

## Worked example

A line into an arc of radius 1 m, corners typed to 6 decimals, joint off tangent by θ = 3e-6, ε = 1e-9, extruded.

| Quantity | Value | Reading |
|---|---|---|
| Parting `m = θ²/2κ` | 4.5e-12 | inside ε |
| `d = θ/κ` | 3e-6 | far past the band |
| Second crossing ruling | 6e-6 from the edge | distinct |
| Tangent ruling | 3e-6 from the edge | not the stored curve |

- **Main:** the fold reads 3e-6, a crease, stored as `Intersection`. It builds. The crease's sign is a claim that a 4.5e-12 move erases.
- **PR 10099:** `m` reads Zero, so the edge is "a tangency". Second order is determinate, so `TangentIntersection` is demanded. Its parallelism check fails at 3e-6, and extrude refuses `SliverJoin`.
- **Proposed:** the faces do not part and the normals are aligned, so the join is legal. The description is the crossing. It builds. A fillet on that edge refuses as it would on a seam, and a reader that needs convexity is told there is none.

The cut strip (item 2: planes at 5e-7, cut to 1.9e-3 wide, `m = d = 9.5e-10`) is the same. After the cut the faces do not part, the stored `Intersection` is still the line of those two planes, and nothing about it changed.

## The final state, and today's means

**Principle.** Tier 3 asks of an edge:
- (i) the wedge, from the faces, by `m`: a crease with its sign, or no parting. No parting is legal by material side as above.
- (ii) the description, from the surfaces and the selector: incidence. A margin is owed only where the curve was found by measurement (`[edges]`: "what is true by construction is not measured").

Neither verdict demands anything of the other.

**Final state, once PR 5216's single form exists.**
- The edge stores `{pair, selector}` and no class.
- A swept sketch joint is a structural selector (a row of both walls), and a closed-form section is one too. Neither is measured.
- No stored form depends on a band, so an aligned join refuses in no band. The wedge reading still reports "no sign" below K·ε (`[verdicts]`: "that a length is not past K·ε is itself decided").
- This also removes main's narrow bands. The lathe issue is one. My guess, unchecked, is that the unexplained third refused at 8 and 9 decimals is another: ε < θ/κ < K·ε.

**Today's means, with the three variants still present** (enough for PR 10099 to merge):
1. **Check 2's transversality is not a second wedge reading.** At rest an `Intersection` whose curve is a closed form of its pair (plane and plane, plane and cylinder: the README's own examples of "structural") owes incidence only. On a crease, check 4's `m` past the band already says more than the old check did, since `d ≥ m`. Today `certify.rs` calls `wedge_decided` on every `Intersection`.
2. **The must-carry rule's aligned arm.** Where the faces do not part but the surfaces definitely cross along the curve (`d` past the band), it stores `Intersection` and does not refuse. I prefer this to `OnPair`: it stays true if a later union widens the face and the edge becomes a crease, so the form goes stale in neither direction.
3. **`TangentNotIntrinsic` and the demand for `TangentIntersection` key on `d`** reading Zero with `κ_rel` clear, and not on `m` reading Zero. That is where "the touch determines the curve", which is the README's own condition.
4. **Unchanged:** opposed pairings (cusp, slit, lamina); the sliver band ε < m < K·ε and the bands of `d`, since they keep two stored forms from abutting until the single form lands; witness curves found numerically at grazing angles, which still refuse at their own margin.

## Ratified text I would change

- **`crates/topo/README.md`, "How the wedge at an edge is read": "A crease is clear of the band by that length, and a tangency within it."**
  - Change the second half to: within it the faces are one sheet to the band; whether their surfaces touch along the edge is the description's question, and legality is the material's side.
  - Provenance: commit `1cb7dc88430`, 2026-12-23, an agent rewording after PR 9727. Ev approved the meter, not this equation.
- **PR 9727's consequence, "the body refuses at every description… that is right".**
  - Ev read it and said yes, so reversing it for aligned joins needs Ev.
  - The new facts are the ones that PR said were unknown: which operations build such edges (every typed sketch, and an untouched edge after a cut).
  - The new argument is the correction above.
- **`[topology.tiers]` needs no change.** Its jet-determinate condition already applies only "where two leave along a common tangent direction" and the side needs second order, which is the ends. A π join's side is settled at first order by the pairing.
- **`[edges]` needs no change.** It is the authority for all of this.

## Alternatives, as final states

- **Main (fold lever; the edge is a crease).** Coherent and builds everything. It gives readers a convexity sign that a 5e-12 move erases, and reads a strip that lies wholly within ε of its neighbour as a crease. Ev approved leaving this, and I agree.
- **PR 10099 as built (refuse; recourse "make the tangency exact").** Coherent, but the refusal protects nothing: for an aligned join no reader's question is undecided. It refuses:
  - 0 of 147 sketches build at 5 decimals, and 0 of 169 at 6;
  - any imported body whose tangent joints carry 1e-7 to 1e-5 rad of noise (reasoned, not run);
  - bodies at edges the cut never touched, so validity depends on a face's width through a stored form.
- **Heal: slide the edge to the tangent ruling, or merge the strip into the wall.** The kernel would rewrite what the user wrote (`[intent.stored]`; "the kernel adds no cuts"), and for planes it changes topology. The user's way to say tangency is a sketch constraint.
- **Loosen the tangent certificate to hold the parting,** so the edge certifies as `TangentIntersection`. This asserts a touch where the surfaces definitely cross, 3e-6 from the real one. It was withdrawn in PR 9727, rightly.
- **Refuse only at the door that writes the edge** (the direction of PR 10486: every writing door reads the meter so the stored class matches). This cures item 2 only. It keeps the class stored and in step by hand across about a dozen doors, and makes validity depend on history. Under PR 5216 there is nothing to keep in step. The doors still need the narrower-run lever for their own decisions; that part of PR 10486 stands.
- **Store `OnPair` for the gap.** This is honest about conditioning, since a band move slides the crossing by ε/sin θ. But it goes stale as `TransverseNotIntrinsic` if the face later widens. It is second best, and close.

**Reversibility.** The recommendation only stops refusing, and adds no stored state, so it is easy to tighten later. PR 10099 as built is equally reversible. PR 10486's spread is the costly one to undo.

## Confidence per claim

- **Sure:** the two readings differ and the gap regime is real (arithmetic above).
- **Sure:** `[edges]` and PR 5216 already say that the class is not stored and that a construction does not measure its own joins; `rest_by_wedge` is marked interim.
- **Sure:** `certify.rs` runs the wedge classifier as `Intersection`'s transversality whatever the selector, and `Structural` today has only `SharedRow`.
- **Likely:** no reader needs more of an aligned no-parting edge than "seam within the band". I did not audit every reader of `ContactMark::Tangent`, `Locus::Tangent` or `one_record::rest_plane_on`. Any that reasons from exactly parallel normals must ask `d` or the certificate, not `m`.
- **Likely:** today's means 1 to 3 are enough for both of LEVER's cases. Not run.
- **Unsure:** that the 8 and 9 decimal refusals on main are the `d` band.
- **Unsure:** how witness curves beside spline faces behave in the gap. I left them refusing.

## For the orchestrator

- **This is an `[ev]` question.** It reverses a consequence Ev approved and rewords a design page. One question would do: "Is an edge whose faces do not part past the band, and whose material lies on opposite sides of it, legal whatever its surfaces' angle, with its description certified on its own terms?" On yes, means 1 to 3 go onto PR 10099. On no, PR 10099 merges as built and the typed-sketch refusals are the documented recourse.
- **Sequencing, apart from the ranking:** the clean state is SELECT's. If it is far off, means 1 to 3 are a deliberate interim and should be marked *Not yet* against SELECT's row.
- **A check I did not make:** `offset_restate` and `replace_face` rebuild an `Intersection` from its pair. On a gap edge the re-section is ill-conditioned, so each should ask its own margin there.
- **Off the question, not filed:**
  - LEVER's `ROUNDING = 2⁻⁴⁰` in `section_run.rs`, against the geom-core rule that no site holds a rounding bound.
  - `Finish.ResultNotAtRest` naming the kernel and not the cut.
  - `validate.rs`'s doc for check 4 still describes the farther-face lever and a two-way "transverse corner or smooth seam" class.
  - The lathe issue should be re-pointed at this fork's outcome.
- **Context I lacked:** the value of K, the probe branches (not read) and PR 10486 beyond its opening. I assumed K is about 10.
