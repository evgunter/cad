ROUND 2 B: a-loops-direction

## What moved me, and which of my arguments is answered

- **Moved by fact 1.** I cited the ruling's second half (the volume's sign, by its enclosure alone) and built on it as if it were the whole. It is the fallback. The ruling's first half reads the side *from outside, off a ray*, and refuses on a pair. I can give no reason of principle for reading a loop otherwise than a shell, only one of means (a loop's area is cheap and exact where a volume is not). So I take the ruling's form. My round-1 sentence "no site refuses for thinness" is withdrawn in that wording.
- **Moved by C's counts on ties.** 15 of 24 runs with a tie and a real region have the tie's order against the geometry. "Ask the record first", as I wrote it, is wrong unless the record says more than it does. I flagged that as unsure; it is now settled against today's record (answer 2).
- **Moved by A on the frame.** Its ending is tier 3's "cycles do not meet" (check 9's contact half), not the embedding question. I named the wrong check.
- **Answered, against me:** question 4. Reading the stored sign of a loop whose non-meeting sides are not definitely apart is a pick, and `[intrinsic.no-guess]` forbids it at the reading when the reading can see it. The ray sees it.
- **Not moved:** breadth or width (the largest disc, held against the band) as the test. Fact 2 is Ev dropping exactly that for a solid, for the reason I gave: it is a second reader of the pair fact at another threshold. And the area's sign stays, trusted, where no ray reads.

## Answers

**1. One dimension down, clause by clause.**

| The ruling, for a shell | For a loop |
|---|---|
| Read from outside it, off a ray aimed at one of its faces, by the signed count of its crossings | Read from outside the loop, off a ray in the face's surface aimed at one of the loop's edges (today's means: along the edge's normal at its middle), by the signed count of the loop's crossings. |
| A ray that meets an edge within the band counts half a crossing for each face there | A ray that meets a vertex within the band counts half a crossing for each edge there. |
| It refuses only on two faces that do not meet whose crossings lie in band of each other | It refuses only on two edges that do not meet, and that no record makes one place, whose crossings are not definitely apart. That is a pair finding, with the pair's lever. |
| One that meets a corner or a wedge reads nothing | One whose crossings are two edges that do meet, within the band of each other, reads nothing. (A plane has no cell below a vertex, so the corner clause has no separate case.) |
| Where no ray reads, the volume's sign decides, by its enclosure alone, so how thin a result is gets judged by its pairs alone | Where no ray reads, the area's sign decides, by its enclosure alone, so how thin a region is gets judged by its pairs alone. |

Two things a loop needs that a finished shell does not, both before the ray: edges run both ways are dropped, and a run that is a recorded pair is the record's (answer 2). What falls out of my round 1: the area stops being the first reading and becomes the last; a refusal at the reading exists, on a pair.

**2. The runs with a record.** Neither "record first" nor "geometry first" as stated. **A record answers only for the run it is a record of, and that is told by keys.** A tie today holds the two strut halves at the ring vertex. It says the chord leaves along a tied ray; it does not say the run comes back along the partner. So:
- The record must let the joiner say, without measuring: this run, with null scaffolds and both-ways edges dropped, is exactly the partner germ's chord, ending where the new chord ends. Either the tie gains its two chords' edges as they are minted, or the test is derived from the tie's other strut half (I did not check which the joiner can do today; unsure).
- Such a run encloses nothing by what the operation already decided (`[verdicts.closeness]`), so the tie's order answers and no geometry is read. The tie's order was itself decided by how the two chords nest (`vtxfac::germ_order`, `tie_breaks_after`), so it is not a guess.
- Every other run with a tie at an end is an ordinary run: the ray, then the area. I expect all of C's 24 to be these, and all 80 to pass the key test. **That is checkable on C's dump and decides this answer**; I did not run it.
- A's requirement (the run within ε of what the record names) re-measures a coincidence already decided. C's (none) lets a tie answer for a thin real run that only starts on the tied ray. The key test needs neither. The slit arm is the same rule: the run is the slit's two edges or their glued copies, by keys.

**3. A second judge?** Under the ruling's form, no. A ray refuses only when two non-meeting edges have crossings not definitely apart along it, so their least distance is not definite either, and the gate refuses that pair too. It never refuses a loop whose every non-meeting pair is definitely apart: the equilateral triangle, the 12ε needle, the 12ε arc pair and C's 28 slabs at the band's edge all read (by a ray, or by the area where their only close pairs meet). Breadth refuses some of those, which is why it is a second judge. The author of a refused loop is told what the gate would tell them: these two edges are too close, move one.

**4. A guess?** Yes, as I had it, for a non-meeting pair. What is built on the sign before a gate: the face partition, then the classification of each piece, then which pieces are kept. Every later reader reads the same stored sign, so nothing looks wrong: the person sees a body, with a face thinner than the tolerance, until a gate searches. `[verdicts.consumers]`' "at the reading or at the gate" is enough only where a gate will certainly see the pair. The ray makes the reading itself refuse, for free, in the cases a ray can see. What remains read by sign alone is a loop whose only close pairs meet (a lune between two arcs on one chord, a needle): there the ruling for a shell also leaves it to the pairs, and so do I.

**5. Check 6 and the face.** C's sentence (a point clear of the face's whole boundary) is a judgement of thinness, the depth that fact 2 dropped, and is not wanted beside tier 3's own clause and the embedding question. Check 6 reads each loop's direction by the one reader and refuses only a definite contradiction; a loop the reader gives no direction (a slit ring) is exempt, as A says. **The frame ends at tier 3, check 9's contact half** (`RingMeetsOuter` at Zero, `RingContactEscalated` in band): "its cycles do not meet". On a plane that exists. Off a plane it does not (fact 3), so there the frame ends nowhere today.

