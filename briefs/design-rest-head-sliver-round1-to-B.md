# Round 1 to designer B: a rest's head that stops short beside a thin sliver

You are designer B. Below is designer A's first report, verbatim. Read
it against your own first report. Then send the orchestrator
(`session_018u3gVFQSECnnYvnvggrF2a`, `send_message` of the
`claude-code-remote` MCP server) a round-1 report, first line
`REST-HEAD-SLIVER R1 B`, ≤80 lines:

- What moved you, and what did not; whether A answers any argument of
  yours, and whether you answer any of A's.
- Your recommended final state now, stated whole (it may be the same).
- On the two points where the reports differ, say plainly where you
  stand:
  1. **Reach.** One report decides a piece's feet *inside* the face's
     trim; the other also reads a piece against a *boundary edge's
     carrier* (dimension 1, curved pieces or curved edges), with a
     measured EMBEDCORNER case whose feet lie on the boundary edge.
     Does your final state decide that case, and how?
  2. **The spelling of the inside test.** A capsule cover in
     `cell_region` (a segment plus a reach, cleared of each stop by a
     segment-to-stop floor), against the piece's own distance to each
     stop exceeding its height plus the stop's error. Are these one
     reading or two, and which is the final state?
- Whether this is a question for Ev at all, and if the sibling trim-floor
  row (built now on `embed/rest-trim-bound`) should be the same
  placement of a piece's feet with three outcomes.

Same rules as before: work alone, name no model, push nothing except to
your probe branch.

---


## Recommendation (likely)

**A head is bounded from above by the distance to a carrier whose foot is decided on the entity, at each dimension of the other face's closure: its surface, each boundary edge's curve, each vertex.** A piece of the edge is within the level where, for one of those carriers, (1) the piece's distance to the carrier is at most the level over the piece, and (2) the piece's feet on that carrier are decided on the entity: for an edge, within its span; for the face, inside its trim. Convexity ("both ends suffice") stays as the cheap way to do (1) on a flat carrier. The Lipschitz arm stays as the fallback.

(2) for the face is the cell region's own argument with a different connected set. The feet of a piece are a connected set of the carrier. It is clear of a stop where the piece's own distance to that stop (metres, edge against edge on their carriers, which `NearRun`'s low end already reads) exceeds the piece's height over the carrier plus the stop's certified error. One foot placed by the point door then decides the whole set. No chart box and no ball is involved, so a long thin set costs nothing.

Why: the head's question is one-dimensional (an edge's feet against a trim). Today it is answered with a two-dimensional tool that is exact only at dimension 0. The probe below shows the two failures in hand are different gaps of the same missing reading, and the lane's two candidates close only one of them.

**Second, independent of the first (sure):** a rest that reads in the band after a head that stopped on its budget must refuse as a budget, never as `Sliver`. See "The refusal".

## Premise check: the EMBEDCORNER Slivers are not the traced mechanism (measured)

I ran `rest_census` on the at-rest junction witness (z ∈ (0,1), box along y = 1) at `269709f2a1`. Probe not pushed; it is 30 lines appended to `a_box_along_a_fillets_line_arc_junction.rs`. Five of the six ops read every rest Clear. `B ∖ A` reads 8 of 60 rests `InBand`, in two shapes:

| edge | read against | head's chord | rest | true leave |
|---|---|---|---|---|
| line along y = 1, z = 0, into the junction (0.8, 1, 0) | the fillet's Cylinder face | 6.12e-5 | InBand 9.77e-9 | 6.63e-5 |
| the fillet's arc at z = 0, from the junction | the Plane y = 1 | 5.06e-5 | InBand 6.77e-9 | 6.63e-5 |

