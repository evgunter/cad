## Round 2: recommendation (likely)

**Keep the stored form: a line between two planes is stated in each chart. Add the rule the PR lacks: a reading that leaves the kernel is fixed only as finely as the model fixes the place it reads.**

- **The rule exists already for volume.** DESIGN `[tolerance.measure]`: a claim "holds where no move of the boundary's points by less than ε takes the volume past its bound … Between the two the model does not determine the answer, and the kernel says so." `[intrinsic.epsilon]` says the same: ε reaches a derived quantity through the points alone.
- **Applied to an edge:** moving the two faces by less than ε moves the edge by up to ε / sin θ across itself. In the witness that is 3.3 m. So a distance to that edge is a model fact only to ±3.3 m, whatever the body stores.
- **The stated line is then what a cylinder's seam is:** needed, written once, the same for every reader inside the kernel, and no fact about the part.

Ev's second comment is this principle. The design holds it for volumes, lacks it for places, and `editor-core` contradicts it today.

## What moved me, and what did not

- **Moved, on a fact I can state without the question:** `[tolerance.measure]` defines what a measure may claim, and `crates/editor-core/src/eval/measure.rs` `carrier_of` hands an edge's stored line and end points to `Distance`, `Angle` and `Gap` as exact. My first report said readers "take the stated line" and stopped there. That is right for the kernel's own bookkeeping and wrong for a number or a decision handed out.
- **Not moved on storage.** Ev's first comment is correct that the two forms differ only where the place is unfixed. Stating the line was never justified by the line being a fact. It is justified because faces are trimmed at one place, and today the description names a second (x = 0) that the trim contradicts. That reason survives.
- **The PR body's "where the two faces hand over is stable" is the weak sentence.** It is stable in the recipe, since it moves with the wall. It is not a fact of the solid at ε. The text should say the second and not lean on the first.
- **The other designer's report** has the same gap as mine. Its "What it leaves possible" names the freedom and gives no rule for readers. Its storage argument stands.

## The principle, in the form I would defend

**An answer about a part may depend on where an edge or a vertex is only as far as every body within ε of this one, with the same faces, puts it in the same place.**

- **Today's means:** the place across an edge is fixed to ε over the sine of the faces' angle along it. At a tangency it is fixed to √(2ε / κ_rel). A vertex takes the worst of its edges. Each is read from the faces at the edge, graded, with no threshold and no stored label.
- **Where it stops:**
  - That the edge exists, and which faces it parts, is decided by verdicts as now.
  - Its place *along* the strip is fixed.
  - Anything that comes out the same for every place in the strip is untouched: the solid, containment, volume, the mesh, a later cut's solid.
  - At an ordinary angle the widening is about ε, and nothing changes.
- **Someone said it versus nobody chose it:** the difference is real. In the witness x = 1 is the removed block's side. A crossing found inside a strip is placed by rounding over the sine.
  - **The kernel cannot tell them apart on the body**, and should not try: that would be provenance (`[intrinsic.meaning]`), or a label every trim rewrites, which PR 10745 rejected.
  - **It does not need to.** A place that someone said is read where it was said: the sketch's point, or the tool's face. `MeasurePrimitive::Distance` already takes "a pose … read off a cell or a split's tool". `[topology.body]`: a body is never a source of truth.
- **A consequence Ev should see:** an exactly tangent joint is fixed only to √(2ε r), which is 45 µm at r = 1 m and ε = 1 nm. If Ev wants tangent edges exact, the criterion becomes "how well the description fixes it". Then the stated line x = 1 is exact too, and the second comment goes unanswered. I lean to the first criterion (unsure).

## Inventory: who changes by more than ε when the edge moves in its strip

By reading; nothing run. "Depends" means the answer follows the place.