**6. The sites off the operations.**

| Site | One answer | Traced |
|---|---|---|
| `chart_region` orientation | Measure nothing: role and sense state it (all three agree). | The site only. No caller traced. |
| `props` signs | A's: the flux needs no sign; a hole's direction is read of the hole and compared with the outer loop's; loops that wind a closed chart are read together. On a finished body the side is the stored sense. | `face_extent` and the site docs only. Sphere and torus arms not traced, as A says of its own. |
| `face_extent` | Remove the band. Keep the arm that an enclosure wholly below zero is a defect. C's `DegenerateFace` on no clear point is depth again. | The function; not its callers. |
| `chart_region_area` | A and C's: a point definitely inside both faces (`interior_witness`). This is not a second judge: it tells an area contact from a line contact, which *is* a pair reading, and a distance is the right number for it. | Not traced. |

**7. Before the embedding question lands.** Refusals that go: every Zero and in-band mean width. What then ships that should not:
- a region whose only close pairs meet and are closer than ε (the lune, a sub-ε needle), from any operation;
- the frame round a hole off a plane, and any face `face_extent` or a `props` sign refuses today.
What no longer ships, against my round 1: a strip or a horseshoe whose sides do not meet. Order that avoids the rest: the operations' sites can convert at once if Ev accepts the lune under the *Not yet* that `[topology.tiers]` already carries; `props` and `face_extent` wait for check 9's contact half off a plane (`work/restfront/check-9-meeting-arms-...`, P3 today, which this makes a blocker and so not P3). The embedding question is P0 and being built (fact 4), so waiting for it is the cautious order and costs little.

**8. The words.** One text, in `[topology.operators]`, after "Orientation is one rule" (A's place: that bullet says what direction means, this says how it is read; tier 3 and the booleans then cite it):

> **Which side of a boundary is inside is read from outside it.** A loop's direction round its face is read as a shell's role is ([coincidence.booleans]): off a ray in the face aimed at one of its edges. The ray refuses only on two edges that do not meet, and that no record makes one, whose crossings are not definitely apart; where the edges it crosses meet, it reads nothing. Where no ray reads, the sign of the loop's area decides, by its enclosure alone, so how thin a region is gets judged by its pairs alone. An edge a loop runs both ways bounds nothing and is left out first; a loop that is only a recorded pair has no direction, and its record gives the order. *Today's means:* the ray leaves the middle of an edge along its normal.

`[intrinsic.epsilon]` needs no change; I withdraw my round-1 clause there.

## The plan

- **Unit 1, right under all three answers: structure, and one home.** The surface-boundary stage in `loop_winding` with an `EnclosesNothing` answer; the ring lane's key test for a recorded pair, replacing the dispatch on the `Zero` and on the error's text (`glued_slit_roles`, `pinch_ray_refusal`); `fate::ring_winding`, `loop_turn` and `certify_section_area` routed to the one reader; `loop_sense` and `certify_section_area` made one reading. `2A/P` still decides the remaining loops, so no acceptance changes and nothing ships that does not ship today. Touches `loop_winding.rs`, `boolean/join.rs`, `boolean/fate.rs`, `splitting/join.rs`, `sweep`'s `contact.rs`.
- **Unit 2: the reader.** The ray with its pair refusal, then the area by `Margin::sign_of`; `2A/P` leaves the operations' sites. Waits on Ev's rule, and on Ev's answer about the lune.
- **Unit 3: `chart_region` orientation deleted.** Independent of everything; it measures nothing.
- **Unit 4: `props` signs, `face_extent`, `chart_region_area`.** Waits on check 9's contact half off a plane.
- **Unit 5: the audit rows, the module docs, `[tolerance.margins]`' *Not yet*.**

If Ev rules against me on one point, what in unit 1 is undone: on the tie (geometry always first), the key test's branch moves below the reader, a few lines; on anything about thinness or the ray, nothing, since unit 1 holds none of it.

## Final state

A loop's direction is asked in one place, in this order: edges run both ways are dropped; a run that is, by keys, a recorded pair takes its record's order; otherwise a ray from outside reads it, refusing only on a pair of edges that do not meet and are not definitely apart; where no ray reads, the sign of the area decides, alone and trusted. Nothing holds an area against ε, nothing searches for a largest disc, and a loop is refused in an operation only for what the gate would refuse it for. Thinness between loops is tier 3's (cycles do not meet); thinness of a region whose close pairs meet is the embedding question's.

## For Ev

1. Is a loop's direction read as a shell's role is: from outside off a ray, refusing only on a pair that does not meet and is not definitely apart, with the area's sign alone where no ray reads? (If no: is it breadth, which refuses some loops the gate passes, or the bare sign, which never refuses at the reading?)
2. May a record of a coincidence give a run's order only where the run is that coincidence's own pair, told by keys and not by measuring?
3. Until the gate asks the embedding question, may a region whose only close edges meet (a lune under ε between two arcs on one chord) pass an operation, as the *Not yet* in `[topology.tiers]` already allows, or do the operations' sites wait for the gate?

## Confidence and what I did not check

- Sure: breadth is depth one dimension down (fact 2); the ray's refusal implies the gate's.
- Likely: the ruling's form carries to a loop as tabled; one ray decides an ordinary loop at the cost of one pass.
- Unsure: that the key test separates C's 24 from its 80; the ray on curved faces and spline edges (none of us prototyped it; the point-in-face doors read the same crossings). My reading of "in band of each other" for a pair *within* ε: I refuse it unless a record makes the pair one, since a recorded self-touch is legal; the ruling's words do not say.
- Run this round: nothing new. The round-1 numbers stand; the ray is designed, not built.
