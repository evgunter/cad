# Review brief: PR 10435, a planar loop's turn is read off a point it winds round, then off its area

- **The PR:** 10435, branch `scalar/a-loops-turn-is-read-off-a-ray-then-its-area`, FROZEN HEAD `518a6847c02e36849a5a5f7d085f1d37f27ee9c6`. Diff: `git diff bdec82403b99c8e1bcc4c392d92b26ff9411f215...518a6847c02e36849a5a5f7d085f1d37f27ee9c6`; compare with main at `bdec82403b99c8e1bcc4c392d92b26ff9411f215`. The PR body is the author's account, and what it says ran is a claim.
- **Unit row:** `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`, the section "The design for the sites that stand (2026-12-23)", unit 2.
- **Implementer brief**, on `scalar/briefs`: `a-loops-turn-is-read-off-a-ray-then-its-area.md`.
- **Tier:** DUAL, letter H. Another reviewer reads the same head at the same time. Every planar loop that a Boolean, a split or a merge orders goes through this reader. A wrong turn builds a face inside out, and a wrong refusal stops a legal model.
- **Ratified text:** `docs/DESIGN.md` `[topology.operators]`, "Which way a loop turns is read wherever …" (Ev, PR 10034), with `[coincidence.booleans]`, `[tolerance.measure]`, `[tolerance.recourse]`; `docs/ERROR-DESIGN.md` E6. The words after "*Today's means*" describe the code and may move with it. The rule before them may not.
- **Your rows** go on `scalar/review-loop-turn-<your label>`, the label in your prompt, pushed. Commits there carry no trailer of any kind, the attribution lines of your session's reminder included. Your report names no model.

## Claims to falsify

Each is my belief about the head, not a finding.

**The proof**

1. **A point is proof.** Where the loop winds round `q` and every edge stands ε or farther from it, no movement of the loop's points by less than ε reverses it. That holds of any closed curve, however it meets itself. Look for a hole: a movement that is not continuous along the loop, a corner shared by two edges, an edge that is run both ways and was dropped before the reading.
2. **The area is proof.** Past `ε·P`, plus `π·ε²` for each cycle past the first, a loop that bounds a region holds such a point: what lies within ε of the border of a simply connected piece, on its inner side, has area at most `ε·P − π·ε²`. Check the argument for loops with arcs, with slits, that touch themselves at a corner or along an edge, and that fall into several cycles once an edge run both ways is dropped. An edge inside the region is charged twice in `P`: is it so in the code? Is `dropped` an upper bound on the cycles past the first in every case? The module's converse (with no such point the turn is gone, by the medial axis) is an argument for refusing, and not for an answer: read it, and say if it is false anywhere.
3. **The premise holds of every caller.** Each door hands over a loop that winds round no point twice. Go through the callers by name. Where one can hand over another, what is read, and is it wrong? The PR says that two of PR 10104's rows plant a run that goes twice round, that both read right, and that it knows of no public door that makes one and has not shown that there is none.
4. **A point is believed only where nothing denies it.** At once where the area, with its sign, is past what a movement can change (`area_past`). Else it is noted, and at the end every noted point has to say the same and the area has to be past the disc's own (`turn_said`, `2·ε²` of the doubled area). A loop that fails this has no one turn, and `crosses` says so. Can a simple loop fail it? Can two readings of one loop, from another starting edge or run the other way, part? The area alone answers, too, where a noted point said the other turn: is that loop always one that the premise rules out?

**The reading**

