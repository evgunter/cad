REVIEW of PR 11263 at 6c1454f54e (diff 68030efd95..6c1454f54e)

VERDICT: APPROVE-WITH-FIXES. No MAJOR, 5 MINOR, 6 NOTE. No wrong body was built in anything I ran. Probes, mutants and a README are on `review/ring-goes-with-its-partner` at 36082adce8 (`probe/review-11263/`).

## MINOR

**M1. A ring that one run placed and a second run then passes through loses its partners, and refuses. (claims 2, 3, 6)** DEMONSTRATED, sure.
- `ring_hunt arcplug 4 5`, `lump ∪ plate`, its 21 segments joined in the order 16,6,7,18,9,5,19,11,10,0,14,17,12,8,13,20,15,3,2,1,4, refuses `RingHomingAmbiguous`. The list's own order builds it.
- Traced:
  1. A run divides the plate's top. Struts at (1.217,-0.191) and (-0.699,0.992) are on the run and stay pending in the old face. Their partner at (0.727,0.972) reads In and moves to the new face.
  2. That face is divided again, and this time (0.727,0.972) is on the run. `in_one_face` has dropped its two segments, since their halves are in two faces, so it reads `Partners::None` and goes pending.
  3. Its join then meets two pending rings in two faces, and `place_pending` refuses.
- With those segments kept in the list (`REVIEW_M=allfaces`) the same order builds the body that the default order builds. So the filter is the cause.
- It contradicts the argument in `home_by_segments`' doc: "`later` leaves out a segment with its halves in two faces, and none of these rings has one: ... that run ... placed this one". It did place it, and a later run undid that.
- Also `arcplug/4 plate ∩ lump` and `arcplug/14 plate ∩ lump`. It is rare: 3 drawn orders over some 7,300 operations run in 4 to 10 orders each, and none in any default order. It is always loud. #11167 refuses arcplug/4's order too.

**M2. Main builds, and this stack refuses, operations of kinds that the body does not name. (claim 7)** DEMONSTRATED, sure. Seven operations in five documents, with the same operands on both sides:
- `EdgeInFace { gap: Shared }`: `holes` 139, 210, 759, each b ∩ a. `EdgeInFace { gap: Unplaced }`: `tilt` 1067, slab ∖ lump. It follows the join's order: drawn orders of 139, 210 and 1067 both build and refuse. The stack also gains some of this kind that main refuses.
- `CoincidentShell { orientation: Same }`: `holes` 195, three operations on (a∖b) with a. It follows the join order of an EARLIER Boolean: turning the list of the first subtract by 2 makes all three build.
- All seven are already so on #11167's head, so they come from below this PR. I did not bisect between 11156 and 11167. The body's "the nine are of two rows" is true of its own draw only. Neither kind has a row that I found.

**M3. The row `a-polygon-of-curved-segments-with-every-site-on-a-run-is-placed-by-nothing` says that no body has been driven to it. 46 of my 1,200 `arcplug` documents reach it.** DEMONSTRATED, sure.
- The least to state: `arcplug 48`, a plug of three arcs with its corners on a frame's hole, flush with a plate (`REVIEW_SHOW=1` prints it). Two or three of the six operations refuse in each. Main refuses them too, so nothing is lost.
- The PR body says the same ("No body has been driven to it").
- Some of them build in other drawn orders, so the refusal follows the order.

**M4. Rules that no row holds.** DEMONSTRATED for the rows I ran (99 unit rows of `chord_join`, `loop_side`, `fate` and `folded_run_rows`, and the 9 Boolean rows of three files), likely beyond them. These mutants leave all of them green:
- `RingSide::Out if pending => None` removed, so a waiting ring that reads Out counts as placed;
- a pending partner in `home_by_partners` read as placed in its face;
- `in_one_face` not filtering;
- a segment on a conic given its chord's middle;
- in `side_of_an_uncrossed_ring`, a middle unread for a reason other than its margin passed over, and unsettled vertices treated as in band.

The first two changed nothing in my draws either, in drawn orders, `inset` and `wedge` included: either they are dead or a row is missing.

**M5. Three doc comments state the old rule.** BY-INSPECTION, sure.
- `JoinError::RingHomingAmbiguous`: "No vertex of a ring says...", only pierce rings are read against the new face, and one in band refuses this way. Now middles, partners and segments are asked first, any ring is read, and an in-band point escalates.
- `JoinError::RingIslandUnread`: "a strut ring's pierce point" for `ring_in_face`, which now reads every ring.
- `paths_rung`: names `rehome_rings` and fate's rehome and says "the ladders do not check it" and that a crossing is answered "with the first". Vertices are now checked (`RingSaid::Crossed`).

