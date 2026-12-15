# fork-dead-key — reconciliation round 1

All three first reports are in. Below is each designer's report as delivered, labelled A, B and C. You are one of them. Read the other two, then check the points of difference against the tree (read only, as before). Then send a round-1 report: what moved you and why; which of your earlier arguments the others answer, and which still stand; and your current recommendation as a final state, with its `For Ev` section rewritten in full (≤150 lines in all).

## Where the three stand

All three agree:
- an in-plane edge is copied, as a vertex on the plane is;
- the copies are stated where they are minted (the join), in one row shape for vertices and edges, never rediscovered by segment key;
- the fate's image list has no privileged `at`;
- the split's own coincident-pair records are read off the same rows, retiring `Sides::edge_pairs`' segment search (and the slit and keel readers);
- the carry is unchanged.

Points of difference, each to be settled against the tree:
1. **Vocabulary.**
   - A keeps four fates: `Kept` becomes one non-empty list, and `Substituted` stays as it is.
   - B and C merge `Kept` and `Substituted` into one `Held(images)`, whose images may be of mixed dimension.
   - Does anything read the difference? Does `[topology.records]`' "kept, substituted, divided, or removed" fate list bind here, and who wrote it?
2. **The absorbing side's face (witness 1).** B and C list the below side's section face F among the keel's images, and A does not. On the below side, after the strut kill, does any cell hold the keel's interior? Construct the case of a record (keel, X) where X's image is only below. What does each answer do with it: land on (F, x), consume it as parted, or refuse?
3. **B's edge case.** Under the face image, if X's image bounds F, the carry's `Contact::new` asks the pair structure, and the split is not `glued()`, so the carry refuses `Pair`. Is this real? And what follows: should the split be `glued()`?
4. **B's probe.** `Sides::edge_pairs` has a pinch branch that should match the figure-eight's above side, yet the pin still refuses `UnrecordedContact { EdgeEdgeOverlap }` (B reproduced it). Why does that branch not fire? Does the answer change what the copy rows must cover?
5. **A completeness check.** A (a check that every side edge is a key, a piece, a stated chord or a stated copy) and B (a `FinishDesync` for an unstated slit pair or segment copy) each propose a check that a missed row fails at the split; C does not. Is one wanted, and in which form?
6. **A's general case.** A says the ordinary case is any in-plane edge whose two faces leave to opposite sides (a box cut along a diagonal through two vertical edges), and that the figure-eight pinch is incidental. Is that right? And does it change how the question should be put to Ev?

---

## Report A

(as delivered)

## For Ev

**Recommendation (likely).** An edge lying in the split's plane is *copied* by the cut, exactly as a vertex on the plane is, and the lineage should say so with the fate it already has: kept, as each of its copies. No new fate. The copies are stated by the code that mints them (the chord join, at the moment it lets the operand edge stand in for one of a segment's two chords and mints the other), not found afterwards by the finish. The carry does not change: a record citing the edge lands, unread, on every pair of copies one side holds.

**Premise check.** The brief frames this as "an edge the split doubles at a dead key" plus a second witness. Both are one more general gap, and the second witness is the ordinary case, not a pinch oddity:

- Any operand edge lying in the plane whose two faces leave to opposite sides (a box cut along a diagonal plane through two of its vertical edges) is needed by both sides. One side keeps the key; the other gets a chord the join mints along it. The lineage names only the first. A record citing the edge then lands on one side and silently nowhere on the other; only the gate's census notices. The figure-eight plate's two pinch edges are each this plain case; the pinch only supplies a record that cites them.
- An edge both of whose faces leave into one side, with that side's material on both sides of it (the keel of a V-trench): that side gets two chords, one per wall, and the far side, solid under the edge, loses it. Slit, ring, spur and the two-polygon pinch tip are all this.

So the edge has one copy per run of material that the plane bounds at it, on each side. Vertices already work this way ("a copy stands for whichever piece its corner's arc holds"). The missing thing is not a fate; it is that the split states its vertex copies and not its edge copies.

