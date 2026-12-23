Review report, PR 10023

**Verdict: APPROVE-WITH-FIXES.** No wrong certificate found. The fixes are unpinned conditions and stale or undisclosed text.

Run on head 5f8d54dc, CI build settings, ε = 1e-9, 1e-6, 1e-12:
- Unit sweeps: 154 shared-slit ends (corner 20° to 359.9°, slit 1e-9 to 1−1e-9 of the sector, four cells, four share sets) for coverage; 16 ends against walls on the slit, half-planes on its line, faces lying on the floor either side from above and below, and about 230 blades each; the tied pair under four class pairs.
- 50 cube-and-part bodies: five slit kinds with blocks through the floor on the slit's ray (0.02, 1e-5 and 3ε past its end), beside it, resting flat, an untied edge on the ray, the part's own face lying in the floor; slits 2ε, 0.5ε, 1e-16 and 100ε inside the rim's line.
- 21 mutants, one condition each.
- Topo's fast set at the three ε.

## Findings

MAJOR: none.

**MINOR-1** (claims 6, 7; sure; run). `Walk::tied` is pinned by nothing. With `Walk::alone` ignoring it (`injective.rs:1028`), or `tied` always false (`clearance.rs:7621`), the whole fast set and the tied-pair `three_solids` tests read exactly as before. "Unchanged on purpose" rests on no row.

**MINOR-2** (claim 7; sure; run). The reversal of a cut rim's pieces where the loop runs against them (`clearance.rs:7598`) is unpinned: the same sets stay green without it.

**MINOR-3** (claim 7; sure; run). With the slit's direction flipped (`injective.rs:10383`), `a_slit_the_pair_does_not_share_is_left_out` stays green. Only the slow-set `record_ties::a_line_edge_tied…` (19 s) goes red.

**MINOR-4** (claim 5; sure; run). `a_structural_refusal_at_an_end_stands` (`injective.rs:35694`) stays green when the three-edge arm (10703–10706) lets a later `Local` overwrite a `Structural`. The fixture change does not alter that flow, so it likely never guarded what its doc names (likely; old fixture not run).

**MINOR-5** (claim 8; likely; by the diff against a gate + 81cafd3e merge). The PR re-pins two of #10014's rows from not certified to certified and rewrites their docs, and the body does not say so:
- the wall on a shared ray sharing one rim (`injective.rs:31204–31216`);
- the blade in the backward ring's gap (test renamed, 31477).

Neither fixture has facts, a slit or a two-way rim, so nothing this PR adds reaches them; the cause is presumably the gate's engine (unsure). Both new verdicts look right to me. It also drops "four wedges" from `wedges_meeting_at_a_vertex_of_the_top_are_embedded` (`tests/holes_meeting_at_a_vertex.rs:119–122`), undisclosed. Four wedges is `Embedded` on this head (run, 0.22–0.26 s; probably dropped for the 0.25 s bar).

**MINOR-6** (claim 8; sure; inspection). Stale text:
- `clearance.rs:7545–7548` says a plane's line reading "refuses a rim of two (`present_plane`'s `segment`)". It no longer does.
- `injective.rs:4869–4871` (`Sectors`, "at a vertex") now also carries a lone edge's two sides.
- `injective.rs:4970` lists a plane's slit at its vertex as `Structural`.

**NOTE-1** (sure). The closed row `…slit-whose-edge-runs-on-through-a-rim-vertex.md:41` discloses that a slit ending where the loops make more than one visit refuses, with no follow-up row. Two shared slits at one vertex refuse the same way (inspection, the count at 10395).

**NOTE-2** (unsure; run). A tied slit 0.5ε or 1e-16 inside the rim's line reads `Crosses`. It is valid in exact terms but within the band of the wall beside the rim, so arguable. 2ε refuses `Sliver`; 100ε is `Embedded`. Not compared with the gate.

**NOTE-3** (likely; run). `step`'s two-way arm (`injective.rs:9697`) looks unreachable: the dispatch at 10646 returns first, and making it `unread` changes nothing. The guard at 10659 is unpinned too.

**NOTE-4** (unsure; inspection). `classes` (22736) still takes the name's first common edge's class to route the end and crease arms for both halves; only the turn check is per side.

**NOTE-5** (sure). The tied-pair fixture sets `tied: true` (31391) on a pair tied end to end; the lift sets it only for cut rims and slits.

## Claims

1. Not falsified: no certificate of a pair or body that meets off what it shares, at any ε. A half-plane wall on the slit's line certifies exactly where its far ray is outside the face (corner 270°: slit at 89.99999° refuses, 90.00001° certifies).
2. Holds. The carrier arm (22783–22857) signs only the other face's pieces; `shown_to_cross` takes cells and the region (`clearance.rs:3917`). A slit comes from the lift alone (7504–7580): two uses, refused where its piece is already a rim.
3. Not falsified: no heading left out. Slits 1e-9 of the sector from a rim refuse `Structural`; at corners of 330° and more, a slit near a rim refuses `Local`.
4. Holds: single side, turn swapped, name's class, unshared class and swapped `sides` all go red.
5. The bodies are valid: the part is `o + ua + vb + wc` with z = −0.1v − 0.3w, zero only on the edge, and the cube has z ≥ 0.
6. Fast set: 11, 8 and 12 reds, each in the census; `the_plate_joins…` is green where the census has it red. See MINOR-1.
7. Of 21 mutants, 13 are killed by fast rows, one only by a slow row, one is equivalent, and six survive (MINOR-1, 2, 4, NOTE-3).
8. The body's counts and the five `three_solids` reds reproduce.

## Style

- **Most important, Q1** (likely). A use's direction is spelled twice, `clearance.rs:7336–7338` and 7588, and `plus != turned` twice (7414, 7595). `Sides` is a third record, beside `Rim::uses` and `Owns`, of which edge makes which use. Probably a class: any later per-use fact will want the same.
- Q1 (likely). `seam` (6512, `uses.len() > 1`) and `two_way` (9547) are two predicates for "the face on both sides".
- Q1 (sure). The 0/1/many match is copied (10412–10416, 10653–10657), and so is the `spelled` closure (30880, 31274).
- Q2 (likely). `find(on_no_loop)` at 10380 means "shared" only because of the filter at 9636.
- Q3 (likely). "A wall on the shared slit" (31332) is certified off the floor's carrier alone, whatever the floor reads.
- Q7 (sure). `std::ptr::eq(sep, x)` (22833) recovers the partner; `(usize, bool)` is both a walk row and a step, unnamed; `Facts::of` takes a five-tuple with `&Default::default()` five times at call sites.
- Q5 (sure). `on_no_loop` reads a set named `slits`. From #10014: `Boundary::outer` holds rings, and the doc at 1008–1010 now heads `Walk`.

## Ratings

- Idiom and structure: 3. The reading is small, but it adds a parallel record and positional tuples.
- Test quality: 3. The presentation conditions are pinned well; the lift's three are not.
- Honesty of docs and comments: 4. The counts reproduce; the re-pins and the dropped case are unsaid.

Style questions exercised: Q1 to Q8, Q2 without blame.

Not checked: the `sweep` crate's tests (outer lane, pinched cube); the four-hole grid (stopped at 443 s); the rest of the slow set; a gate-against-head differential; slits ending on a ring and two slits at one vertex (inspection only); bodies with reflex rims; clippy, fmt and the gates; #10014's own change. I saw nothing of the other reviewer's.


