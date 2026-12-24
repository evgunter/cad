# Designer B: a span within the zero band from end to end

## Recommendation (likely)

**A span certified on the surface from end to end lies in the surface, and that is the pose's answer (`Pose::Lies`) for the span, whatever its carrier does beyond it.** No root in or near such a span is a meeting. A boolean treats the piece as it treats any edge lying in a face: its ends are read, it is split wherever it meets the face's boundary, and a piece inside the trim is an ON event (a coincidence, recorded at the door), not a crossing.

The rule behind it: **a meeting is the stretch of the span that is on the surface, and a root only witnesses it.** What the stretch holds decides the answer:

| The on-surface stretch holds | Answer | Today |
|---|---|---|
| neither end | an inside meeting (crossing or touch) | same |
| one end | that end's meeting (the end rule) | same |
| both ends | the span lies | a point placed by chords, or a refusal |

This is a design question only in its third row. I think one answer is plainly right there. The real choices are where it is decided and what the consumers owe.

## Premise corrections

1. **"Nothing says that the span lies in the surface" is not quite so.**
   - `Pose::Lies` is documented as "the span lies on the surface over its whole length", and `within_band::read` reads a carrier over a span.
   - The gap is that `pose` asks that reader only on arms where "no rung excludes `Lies`" (`pose.rs` module docs, `unless_lies`).
   - The excluding rungs are facts about the carrier's class (a definite discriminant, swing or second harmonic). They prove the carrier does not lie; they say nothing about a short span.
   - So this is a defect in how `Lies` is excluded, not a missing concept.
2. **The line × plane arm already gives the recommended answer.** `within_band::line_on_plane` asks the two ends "and nowhere else": a line whose ends are both within ε of a plane lies in it, though its carrier crosses at a tiny angle. The curved arms are the outliers.
3. **The clause is not Ev's.**
   - "A root so linked to both ends belongs to neither" entered as an implementing lane's commit (`b130054`, PR 7920, 2026-12-02).
   - It reached the README in the rewrite PR 9945.
   - PR 7887, which Ev approved, states the end rule without it.
   - PR 9733 (the gap end) did not rule on it, though the tracker row cites it.
   - I found no comment of Ev's on 7920 or 9945 through the API. The orchestrator should confirm.
4. **The case is not confined to short spans beside shallow crossings.** A straight edge under about √(8Rε) long with both ends on a sphere (0.09 mm on a unit sphere at ε 1e-9) is within the band throughout. A touch whose in-band arc (`Touch::arc`) covers the span is the same case. Neither needs a root inside the span joined to both ends.
5. **"Past the root" is not a separate case.** C5 reads the boundary (step 3) before the inside (step 4), so a boundary meeting on any stretch where the span is on the surface splits it, wherever a root lies. "Between such a root and its end" in the PR 10433 sentence is narrower than its own principle.

## Why it is right as a final state

**The reading goes one way with ε (sure).** Fix the tolerance and lengthen the span. It lies; then its ends enter the gap and it refuses (PR 9733); then it crosses. Today "crosses at a point" is answered where every point is within ε, so a side is decided inside the band, against `[verdicts]`.

**It is what the surrounding ratified text already says (sure).**
- C5, two curves: "A meeting is where a span is certainly on the other: a point … or a longer run"; and "A span meets a face in the same words."
- DL5.2, as Ev ruled on PR 9181: a root and a feature within the band of each other "are one meeting". A root one with both ends makes one meeting that holds both ends, which is the span. "Belongs to neither" says the opposite.
- `[verdicts.consumers]`: a structural act on Zero acts and is recorded. Certified within ε is Zero.
- `curve_pair::span`'s own module doc concedes the fact: "the span is then on the object from end to end".

**A piece with both ends on the surface forces it (likely; reasoned, not run).**
- Call the piece `e`, an edge of body B, and the surface S, of A's face F.
- Each face of B through `e` cuts S in a section curve.
- That curve shares both of `e`'s end vertices within ε and stays within ε of `e` between them.
- Two edges with the same ends, within the band throughout, are one edge.
- Under today's answers the result either holds that zero-width pair or refuses downstream with a message about a crossing "away from that face's edges":
  - `Inside`: `e` is split at the root and its halves classed on opposite sides of S.
  - `End`: the rest of `e` is classed off S.