- Both leave the shared vertex tangentially: d = s²/2r, r = 0.2.
- In both, the edge lies in the end plane z = 0, so its feet on the other face lie **on that face's boundary edge**, not in a sliver of its interior. No cell of the face is involved, and the cell region is not asked anything that could help.
- What fails is `piece_within`'s boundary-edge arm. It is exact only when the piece and the edge are both straight. A straight piece against an arc gets one foot point of the arc. A curved piece gets only the Lipschitz arm. Either decides pieces about 2·(level − d) long.
- The count fits the budget: N ≈ S/(1.4·level)·atanh(s/S), with S = 6.63e-5, gives about 4,300 pieces at s = 5.06e-5, against `RUN_CUTS` = 4096 (likely; `RestLine` does not carry the head's stop, so I did not see `Cuts` directly). The head times are 0.7 to 4 s.
- That count scales as √(r/ε). No budget is right for it: it is a length gate in disguise.

So the brief's "same shape elsewhere (presumed)" is wrong in its detail and right in its class. In all three cases a head runs out of cuts because no arm decides a piece much longer than the level. The taper lacks the face-interior reading (dimension 2). The junction lacks the boundary-edge reading where one side is curved (dimension 1). I did not probe the lens wall or the ruling witness.

## What the issue is evidence of

`piece_within` has a list of arms that grew case by case: a vertex, a straight edge, a foot point of a curved edge, a station, a plane cell under a ball. Each is an instance of "a point of the closed face is a point of its interior, of a boundary edge, or a vertex, and the distance to it from above is the distance to its carrier where the foot lands on it". Only the dimension-0 instance is complete.

- **Dimension 1** is complete only for line against line.
- **Dimension 2** exists only for a plane, through `foot_uv` and a chart box asked of the cell region. That is the wrong question twice over:
  - The box is axis-aligned in the face's chart, so whether it is thin depends on how the plane's frame sits against the stop. A stop diagonal in the chart makes the box of a long piece square, and it crosses the stop (sure of the geometry; not run).
  - The ball then makes even an aligned thin box undecidable.
- On a curved face, dimension 2 has only a station, a single point, so a head over a cylinder's interior advances two levels per piece.

## The options as final states

**A. The carrier reading at every dimension (recommended).**
- Makes true:
  - The taper's head is about 17 cuts to pass the stop's error, then geometric cuts to the leave at 0.22. The rest starts at the level and clears off the plane exactly.
  - The junction's two shapes read the piece against the boundary edge's carrier: an arc piece against a line is enclosed in closed form, and a line piece against a circle is convex outside it. Log cuts each.
  - Curved faces gain an interior reading through `Surface::foot` and `signed_forms`, which exist.
  - The station arm and the plane-cell arm are deleted; they are degenerate instances.
- Leaves possible:
  - A carrier with no closed-form foot (a spline face or edge) keeps only the Lipschitz arm and refuses on budget for a long shallow head. With the refusal fix that is an honest refusal.
  - A stop whose error is the band (a tangent-intersection, scaffold or moved-body edge, and every edge at `Sym` or `Probe`) leaves feet within a band of it undecided. A head whose height passes about 0.46·level while its feet are still within a band of such a stop stops short. That is the existing row `a-trims-certified-error-is-the-locus-band-not-the-edges-measured-miss`; I would raise it from P3, since fillet junction edges are tangent intersections.
- Ownership: the "connected set against a face's region" argument belongs to `cell_region`: one argument, with two set shapes (a chart cell under its ball, an edge piece's feet under its own distance to each stop). `part_distance` owns only the distances.
- Reversible: yes; it is a means under the clause.

**B. The cell region decides a box by its corners against a straight stop** (the lane's first candidate). It is true as far as it goes, and worth having for the cell region's other consumers, since a ball is a loose hull for any cell. It lost as the answer here:
- it does nothing for the junction shapes, where no cell is asked;
- it does nothing for a curved stop or a curved face;
- the head's verdict still depends on the chart's alignment with the stop.

**C. A corner sector** (the lane's second candidate). It lost: it is special to a vertex between two straight edges of a plane face, it is a second representation of "inside the face" beside the point door, and it does nothing for the junction.

**D. A larger budget, or smarter cutting.** It lost: the piece count scales as √(r/ε) on the Lipschitz arm and as 1/angle in the sliver, so any constant is a length gate.

**E. Do not certify the head: take the largest rest that clears.** It lost: PR 9619 already rejected conceding uncertified stretches. A return can hide in an unread head (the neck prism).

**F. Move where the head ends** (a wider level, or the rest asked from a lower level). It lost: PR 9619 rejected a gap wider than ε as a new dial, and neither change moves a head that stops at 1.4e-10.

## The refusal (sure)

`split` drops the head's `stop`, and the trial wiring maps any rest `InBand` to `EngineRefusal::Sliver`. PR 9619 names three refusals: a return (a point within the band past a point more than the band plus ε away), an edge with no rest, and a reading undecided at its budget. A rest in the band after a head that stopped on `Cuts`, or on `Floor` short of a piece decided past the level from below, is the third. Reporting it as the first tells a valid body it has a sliver.

Final state:
- `Split::Rest` carries how its heads ended.
- `Sliver` is returned only where a point past the level, from below, stands between the shared end and the in-band point.
- Otherwise the refusal is `Budget`, naming the edge.

This holds under every option, and it is what makes A's leftover cases honest.

## Ratified text

Nothing in `[topology.tiers]` needs to change for A.
- "A head is asked its greatest distance to the other face, bounded from above by points decided on the face" holds as written: a foot decided on the face, on an edge or at a vertex is such a point.
- "Nothing asks where on the face the least is attained" holds too. Its provenance is PR 8452: Ev asked "do we actually need the nearest point for this? … if it's just proving a distance bound then it may not be necessary", and the sentence itself is agent-written and was approved. A uses the foot as a witness for a bound from above and never claims the least is there.

So I think this is **not a fork for Ev**: it is a new means under a principle already ruled. The `crates/topo/README.md` row for `cell_region.rs` is re-worded with the change.

One thing may be Ev's. The sibling row being built, `a-rest-parted-from-the-other-face-only-through-its-trim…`, proposes "a piece whose projection is decided wholly outside a plane face is at its boundary distance". That is the Outside half of the same feet-against-trim placement, used from below, and it does assert where the least is attained (on the boundary). If both land, they should be one placement of an edge piece's feet, with three outcomes:
- Inside: the carrier distance, from both sides.
- Outside: the boundary distance, from both sides.
- Undecided: between the two.

The sentence "bounded from below over the face's surface less what is decided outside its trim" then describes one means of two. I would put that re-wording to Ev with the sibling's PR, not here.

## Confidence
- The probe's two shapes and their numbers: sure (measured).
- That they are budget stops: likely.
- A decides the taper and both junction shapes in log cuts: likely (argued from the closed forms, not built).
- B's chart dependence: sure of the geometry, not run.
- A is a means and not a fork: likely.
- The refusal fix: sure.

## For the orchestrator
- **Brief error:** the EMBEDCORNER Slivers do not sit "beside a plane face's trim" in a sliver. They sit on a boundary edge, and half of them are read against the Cylinder.
- **Not checked:**
  - the lens wall;
  - the ruling witness's 136;
  - the turned pose (the probe was stopped after it read five of the turned ops Clear, before `B ∖ A`);
  - whether the taper's stops carry a certified error or the band (the argument holds either way: at the band the two arms overlap by 10% in t).
- **Defects off the question:**
  - `RestLine` should carry each head's `stop`; without it a census cannot tell a budget stop from a leave.
  - `foot_on`'s Gauss–Newton guess is the only curved-edge foot, and A replaces it for the bound.
  - Neither is filed. I pushed nothing and committed nothing.
- **Working tree:** this session's checkout is detached at `269709f2a1`, clean.
