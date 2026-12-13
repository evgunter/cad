
## (designer report

(designer report: design-routed-crossing; measured on `origin/embed/wedge-clears` as found, `b5cfbedd5a`, one commit past the brief's `b014f389d8`, a row-text commit only)

## For Ev

**Recommendation (likely): let the embedding question say `Crosses` between two faces that share an edge when it has shown one face passing through the other, by a *change of side*. Add no stop keyed on a depth or a count. One yes/no: may `[topology.tiers]` gain the sentence below.**

Terms. ε is the tolerance (1e-9 m); *the band* is ε to 10ε. The *embedding question* asks whether a body's boundary meets itself. It cuts each pair of faces into pairs of *cells* (chart rectangles). A *certificate* proves a pair of cells meets only on what the cells share. A *routed pair* is a pair of cells of two faces that share an edge which no distance clears; since PR 7994 it is the certificate's alone.

**What is missing (premise check, sure).** The certificate can prove "these two cells do not meet", and has no way to prove "they do". Its answer "split" means "a smaller pair may certify", which is false for every pair holding a real crossing. A reading with one positive finding can only end at a resource bound, so every stop proposed so far (pair depth 40, 80, the pair budget) is a guess at "never", and the measurements show no depth separates a crossing from a valid body that certifies late. The question "which stop" has no good answer; the thing to add is the second finding.

**The finding: a change of side.** Two cells that share nothing are shown to cross when a connected piece of one face stands more than the band off the other face's surface on *both* sides of it, over a part of that face decided inside its trim. By the intermediate value theorem the piece meets the other face there, at a point the two cells do not share, so the boundary is not embedded. Proposed sentence for `[topology.tiers]`, after "A side, and the order it is read at":

> **A change of side.** A pair of cells that share nothing is shown to cross where a connected piece of one stands more than the band from the other face's surface on both of its sides, over a part of that face decided inside its trim. Both readings are distances past the band, with their signs; no separation inside the band is read. That is a crossing, told with its point. A pair neither certified nor shown to cross is split.

Why it does not undo PR 7994 (sure). Your rule there is that between two faces that meet, a distance only clears: a separation inside the band is never read as a coincidence, because two faces legitimately part inside the band beside their edge. A change of side reads no separation inside the band. It reads two distances *past* the band and their signs, which are the two kinds of reading you approved for the certificate on PR 8533. A valid wedge, however shallow, never puts one face past the band on the far side of the other, and the up-to-2ε crossing the certificate concedes beside a shared edge is under the band, so neither can be convicted. It is not the zone you declined on PR 7994 either: nothing reads how far the faces stay within the band.

**What the user is told.** `Crosses`, naming the two faces and the point where one passes through the other, as main told them, in place of "could not decide these two faces" after 65,536 pairs. The witness should say how it was shown (a coincidence within ε between pieces that do not meet, or a passage between faces that share an edge), so that `Crosses` does not mean two things silently.

**Measured** (a prototype on the branch: at each routed pair the certificate would split, look for a common point and read the two sides; `f64`, so a measurement and not yet the enclosure the unit would build; gate build profile, default ε):

| body (crossing) | main | branch head | with the side change |
|---|---|---|---|
| face through its neighbour's inside (fast row) | `Crosses`, 0.2 s | budget, 26.5 s | 7 splits, 0.03 s |
| face-through grid, every setting and pose | 9 s | 759 s | 0.27 s |
| dip through a neighbour, 24 settings | 12 s | 653 s | 0.26 s |
| pipe mitre folded back through its wall (cylinder × plane) | 0.8 s | 707 s | 65 splits, 0.5 s |
| base tipped through a cone's wall (−0.05 tip) | 8.6 s | 644 s | 454 splits, 1.6 s |
| cylinder pierced by a flap on its edge | 0.03 s | 347 s | 6 splits, 0.04 s |
| carvetail loft fold | 0.05 s | 9.2 s | 2 splits, 0.1 s |

Valid bodies, none convicted: the block corner with a thin tool face that a depth stop refused (`Embedded`, 1.0 s); the two-band sliver wedge (`Embedded` in every pose); the clear tongue; the flat cone on its base and the control tongue, both of which main wrongly told `Crosses` (still refused for their own filed reasons, never convicted).

**What it leaves, and what ends those (three kinds; say if any should be handled differently).**
1. *A face's edge or corner within the band of the neighbour, with no passage* (a far corner 0.5ε or 9ε over the other face). Not a crossing, so no finding of this kind applies; measured, it still walks to the budget (772 s). Your PR 8452 ruling already ends it by name: a boundary part that does not meet the shared edge is asked its distance to the other face, ahead of the walk, and refuses "naming the part, the face and the gap". That reading is not built on this branch. It also catches, by name, every crossing that reaches an edge of either face, which between planes is all of them.
2. *A dip or touch shallower than the band, closed inside both faces.* Under the tolerance nothing can tell it from a parting; it is refused at the pair budget, as main refuses its like today. No body we have is one (filed row; curved faces only).
3. *A valid body the certificate cannot yet certify* (the control tongue). A wrong refusal with its own filed row; a stop would only make it quicker, not right.

**Alternatives.**
- *No conviction; build only the PR 8452 distances.* Fewer new words in the clause. A crossing is then a named refusal where it reaches an edge, and a 65,536-pair walk where it closes inside both faces; no point is shown. Defensible; I lean against because the proof of the crossing is available and cheap, and a refusal that names the shared edge for a crossing metres from it misleads.
- *A stop at a depth or count.* Rejected: measured, none separates the two populations, and it lets a number chosen beforehand pick the verdict.
- *A zone about the shared edge with distance asked outside it.* You declined it on PR 7994; unchanged.

**Consequences if yes.** E7 in `docs/ERROR-DESIGN.md` on the branch says a pair of faces sharing an edge at distance 0 "is refused"; it would say such a crossing is shown by a change of side and otherwise refused. That text is the unit's own, not yet merged. Which rejection a failing body is told may again vary with pose (your PR 7319 answer covers it). Reversible: removing the finding returns exactly today's branch.

Confidence: the soundness argument, sure; that it ends every crossing row we have, sure as measured, likely as an enclosure; that kind 1 is the PR 8452 reading's and not this one's, sure (measured); cost on valid bodies, likely small (a search at routed pairs only), measured on few rows.

## For the orchestrator

**Premise corrections.**
- Of the brief's "tongue grid rows 1–13 s → 100–780 s", two are not crossings: `the_control_tongue_is_never_told_it_crosses` is a valid body, and `a_far_corner_back_within_the_band_…` is band proximity. No crossing finding can end them (measured: 134 s and 772 s with the probe on). The far-corner class belongs to the PR 8452 part ask, which is on neither main nor this branch (`part_distance` greps empty in both; it lives on `embed/near-run`, with its own P1 row `the-near-run-part-ask-reads-an-arc-…`).
- "Walks to the pair budget" is not special to routed pairs: it is main's class since PR 8930 (EMBEDCONE's `a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget`). Same root: `Outcome::Split` says "a smaller pair may" with no way to say "cannot". Side change is the "cannot" for crossings; typed-stuck is the one for touches at a shared cell. They should be designed as the same enum growing, not two patches.
- The carvetail fold is a transversal crossing off the seam (probe: sin 0.33, sides ±2e-8 at world (1.0076, 0, 0.5)), not only a wedge inversion at the seam as its doc reads.