- With one end decided off, the pair shares one vertex and parts at a decided angle. That is a sharp corner and valid, which is why the end rule alone is right there and why main builds the 59.
- The lying reading becomes necessary once the boundary split makes a piece with both ends on S inside the trim. This happens at a seam (F on both sides) or at a rim past the root.

**Worked example** (the block edge by the cone's seam). Along the edge the order is: end E (0.5ε off the wall), root R, seam meeting X, then the point where the edge leaves the band, then the far start (off).
- Step 3 splits at X.
- Piece X to start: X is on S, R lies past its end X and is joined to X by a run on S. So X owns the meeting, and the piece leaves at a decided angle.
- Piece E to X: both ends on S and certified on S between. It lies in F and is the section curve there; nothing is made at R.

## The design

1. **`pose` owns it, asked of the span.**
   - The lying question arises only where both ends read on the surface. C5 step 2 reads the ends first anyway.
   - One point of the span decided off answers "not lying".
   - Certified within the band answers `Lies`.
   - In the gap it escalates, as C5's pose sentence already says.
   - A surface with no method for the certificate (a spline, today) refuses as not built, beside the rule.
   - No carrier-class rung excludes `Lies`.
   - Today's means: `within`, reached from every arm instead of some.
2. **`cross` has no both-ends arm.** After a pose that is not `Lies`, a root inside the span joined to both ends by certified runs contradicts the pose. That is a kernel fault (`MeetFault::Contradiction`), failed loud. The closed-span clause ("in a closed span's gap, joined to both, is each end's") stands.
3. **The boolean.**
   - Order per piece: topology; ends; boundary meetings, each splitting the span; then the inside.
   - A lying piece takes the existing lying lane (`reduce::lying_on`, `SpanVerdict::LiesOn`, `CurvedEvent::Lies`, `fate::Lies`).
   - Inside the trim it is an ON event, recorded at the coincidence door, with the edge's own description kept. B's faces through it are sided by their parting from F along the whole edge (C7).
   - Outside the trim it is no event of F.
   - If B's face is itself within the band of S along the piece, it is the co-surface question, as now.
   - A kind pair with no lying arm refuses typed, naming that the edge lies in the face, with the tilt or offset as its lever.
4. **Text that becomes false** (sure): `SpanVerdict::NoInterior`'s doc ("distinct certified roots also certify that the edge does not LIE … no line lies on a sphere or a torus") and the `(Zero, Zero)` arm's comment ("its interior meets this face nowhere"). With (1), `NoInterior` is reached only after a decided-off point excluded lying, so the conclusion holds from that point and not from algebra.

One sentence per admitted case:
- **Root inside, joined to both** (rows 1 to 3 of the tracker row): `Lies`.
- **Root's chord in the gap** (row 4): `Lies`; no chord is asked.
- **Short chord with roots at both ends, or a covering touch arc:** `Lies`.
- **Both ends on, middle in the gap:** escalates.
- **Both ends on, middle decided off:** two end meetings, as now.

## Ratified text I would change

- **C5, the end rule.** Replace "A root so linked to both ends belongs to neither." with: *A span that is on the surface from end to end lies in it, which is the pose's to say, and no root in it is a meeting.* See premise 3 for provenance.
- **C5, the pose bullet.** Say that `pose` reads the span, and that lying is excluded by a point decided off and not by the carrier's class. Mark the current means as means.
- **C5, the boundary clause** (Ev, PR 10433). Widen "on the run between such a root and its end" to any stretch where the span is on the surface. This follows from the ruling's own principle, but it is Ev's sentence, so it goes in the same PR.
- **A sentence for a lying edge in the boolean.** It probably belongs in `crates/topo/README.md`. I did not read that page.

## Alternatives, each as a final state

- **Keep the chord placement.**
  - Decides a side inside the band.
  - The root's place within an all-coincident stretch turns on rounding over the sine.
  - Disagrees with the plane arm and with DL5.2.
  - Leaves zero-width edge pairs, or refusals that name the wrong place. Not coherent.
- **Refuse every such span, typed.**
  - Coherent and safe, and it is what the recommendation degrades to where a lying arm is unbuilt.
  - As the final state it refuses on a Zero, which `[verdicts.consumers]` says acts.
  - It refuses on curved faces what the plane lane builds, and refuses ordinary short chords.
- **`cross` derives lying from the runs** (a root joined to both gives `Lies`).
  - Needs a root in the span, so it misses the chord with roots at its ends and the covering touch.
  - Readers that call `pose` alone (`census::point`, `ring_path`, `splitting::classify`) would then disagree with `cross`.
  - C5 says no reader decides the pose for itself.
- **A meeting that carries its stretch, with "whole span" as one more `OnSpan` value.**
  - This is the general form of `Joined { run }` and `Touch { arc }`, and the "report" form PR 9733 deferred.
  - As the home for lying it loses: there would be two ways to say that a span lies (`Pose::Lies` and a whole-span meeting), and every consumer would have to treat them alike.
  - Giving a `Cross` its in-band stretch, as a `Touch` has its arc, may still be worth doing for the boundary reading. That is a separate question and I do not recommend it here.
- **Do not split at a boundary meeting past the root.**
  - This is main, and it builds the 59.
  - At a seam the section curve is split at the seam, and its vertex stands within ε of the unsplit edge's interior: an in-band vertex and edge pair.
  - It also puts step 4 ahead of step 3.
  - It is acceptable as sequencing until the lying arm exists, not as the final state.

Reversal: the pose change is local and easy to undo. The consumers' lying arms are additive.

## Feasibility, kept out of the ranking

Whether the 59 (and their three sibling operations) build under this depends on the lying lane having an arm for a line lying on a cone or a cylinder inside the trim. Several arms today map `LiesOn` to the frontier. I expect typed refusals with the true reason until that arm is built, so the PR 10433 build leaving "past the root" unread meanwhile is sound sequencing.

## Confidence on load-bearing claims

- The both-ends clause is agent-written and unratified: **likely** (API read; shallow clone).
- Carrier-class rungs exclude `Lies` without reading the span: **sure**.
- The line × plane arm is span-level: **sure**.
- A piece with both ends on S must be the section edge: **likely**.
- Reading with one end off as a sharp corner is valid: **likely**.
- `within_band::read` certifies the tracker row's four spans as within: **unsure**. Its first stage is closed forms of the carrier, so the enclosure stage has to carry it with about 0.7ε to spare.
- A short chord on a sphere reads `Tangent` or two end meetings today: **unsure** (not traced).

## For the orchestrator

- **Not run.** Everything above is read from code and text. The cheapest useful probe is `within` on the row's four spans and on a short chord of a sphere.
- **Not read.** `crates/topo/README.md`, `stretch_reading.rs`, the body of `lying_on`, and the `splice/joined-run-boundary` branch.
- **Assumed.** The finished-body gate treats a vertex within ε of a non-incident edge's interior as in band. If it concedes that near a sharp corner, the "do not split at a seam" alternative is stronger than I rate it.
- **The same question stands for two curves.** A short span within the band of another curve from end to end while the carriers cross. `curve_pair` has `Along` and `Pose::Run`; I did not check that they are reached from a definite crossing angle. Row 4's refusal on `curve_pair_span_end_side` suggests a chord is asked there too.
- **Off the question: two certificates for one claim.**
  - "This stretch of the carrier is within the band of this surface" is certified by `within_band::read` (pose, edge certificate) and again by `carrier_distance::run_reading` (the end rule).
  - If they can disagree on a stretch, the fault in design item 2 is reachable.
  - It belongs as a SPLICE issue: one reader, or a stated reason for two. I filed nothing, since this checkout is read-only.
- **Reach of the gap arm.** "Both ends on, middle in the gap" escalating may be a new refusal where roots sit at the ends by chord. Count it before the unit lands.