## NOTE

- **N1. Over a box the reader can say `Parted` with a vertex still open that a member decides.** DEMONSTRATED on a copy of the function: 1,156 member disagreements over 200,000 drawn boxes, all with an escalation on the record, so the drive should split. The callers in `chord_join` turn it into `SectionInvariant`, a kernel fault, where the cause is an open margin. No box that closed its record gave a side that a member contradicts.
- **N2. `home_by_segments` drops the margin.** `RingSaid::Open(_) => continue` ends as `RingHomingAmbiguous`, where `ring_side` reports the escalation. By inspection, sure.
- **N3. `BooleanNaming::substituted` has another number of rows under some orders** (`arcplug/12` and `/20`, 2 against 3) on one body. Demonstrated. Possibly 11156's or 11167's. The holdings row does not cover it.
- **N4. The splitter passes `&[]` as `later`** (`splitting/join.rs`), though `join`'s doc says it is each segment still to be joined. Nothing says why a split needs none. unsure whether it matters.
- **N5. `StillToJoin.middle` is "where it is straight"**, but a plane and a wall that meet in a ruling are straight and get `None`. sure.
- **N6.** The ring's middles are computed for every ring in `ring_side`, also where a vertex decides. sure.

## Claims

1. **Holds.** With the side of `home_by_segments` flipped, 94 operations of `arcplug` 0-150 and `holes` 0-100 change, arcs among them, and all 94 refuse (`SectionLoopUndecided`, `SectionLoopMixed`). None builds. No crossing refusal ("two sides of a run", "both pieces", "crosses a ring") occurred in any draw.
2, 3. **Hold but for M1.** The refusal at the end is there.
4. **Holds** but for N1. Flush frame and plug over a box (five lengths moved, three bases in and across the band, ±1e-9 and ±1e-6, 120 poses): 18 certify, none against a member.
5. **No disagreement seen.** I compared bodies and did not instrument the two readers side by side. Tubes, forks and pins through a cylinder, a ball and a cone: no loss against main and one gain (`tubes/80`, volumes agree). Torus: 34 operations only, all alike.
6. **No other body in any drawn order.** Refusals do follow the order: M1, M2, M3.
7. **No body differs from main's.** 69,958 operations of four families: 1,140 newly built, seven lost (M2). Where the body hash moves, the 50 I compared cell by cell have the same faces, and only the holdings differ, as filed. No volume failed (U + I = A + B, A∖B + I = A, either way round) on either side.
8. See M4. Red as they should be: partners not asked on a curved face, no reading taken as outside, the first partner taken, a silent polygon placed, the flipped side, `keeps_together` off.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, and part of Q8. The first two matter most.
- **One question asked by three loops** (Q1, Q7; `rehome_rings`, `home_by_segments`; sure). The `unsaid` loop, the `reached` loop and the `polygon` growth each compute which rings are connected through `later`. Asked once, over the rings joined by the segments not yet joined, with any placed member speaking for all and then the middles, it would need no passes, and with every segment in the list it would cover M1 as well.
- **`home_by_segments`' doc is a proof that nothing enforces, and one step of it is false** (Q2; M1; sure). It is longer than the reasoning that it defends in code.
- **`rehome_rings` cannot be followed cold** (Q7; sure). It holds `homes`, `unsaid`, `waiting`, `carried`, `left`, `silent` and `self.pending`, and a ring's state is spread over them. An enum of a ring's state would say it. Sentences I had to read three times: "By what each is still to be joined to, and a ring on a curved face that nothing placed is joined to, by the new face"; "whichever face it is of, that run encloses".
- **`fate::rehome` walks a ring's edges by hand for their middles; `ring_middles` is the same walk** (Q1; sure). The new one takes each edge once, fate's takes a dangling edge twice. The two `placement_on_carrier` closures are near copies as well, and differ in what off the carrier means.
- **Vertices are deduplicated in `ring_in_face` and in neither other caller** (Q1; sure).
- **`type Said<E> = Result<bool, Result<E, RingSaid<E>>>`** (Q7; likely): an `Err(Ok(e))` that means "open" is hard to read. A small enum would do.
- **Arguments packed in pairs to stay under the lint**: `(segment, later)`, `(curve, later)`, `(piece, kept)`, `(oldf, remainder)` (Q7; sure). Only the last is one thing.
- **Two readers on a curved face** (Q1): filed by the author as P2, fairly.

## Ran, and only read