**The prototype** (scratch only, nothing pushed; `clearance.rs`, in `Bound::pair` before `match outcome`, env `PROTO_SIDE`): for a routed pair whose outcome is `Split`, `admitted` stations of both cells → `coincidence` (the existing Gauss–Newton) → require gap ≤ ε, both stations `FaceContainment::In`; direction in B's tangent plane leaving A fastest; step out both ways at reaches 2Kε/sin·2ⁿ until the offset from A (read at the foot on A's tangent plane, foot placed `In` A, B's point placed `In` B) passes 2Kε with the right sign. On success it ends the walk (as a `WitnessUnverified` refusal, to see it). Receipts: guard depth 3, 7 splits, 5 probes; dip settings depth 1–11; mitre depth 7; tipped base depth 18; seam cylinder depth 4; carvetail depth 1. With a fixed reach of 100Kε/sin the three dip settings `(5e-5, 1e-2, 1e-3, 2e-2)` were missed (dip about 5 bands deep) and walked to the budget; the reach search fixed them. So the reading must search the reach, and a dip under about 2 bands is kind 2.

**What the unit owes beyond the prototype.**
- An enclosure, not `f64`: existence of a common point of the carriers in a box (interval Newton / Miranda on `S_a(u,v) − S_b(σ(s))`), both chart rectangles decided `CellRegion::Inside`, and the two end offsets decided past the band with opposite signs. Home: `injective`, as `Outcome::Crosses`, so the walk does not go through the distance verifier (`ask.confirms` is the distance table).
- `Crossing` needs the kind of showing; its `distance` field is not the fact for a passage (the two reaches are).
- Rows: a valid body with a station within ε of a neighbour off the shared edge and no passage must not convict (the control tongue and flat cone are those; pin "never `Crosses`" on both, as now). Mutants: sides read without the trim placement (should convict a face passing the other's surface outside its trim); one side only; reach under the band.
- Where to probe is cost only (I probed every routed `Split`; control tongue 134 s against 101 s at head, 65k probes). Probing subtree roots as the exhibit arm does is enough on every row above (all found by depth 18).

**Not measured.** The tipped base's −0.01 tip (the row's pin panics after −0.05); the graze cone row (I do not know whether its 10⁻⁶ pose is a crossing deeper than the band; if it is a valid body it is kind 3); the tour and the whole suites; drum/lune valid rows' cost; Interval-specific behaviour beyond the rows above (both scalars ran and agreed on each). Times are from one 4-core box at `-j 3`, not alone.

**Off the question.**
- `Uncertified { shared, Departure }`'s text says the faces "touch through" the shared edge when the undecided cells may be metres from it (the stop-40 refusals of the tongue rows). If any routed refusal keeps that variant, it should name where the undecided pair lies, not the edge.
- The same side-change reading is valid for faces sharing only a vertex and for a face against itself (PR 8359's classes 2 and 3), where distance still convicts; worth one finding for all cells that share nothing, rather than a routed-only arm.
- The `[topology.tiers]` sentence is new ratified text and E7's is a design choice, so both wait for Ev.