**Terms.** *Copy*: a result cell on the original's carrier holding its whole extent (a vertex on its point; an edge on its curve between copies of its two ends). *Chord*: an edge the join mints in a face along the section. *Adjacency skip*: the join's rule that, when the edge already lying between two null-edge halves is the section segment, it mints one chord instead of two and the existing edge serves as the other (`chord_join::JoinPlan`, `first`/`second` being `None` where skipped; `SegmentEdge::InPlane`). *Unread landing*: the carry putting a record on its cells' images without asking the census, which it does when both cells are kept or substituted.

**The final state I recommend (answer 1).**

1. *The join states edge copies at the mint.* Where the adjacency skip lets operand edge e stand in for a chord, the chord it does mint is a copy of e, and the join logs the row `(copy, e)` beside the face-division rows it already logs. The shared chord join already knows this in so many words: its boolean lane refuses with "a chord along an edge asked for a section: it copies the edge". (likely: read from `JoinPlan` and the module docs; I did not trace every mint site. A closed in-plane edge is copied at the ring-promotion site, which needs the same row.)
2. *One shape for both kinds of copy.* `SplitNaming` holds `vertex_copies` and `edge_copies`, both checked minted-cell lists (`lineage::Minted`, as the Boolean's `NullEdgeCopies` is), each with its own `LineageRows` arm. Today `vertex_pairs` is a bare vector with a hand-rolled chase and cycle panic (`original_of`); `Minted::root` and `Descent` replace both. Two mint sites, because that is where the two are minted (null-edge insertion; the join); one row shape and one reader.
3. *`Sides::lineage` states every copied cell kept as its copies*, vertices and edges by one loop. A copy of a piece of a divided edge is a piece of that edge.
4. *`Fate::Kept` holds one non-empty list of cells, with no privileged `at`.* The keel's own key is dead on both sides, and its two chords are equally "it". No reader uses the distinction today: `Fate::images` chains the two fields, the carry matches `Kept { .. }`, and the Boolean already fills `at` with whichever piece comes first (`ops::fate_of`, `pieces.split_first()`). A field documented as "its own key where the op keeps keys" that sometimes holds an arbitrary copy says two things. (sure that no non-test reader depends on `at`; one sweep test matches `at == e`.)
5. *The split's own coincident-pair records are read off the same rows.* Two copies of one in-plane edge held by one side are the pair the split owes a record for (your ruling on PR 5967), citing that edge's ON row. Today three separate readers rediscover "which result edges lie over operand edge e" by point-key segments: the join's `Tree::slit`, the finish's `edge_pairs` over `shared_segments` (lines only) and `keel_pairs` (curved only, with an ambiguity refusal). With copy rows they become one derivation, straight and curved alike. (likely: I believe all three are the adjacency skip's chords, but did not prove it for `keel_pairs`.) This is the part of the answer that improves the code beyond the question: one source of truth, written at the mint, read by the carry and by the split's own records.
6. *The carry is untouched.* What it already does for copied vertices it does for copied edges.

**Worked examples.**
- Figure-eight plate, cut through its pinch. Edges e1, e2 along the pinch line, recorded e1–e2. Lineage: e1 kept as {e1, c1}, e2 as {e2, c2}. Below holds e1, e2: the record lands on (e1, e2). Above holds c1, c2: it lands on (c1, c2), citing the plate's record, and the census confirms it from the two carried vertex records. The pinned-red test turns green. Above ends with three records.
- V-trench keel, slit or ring. Keel kept as {c1, c2}, both on the trench's side. A record (X, keel) lands on (X, c1) and (X, c2); both are true, since each chord holds the whole line. No `Unmapped`. The pair (c1, c2) is the split's own record, as now.
- A step: face F in the plane, riser G going up from its edge e. Above holds e's copy under G; below's copy is merged into its top face, and the existing merge rule reads it as that face. A vertex of below sitting on e's line then carries a vertex–face record, which is the truth.

**What it leaves possible that should not be.** Silence still means "kept under its key" (`Lineage::fate`'s default). A minted cell nobody states is therefore still silent to the carry, caught only at the gate. A check in the split that every edge a side holds is an operand key, a stated piece, a stated minted chord or a stated copy would close the class. I would add it, but I am unsure it can be stated without false alarms from the cone fusions and merges, so I keep it out of the recommendation.

**Other answers, as final states.**
- *Answer 2: the finish finds the copies by inspection* (match each side's edges to in-plane operand edges by segment key). Same results for lines. A fourth rediscovery beside the three in item 5; curved edges need a facing rule with an ambiguity refusal; contradicts `SplitNaming`'s own stated rule ("mint-time wiring facts, never reconstructed by post-hoc inspection"). Easy to reverse. I reject it.
- *Answer 3: a new fate* (`Copied` or `Doubled`). Every reader would treat it exactly as `Kept`: land unread on each image. A variant that changes no behaviour does not earn its place, and `[topology.records]`' four-fate list would change for nothing.
- *Answer 4: state the chord as a division of the edge* (`Divided`, piece e, minted c). Wrong meaning: `minted` is "between the pieces", and it forces a census read of a touch that is already known.
- *Answer 5: the split writes the far side's record itself*, as it does for its slit pairs. Wrong backing: that e1 and e2 coincide is the plate's decision; the split decided only that each lies in its plane. And it cannot serve a record whose other cell is off the plane.

**Ratified text.** No decision changes. `[topology.records]`' "kept, substituted, divided, or removed" stays true. `crates/topo/README.md`'s carry paragraph already calls a slit's two edges "copies"; it gains one clause of principle: a cut copies each cell lying on it once per run of material it bounds there, the op states each copy where it mints it, and a kept cell is held as each of its copies. `Fate::Kept`'s doc comment and `SplitResult::lineage`'s are restated to match. I could not check who wrote the `Fate::Kept` sentence: this checkout is shallow and `git log -S` reaches only a graft.

**Reversibility.** Items 1 to 3 are additive rows and can be dropped without trace. Item 4 is a field reshape, mechanical either way. Item 5 removes three readers; reversing it means restoring them.

**Confidence.** Recommendation: likely. "The opposite-sides case is the general gap and the pinch incidental": sure (read from the fixture's loop order and the join's skip rule). "The carry needs no change": likely (walked `landings` by hand for both witnesses; not run). Item 5's coverage of `keel_pairs`: unsure.

## For the orchestrator (A)

- I ran nothing; every claim about behaviour is from reading.
- The pinned test `the_census_passes_on_each_split_sides_records` asserts 2 records on the above side after the census assertion; under any answer that carries the edge record it must read 3.
- The cleavetail row's title and "Owed" section describe only the dead-key form. Its own 2026-12-07 addendum is the general case. If the fork goes to Ev, state the question as "the split does not state its edge copies", with the box-diagonal example, not as the keel.
- Unchecked: (a) that every chord minted under the adjacency skip spans the whole operand edge (it runs between the null edges at the edge's two ends, so I believe so; a spline edge lying partly in the plane would be divided first, hence "a copy of a piece is a piece"); (b) the closed-edge and lone-ring mint sites; (c) whether the Boolean's along-edge chords reach its lineage by the same route today (`ops::fate_of` builds `Kept` from live pieces, so probably yes by another path). If (c) is by inspection too, the join's copy row serves both lanes and a row is owed there.
- Off the question: (1) `finish::Sides::edge_pairs` folds a side's joins by hand, a declared twin of `boolean::edge_join::joined_edge`; item 5 would delete the twin. (2) Naming: an operand edge's copy on the far side is named as a section chord of its wall, while a vertex's copy derives its name from the original; a naming-layer question. (3) `Lineage::fate`'s silent default is the root of why this was quiet rather than loud on the kept side.

---

## Report B

(as delivered)

## For Ev

**Recommendation (likely).** Do two things together.
(1) The split records, when it mints them, which operand cell each in-plane copy stands for. Vertices and edges go in one row list: (copy, original) over cells. That list replaces `SplitNaming::vertex_pairs`. Beside it goes one row per in-plane edge that a side's section ran across: (edge, the section face that now holds its interior). The lineage then states a fate for every in-plane operand edge from those rows, and never falls back to the default "kept under its own key" for one.
(2) `Fate::Kept { at, copies }` and `Fate::Substituted(cell)` become one fate, `Fate::Held(images)`: the cell's whole interior is held by each listed cell. The list is non-empty by type. An image can be the cell itself under its key, a copy of it, or a cell that holds its interior (a merge's face, a join's edge, a seam, or the section face a cut ran across it). The carry already treats Kept and Substituted the same way, and nothing reads the difference.

Worked examples:
- Figure-eight plate, cut by x+y=0. The plane bisects the 90° material wedge at each pinch edge, so each side holds a 45° wedge with an edge on the line. This is exactly the case of a vertex copied onto both sides. e1 becomes Held[e1 (below), c1 (above)], and likewise e2. The pinch's e1–e2 record lands unread on (e1,e2) below and on (c1,c2) above, citing the operand's record. Both sides pass tier 3′.
- Keel ring or slit (box less the V-trench). The keel E is reflex, and both its faces leave into the above side. Below, the strut kill removes E and below's section face F runs across it, so F holds E's interior. Above holds the two coincident edges c1 and c2, each holding all of E. E becomes Held[c1, c2, F]. A record E–X lands on (c1 or c2, X's image) above and on (F, X's image) below. Leaving F out is not harmless. If X's image is only below, the record would be consumed as parted, or the below side's real self-touch along F would go unrecorded and tier 3′ would refuse it.

**Premise check (sure).** The brief treats this as "a fate is missing from the vocabulary". The deeper defect is that one fact is recorded in one place and missing from another.
- The join already knows the pairing. `join::CoincidentPair` carries `on` (the operand edge in the plane) and `edges` (the slit's two edges over it). The finish uses that only to cite the `SplitOn` coincidence row (`Coincident.row`), then drops it before the lineage.
- For line edges, `Sides::edge_pairs` re-derives "this side's edge lies over operand edge E" after the fact, by matching segment keys against `on_lines`. `SplitNaming`'s own contract (N4) says mint-time facts are "never reconstructed by post-hoc inspection".
- The vertices' version of the same fact (`vertex_pairs`) is a mint-time row, and that is why vertices carry and edges do not.

So fix it at the minting step, not only in `Fate`. Then one row feeds the lineage, the coincidence rows and the naming layer. Segment-key matching cannot tell two curves between the same points apart, so the row also fixes curved in-plane edges.

The two witnesses are different cases. Witness 2 is a true copy (the edge survives on both sides). Witness 1 is copies on one side plus absorption into a face on the other. One fate covers both only if it allows images of mixed dimension, which `Held` does.

The default "a cell no row names is kept under its key" is what turns the omission into a dead key (witness 1) and into a half-statement (witness 2). I keep the default for cells the split never touches. For every operand cell decided to lie in the plane, the split states a fate explicitly.

**Ratified text I would change.** In `crates/topo/README.md`'s carry paragraph, the fate list "kept; substituted by a cell that holds its interior (a merge's face, a join's edge, a seam); divided…; or removed whole" becomes "held whole, by each cell the op names (the cell itself, its copies, or a cell that holds its interior: a merge's face, a join's edge, a seam, the section face a cut runs across it); divided…; or removed whole." The `lineage.rs` and `Lineage` docs change to match. Provenance: unknown (shallow checkout).

**Answers as final states.**
A. Recommended: the copy/absorb rows plus the merged `Held` fate. Makes true: every image of a held cell holds its whole interior, the one promise unread landing relies on. Leaves possible: a producer could list an image that does not hold the interior (same risk as today). Consequences: `ops.rs` `fate_of` and the glue site, `merge_faces`, `sweep::blend::naming` and the tests move to `Held`. Easy to reverse.
B. Keep four fates and widen `Substituted` to a list; witness 2 uses `Kept { at: e1, copies: [c1] }`, as the issue row suggests. Same carry behaviour; con: two fates with identical semantics for every reader. I lean A, but B is defensible if you want "kept" kept as a word.
C. Witness 2 only, by a segment-key match in the finish; witness 1 still refuses `Unmapped`. Rejected (post-hoc reconstruction, no curves, no ring).
D. No lineage change: the split mints fresh records for the copies. Rejected (drops the citation; a second carry mechanism, against D1's one-carry rule).

**Does the join or the split state it? (likely)** The join writes the rows into `SplitNaming`, as `record_joins` and the fusions already do; the split's `lineage()` states the fates from them.

**One mechanism for vertices and edges? (likely, yes.)** The ON set (`on_the_cut`) and `original_of` read the vertex rows only, by filtering the list.

**Confidence.** Recommendation: likely. "The join already holds the pairing for slits": sure (`CoincidentPair.on`). "Lines are re-derived by segment key": sure. "The face image is needed in witness 1": likely. "Unread landing is sound for every image of a held cell": likely.

## For the orchestrator (B)

- Probe: `Sides::edge_pairs` has a pinch branch (two line edges of one side on the segment of an operand line edge in the plane, recorded edge–edge citing `SplitOn`). On paper the figure-eight's above side matches it, yet the pinned test still refuses `UnrecordedContact { EdgeEdgeOverlap }`; I ran it and the refusal reproduces. So either above's two edges do not share point keys, or `on_lines` misses them, or the branch is not reached. If it is meant to fire there, a second post-hoc description of this pair exists with a bug of its own. Also check that a pair landing both carried and split-minted merges into one record citing both (`push`'s merge).
- Edge case under A: a record E–X where X's image on the absorbing side ends up bounding F. `Contact::new` would then call the pair structure, and the split is not `glued()`, so the carry would refuse `Pair` rather than consume it. Should the split be `glued()` for exactly this (structure needs no record, D1)? No witness constructed.
- Add a `FinishDesync` check: any side edge on an in-plane operand edge's segment, or any slit pair, with no copy row, fails at the split.
- Naming, off the question: vertex copies are named `OnToolVertex` of the original; the edge copy c1 as a fresh section chord. A naming design question for the naming program.

---

## Report C

(as delivered)

## For Ev

**Recommendation (likely).** An edge that lies in the plane is the vertex case one dimension up, so the split should name it the way it names a vertex it copies. Three changes, one final state:
1. **One fate for "held whole".** `Fate::Kept { at, copies }` and `Fate::Substituted(cell)` merge into `Fate::Held(holders)`, a non-empty list. Each holder contains the operand cell's whole interior. A holder can be the cell itself; a **copy** (a cell of the same dimension on the same point set: a vertex on its point, an edge on its carrier between copies of its ends, each holding one part of the cell's neighbourhood); or a higher-dimensional cell that has the cell inside it (a merge's face, a join's edge, a seam, a face of the cut lying across it). No holder is privileged. `Divided` and `Removed` stay as they are.
2. **One copy list, written when each copy is made.** `SplitNaming::vertex_pairs` becomes a list of `(holder, original)` rows over cells, vertices and edges alike: the null-edge vertex copies, as today; the join's edges over an operand edge in the plane (a slit's two edges, a ring's, and a pinch's chord); the section face that takes in an edge the join kills as a strut. The lineage states `Held` from these rows. The split's own records of coincident copies (Ev's PR 5967 ruling) are then every two holders of one cell on one side, read from the same rows. That retires the segment-key search in `Sides::edge_pairs` (`on_lines` + `census::shared_segments`).
3. **The carry stays as it is.** It already treats Kept and Substituted alike and lands a record unread on every held image. A record across the two sides is consumed by the one-cut rule settled in the earlier fork.

**Premise check (likely).** The flaw underneath is that one fact has three descriptions: vertices (stated at mint time, through `vertex_pairs` → `Kept { at, copies }`); a slit's or ring's two edges (found by the join's tree walk, `CoincidentPair.on`, used for records, never for the lineage); a pinch's chord copies (re-found afterwards by matching segment keys, used for records, never for the lineage). Two smaller flaws feed it: `Kept.at` is invented (the boolean's `ops::fate_of` takes the first piece; witness 1 would have to pick one of the two ring edges); no reader tells Kept from Substituted (the carry, `landings`, matches them together everywhere).

**Why the copy list has to be written at mint time.** Deriving holders from shared point or segment keys cannot work in witness 2. The figure-eight's two operand edges E1 and E2 lie on one segment, and so do their two chords. Segment equality cannot say which chord copies E1. It does not matter for the E1–E2 record, but it does for any record citing E1 alone (an E1–face touch). Only the join, which makes each chord over one operand edge, knows.

**Witness 1 (ring, box less V-trench, keel K).** The plane parts K's neighbourhood into two wedges above (each between the floor and one wall) and a flat half-plane below. Fate: `Held[c_a, c_b, S]`, S the below side's section face, which contains K's line after the strut kill. Carry: a record (K, X) lands on (c_a, x) and (c_b, x) above, and on (S, x) below, wherever X has an image x. The ring's own record (c_a, c_b) is read from the rows. Today: `Unmapped`.

**Witness 2 (figure-eight, `x + y = 0`).** E1 is `Held[E1, c1]`, E2 `Held[E2, c2]`, c1 and c2 the chords on side ≥0. The E1–E2 record lands on (E1, E2) on side ≤0 and on (c1, c2) on side ≥0; tier 3′ passes on both sides.

**Alternatives weighed.** (B) the issue row's `Kept { at, copies }` for edges, no vocabulary change: smallest; `at` arbitrary in witness 1; "Kept" false for an edge dead on both sides; cannot name the below side's flat sector, so a record whose partner is below still refuses there; two descriptions stay. Not recommended. (C) derive holders from structure: ambiguous in witness 2, contradicts N4. Rejected (sure). (A′) A as recommended but keep `Substituted` separate and give `Kept` a plain holder list: defensible if Ev wants "same key survives" visible; witness 1 still needs a face among a "kept" edge's holders; I lean to the full merge (nothing reads the difference).

**Should the split or the join state it?** The join writes the rows; the split states the fate from them (likely).

**One mechanism for vertices and edges?** Yes, in topo's lineage and copy list (likely). Persistent names are separate.

**The boolean has the same concept.** Its parting (`boolean/slit.rs`, `Parted { kept, minted }`) already treats the twin as a copy; with `Held`, the boolean's lineage can state the twin the same way (likely wanted; whether its lineage omits the twin today is unverified).

**Ratified text I would change.** The topo README's carry paragraph fate list becomes "held, by itself, by copies of it, or by cells that hold its interior (a merge's face, a join's edge, a seam, a face of the cut); divided …; removed whole". Provenance unknown (shallow checkout).

**Confidence:** recommendation likely; "one fact, three descriptions" sure; carry needs no change likely; the flat-sector holder (S) is needed likely (no current test builds a record whose partner sits on that side); merging Kept and Substituted loses nothing likely.

## For the orchestrator (C)

- Did not test whether the joined chord in witness 2 shares E's curve key (matters if a moving op ever states copies). Assumed the pinch chord is a section-loop edge the join makes over the ON operand edge.
- Unverified: one-run vertices (`PlaneMints.one_run`) may have the same flat-sector gap.
- `Sides::edge_pairs` picks the `on_lines` row by segment key with `find`; when two operand edges share a segment (witness 2) it cites whichever comes first.
- Possible same gap in the boolean: its lineage (`BooleanNaming`, `name_parted`) names the parting's vertex copies and no edge twin; the carry is unaffected because `part_riders` rewrites records in place.

---

Note from the orchestrator: two of you found the brief's path for the earlier fork's row wrong. It is `work/heldrecords/a-record-the-split-parts-has-no-consumption-rule.md` (ruled on PR 7489). Provenance needs a full clone: `git fetch --unshallow` (or `--deepen`) before `git log -S`. Please run it, and say who wrote `[topology.records]`' fate list and the README carry paragraph's, and whether Ev asked for them.