5. **A curved edge stands as far off as it is said to.** A piece of a curve of length at most `L` lies in the ellipse on its two ends, stands off `q` by at least half of what the two distances have over `L`, and is seen from `q` under its chord's angle. Check `piece_length` as an upper bound for every carrier kind, closed curves and periodic spans included.
6. **What is refused is what a movement could reverse, or a loop thinner than 2ε in the mean that the search misses.** Three things are tried in turn: a point half way from an edge's middle to the nearest other edge, from up to 256 edges (`LOOKED`); the area, after the first 16; and a disc grown at four places on the 16 roomiest edges, whose centre then climbs (`deepest`). The author counts what the search misses against a brute force. Do your own count, on shapes that the author did not draw: long spirals, combs, stars with narrow points, one roomy pocket at the end of a long thin corridor and far from every edge's middle, a loop of 1,000 edges whose one pocket lies beside an edge that is not looked from, a point pushed out of the plane by a tilted frame, a loop far from the origin. The PR counts 46 of 5,291 random thin loops refused though a point stands ε off, the farthest at 1.10ε. A legal loop refused here and built by main is a MAJOR.
7. **How a point was found is no part of the proof**, so the shares, the chords, the discs, the climb and the choice of edges may reach no answer except by finding or not finding. Is there an answer that moves with one of them? They are read by `choose` under the ledger's row for the reader's choices, and over a box they may follow one member: is what comes out then still proved for the whole box?

**The record and the scalars**

8. **The node holds the turn once**, under one name, whatever was tried before it. Look at all five records: verdicts, escalations, marks, K samples, and the symbolic layer's own decision log. `editor-core`'s slow `revalue` rows and the parity rows read them.
9. **Over a box the reading holds for every member**, and a box whose members part refuses. At a dual the turn is the value's. At `Interval` a loop that `f64` reads is read, at a point box at least.
10. **It reads the same way as main** wherever both read. Count, over `topo`'s, `profile`'s and `sweep`'s suites and a sweep of your own: read by both, only by main, only here, and *the other way*. Look at each of the last two kinds by name.

**The callers**

11. **The refusal names two edges that a movement could bring together**, with their distance, and what a person can do. It appears where `SelfCheck::RingWinding` was raised on a legal model, and that one is left for a real contradiction. Raise it from a document and read the sentence as its author would.
12. **Check 6 calls no loop a defect that main passes**, and still passes in silence what it does not read. The PR says so and DESIGN's *Not yet* names it.
13. **The ring lane** asks the reader about what is left once a run's folded part is dropped, and where nothing reads it asks whether every corner lies on the chord (PR 10104's rule). Main's seeds 5564 and 5333 of the line fuzz build here as they do there.
14. **Cost.** Time Booleans with large faces, base against head: several hundred edges on a face, `heat_sink_fins`, `die_pips`. On a loop that nothing reads, each look measures every edge: at most 512 looks, some 800 more for the discs, and the climbs. Time one of 400 and one of 4,000 edges, with straight edges and with spline ones (16 chords each).
15. **DESIGN's bullet changes only in its means and its *Not yet***, the ledger's rows say what is decided and what is chosen, and no door on a plane divides an area by a perimeter any more.

## Known, and not a finding

The reader's ledger row `F63` is also the row of PR 10159, which is on main. This one is numbered again at its merge with main, after the reviews. Main has moved, and conflicts with the head in seven files. That merge is not yours either.

## Out of scope

The copies of the sum in `certify_section_area`, `sweep`'s `loop_turn` and `contact`; loops on a curved face's chart; `props`' signs; `face_extent`. They are units 3 to 6 of the row. Report a defect there as a NOTE.

## Running things

- Do not wait for hosted jobs.
- Leave out the seven `a_rod_crossing_a_cones_side_at_a_tangency` tests (28 to 53 minutes each) and `every_poked_crowns_crossing_faces_are_never_read_embedded` (over an hour). The parity rows (`the_lanes_record_alike_at_the_nominal_interval`) need `RUST_MIN_STACK=8388608`; leave `cut_cylinder`, `die_composed_tour` and `loft_prism` out.
- Another ε: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run --profile ci …`. The rule scales with ε, so run your own rows at 1e-6 and 1e-12 as well.
- Build with `CARGO_INCREMENTAL=0`, one target directory for each tree, and fewer jobs if a build is killed.
- Aim to report within about two hours. If a claim is not settled by then, say so and what would settle it.