- Ran: the hunt on main (fd87bd8bc9) and the head; drawn orders on the head; chosen poses on 68030efd95; boxes; the reader's fuzz; 12 mutants; the PR's Boolean rows. All at default ε, opt 1.
- Only read: the tracker rows, ERROR-DESIGN's E6 not at all, `read_in_turn` only through its use. I did not run the suites, 1e-6, the author's `wlong` and `chain` families, or a split. Two torus documents ran out of time on both sides. The mutants ran against the rows named in M4, not the whole of topo.
- One correction to the brief: the 34 flipped bodies are of `inset`; the same holds over 94 operations of mine.

---

PR 11263, addition: beside PR 11206 (merge 1a06ae75cf). My report at 6c1454f54e stands, with one more MINOR (M6).

**Do they answer one question twice? Yes, on a curved face** (sure, read). 11206's `path_ring_side` and this unit's `ring_in_face` both ask which side of `newf`'s own boundary the ring is on, by a path that arrives at that boundary with the face on the loop's left. Neither needs a point outside `newf` any more. On a plane nothing overlaps: vertices, middles, partners and segments are this unit's alone.

**This unit's reason for the second reader is gone where I could test it.** `ring_in_face`'s doc and the closed row `a-ring-clear-of-a-run-on-a-ball-...` rest on "a path needs a point outside `newf`". On main at 1a06ae75cf, without this stack, ball 32 builds in all three operations I ran (ball∖tube, ball∩tube, tube∖ball) at all 16 pairs of first corners. DEMONSTRATED. Not shown: the same rings under your join order. I did not build the merged tree. So after the merge, take `ring_in_face` out and run `a_bored_prism_meets_a_round_body_in_every_order`. If it stays green, the reader may have nothing left to do, and the P2 row `a-ring-on-a-round-face-has-two-readers-and-needs-one` is to be rewritten either way: its table measured the old path.

**M6 (MINOR). `ring_in_face` panics in a build with debug assertions, where main refuses typed.** DEMONSTRATED, sure, at your frozen head.
- A ball of radius 1 with a hole at azimuth 30 to 50 (or 5 to 15), less a wedge from its axis over both poles with a side on the ball's seam: `seam_wedge.rs`, `near` and `in`, 8 operations. "a point ladder's rung left a reading over a box", backtrace `rehome_rings` → `ring_in_face`. `side_of_an_uncrossed_ring` is the agreeing ladder and the face door the rung.
- 1a06ae75cf refuses all eight `RingHomingAmbiguous`. So does your head without debug assertions.
- It is the known false assertion (`work/attempts/a-rod-less-a-cross-pin-panics-in-debug-...`), reached by a new way. `climb_agreeing`'s doc says that no agreeing ladder reads such a reader; this one does now.

**Where they could differ**
1. **Two pieces of no width.** 11206 says nothing there on purpose, since the path cannot tell the empty piece from all the rest of the ball. This unit then asks the door of `newf`. `sphere_region` leaves a slit's two edges out, and `region::slits_only` says that a face of slits alone covers its surface, so the door would say In for either piece. **That would be a silent wrong side if `newf` were the empty one.** BY-INSPECTION, unsure that it can be reached: slits pair only where the two carriers are stated alike. I drove that pose at your head in every turn of the list, both operand orders, three hole places: it builds the right volume or refuses, and no volume is wrong. After the merge I would not hand on to the door where the path is silent for width, and would keep that pose as a row.
2. **One thin piece.** 11206 says Out by the width. The door never gets asked, so this holds only while the path goes first.
3. **Agreement.** The path takes the first point that decides (`Answering::Any`). The door asks every vertex, and refuses where two part. A ring that the run crosses is loud by the door and silent by the path.
4. **Points asked.** The path asks vertices only, the door the middles of the ring's edges too. So a ring with every vertex on the run is the case that only `ring_in_face` can place. I have no body that reaches it.
5. **Over a box.** The path escalates in band, and does not go on. What it hands on has every reading decided, as this unit's rule needs. By reading, 11206 keeps that: a width in band is a kept rung as well.

**The merge** conflicts in `chord_join.rs`, `ring_path.rs` and `sphere_island_rows.rs`. Stale after it, beyond the conflicts: `ring_in_face`'s doc ("A path needs a point outside `newf` to run to, and takes it from the old face's outer loop"), and in `rehome_rings` "on the run or on a path of no direction", since a thin piece is now a third way to say nothing.

Probes: `seam_wedge.rs` and `ball32.rs` on `review/ring-goes-with-its-partner`.