| Reader | Today | Depends | Should |
|---|---|---|---|
| `editor-core/src/eval/measure.rs` `carrier_of`, edge and vertex arms | stored line, end points, vertex point, decided against ε | yes | widen the enclosure by the place's fixing; a claim inside it is "not determined", as for volume |
| `editor-core/src/pose.rs` `PoseRead::Edge`, into mates and placement | pose taken as exact | yes: a mated part moves with it | direction along the edge stands; the point across is offered no finer than its fixing, and a placement that needs finer refuses, naming the angle (unsure) |
| `names/geompred.rs` `GeomPred::PlaneDistance` on edge or vertex candidates | decided at the band | yes: membership can flip | the same widening; an in-band candidate already refuses typed |
| names (`names/README.md`) | by lineage | no, as far as I read | nothing |
| `resolve/pick.rs` | returns the cell hit | which cell only | nothing |
| `mesh/src/chords.rs` | chords of the carrier | no: same solid | nothing |
| `step-export/src/writer.rs` | writes the carrier and vertex points | no | nothing; the file states the line |
| `step-import/src/build.rs` `on_description` | compares the printed curve with one built from the pair (the other designer's reading) | yes: a round trip can refuse | take the printed line as the statement |
| `topo/src/boolean/edge_join.rs` planar arm | same pair, so one line | yes | read the stated lines |
| `topo/src/straight_edge.rs` `planes_direction` | n₁ × n₂ | direction only | the stated line's direction |
| fillet along the edge | not read | its solid does not depend: the band is under ε wide | refuse on its own width predicate; worth a repro |
| offset, shell, `replace_face` | as in the other report | yes, if they derive from the pair | keep the images while they agree within ε; else find the section or refuse |
| a later boolean or split | a tool vertex in the strip falls in one face or the other by the trim | cells only | nothing |
| the finished-body gate | reads pairs of cells near the edge | a refusal can follow the place | nothing; this is cell bookkeeping. Worth a row if a body shows it |
| volume, total area, clearance between bodies | of the solid | no | nothing |
| the area of one face, if a query offers it | not checked | yes, by strip width × length | widen |
| the viewer | draws the edge | no answer | nothing |

**Two dependences matter:** measures, since an assertion can pass on an unfixed place, and poses for mates, since a second part is then placed a metre off and every later solid follows.

## What the edge stores, and what each side owes

- **Stores:** `Intersection { pair, Structural(image in each chart) }` for every closed-form curve, as in round 1. No witness there, no angle read to choose, no fixing stored.
- **Doors** (`describe_edges`, `describe_section_boundary`, `describe_at_rest`, `reask_pair`'s callers, `slit.rs`, `one_record`, the graft): state or restate the images. A door that finds a crossing inside a strip states what it found; the reading rule covers it.
- **Readers inside the kernel:** take the stated line, never the pair.
- **Readers that hand an answer out:** read the fixing with the place, from one function beside the wedge reading (`geom-brep` C7's reader of the angle about the edge), so no caller meters it for itself (`[one-way.readings]`).

## Design text

- **`[tolerance.measure]`:** widen "a claim on a volume" to any measure. A distance, angle or pose read off a cell holds where no move of the boundary's points by less than ε takes it past its bound. Today's means for an edge is ε over the sine.
- **`[edges]`, the PR's new bullet:** replace "a reader takes the edge's place from that statement. The statement says where the two faces hand over…" with: the statement is where this body trims its faces; the kernel's own steps read it; it is no finer a fact of the part than the surfaces make it, and what is told outside the kernel says so (`[tolerance.measure]`).
- **PR body:** drop "stable" for the hand-over. Drop "only refusing such bodies would prevent that": the reading rule prevents it and the body stands.

## Alternatives

- **Storage alone (round 1, the PR as it stands).** Lost: it leaves measures and mates reading an unfixed place as a fact, which is Ev's objection, and I think it is correct.
- **Refuse such bodies.** Lost as before (PR 10745). Also not needed: the dependence is in a few readers, not in the body.
- **A stored mark "placed by construction" versus "found".** It would let a dimension to the wall's side be exact. Lost: it is provenance, any trim would have to carry it, and the recipe already holds the said place.
- **Refuse every outward reading of a shallow edge past a threshold.** Lost to grading: an assertion already has a "not determined" answer, and a threshold on sin θ would refuse ordinary draft angles. Only a placement, which cannot carry a width, needs a refusal.
- **Keep the witness and widen readers.** The readers would be right, but the description would still name x = 0 against the trim.

## Confidence

| Claim | Confidence |
|---|---|
| The reading rule is `[tolerance.measure]`'s, generalised | likely |
| `carrier_of` reads edge and vertex places as exact | sure (read) |
| Storage stays as in round 1 | likely |
| No said-versus-unsaid mark is needed | likely |
| The tangent-joint consequence, and which criterion Ev wants | unsure |
| The treatment of poses and mates | unsure |
| The inventory is complete | unsure |

## For the orchestrator

- **Two questions for Ev, each a word:**
  1. May `[tolerance.measure]` cover every measure and pose read off a cell, so that a place is told only as finely as ε-moves of the faces leave it?
  2. Does that hold at a tangent joint too (45 µm at r = 1 m)?

  On yes to 1, storage lands as proposed and the readers are rows. On no to 1, I have no answer to the second comment short of refusing the body.
- **Rows to file:** measures on edges and vertices; poses for mates; `PlaneDistance` candidates; import's round trip; the fillet repro.
- **Not read:** the blend's rails, `mate/`, `names/README.md` in full, `resolve/pick.rs`, the viewer, whether a per-face area query exists, how `Gap` reads an edge. The inventory rows for those are inference.
- **Missing context:** how many documents mate to, or measure from, an edge between shallow faces. That decides how much the pose refusal costs.
