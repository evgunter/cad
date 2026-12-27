# Review of PR 11874 at 8720ccf9ff

## Verdict: NOT-MERGEABLE-AS-IS

There is one MAJOR. A body that main builds with all its records now builds with one record silently missing. Tier 3′ refuses that body, and later unions that main builds refuse. The direction is right and the rest held up well, so the cure looks local to `line_backing` and what it is handed.

Brief and body were treated as hypotheses. The corrections are M1, m1, m2 and the 5225 trace.

## MAJOR

**M1. Carrying the records before the next edge is read drops the record of an edge that shares an end with one already parted.** DEMONSTRATED, sure.

The least document, f64, default ε:
- Plate `[0,4]² × [0,1]`.
- `v` is the prism (1.5,0), (3,0.5), (2,1.5), z -1..3.
- `w` is the prism along x in 0.5..1.5 over (y,z) (0,0.5), (1,0.25), (1,0.75).
- The operation is `plate ∖ (w ∪ v)`.

| | main fda858234c | head |
|---|---|---|
| edge-edge records | 3, in all 6 turns | 2, in all 6 turns |
| faces, edges, volume | 15, 36, 14.75 | the same |
| `validate_pseudomanifold` on its own records | ok | `UnrecordedContact { EdgeEdgeOverlap }` |
| result ∪ box `[1,2]×[0,1]×[1,2]` | builds, V 15.75 | `ResultInvalid { UnrecordedContact }` |
| result ∪ box `[-1,9]²×[0.7,3]` | builds | `ResultInvalid`, the same |
| result ∪ box `[1,2]×[-1,0]×[0.6,1]` | builds | `ResultInvalid`, the same |

- The three refused unions refuse either way round. Most other follow-up cuts build but still fail 3′.
- The lost record is that of the two coincident edges on x=1.5, y=0, z 0.5..1.

Mechanism, traced on head merged with main:
1. Three edges lie in the side and meet at (1.5, 0, 0.5).
2. On main, the third reads `[v, face]` and `[v, w]` from the uncarried records, so `line_backing` says `Cited`.
3. On head, `over_parting` has already dropped `[v, face]` as `own`, and `[v, w]` in the joint.
4. The third edge then has both ends on the loops and no record. `line_backing` says `Structure` ("nothing was decided"), and nothing goes into `coincident`.

So `Structure` is false there: the decision was made and then consumed.

Extent:
- `line_backing`'s own doc already says these cites "become structure as the parting puts the edge and its ends on the face's boundary".
- Of my ten small chain documents, built four ways each, the loss is new in five cases that main records: the skewed hole with a wedge ending at its edge or mid-way.
- In `(plate ∖ w) ∖ v` main loses a record too. **The class is on main, and this PR widens it.** I found no tracker row for it.
- The body's "main builds, refuses here: 0" is true of single operations and false of what follows one. "No body that both build differs" is false of the records.

## MINOR

**m1. The nine rows cannot see a record on the wrong cell, or this PR's second fault.** DEMONSTRATED, sure.
- My mutant that leaves the divided boundary edge's record on the piece that kept its key leaves all nine green. That is the mutant the brief named.
- `shape` compares only `contacts().len()`, and no row asks tier 3′ or which cells a record names.
- `(plate ∖ v) ∖ w` from M1 does catch it: 3′ ok on head, refused under the mutant. It refuses `Unplaced` on main, so it would be a good row.
- Two more mutants also pass all nine: twins given no records, and `minted` left empty. Other suites may hold those; I did not run them.

**m2. `Recorded`'s retirement has no row.** DEMONSTRATED, sure.
- Main refused `Recorded` in every turn for one groove with one pyramid tip in the trimmed top, for a small block standing beside a groove, and for a V ring with a tip or a groove beside it (that last in half the turns).
- Head builds all of these with the right records. None is in the tests or the PR body.
- `work/heldrecords/a-face-the-parting-divides-refuses-a-record-the-carry-could-place.md` is exactly this work. It is still open, names `Recorded` in its title, and its "Done when" asks for a row that reaches it.

**m3. The result can still depend on the order.** DEMONSTRATED, sure of the behaviour, likely on which is right.
- Case: a V ring from below with its circle in the block's top, and a short groove inside the disc. Turns 0, 3, 5 give 13 faces and 1 solid. Turns 1, 2, 4 give 14 faces and 2 solids. The volume is the same.
- Two concentric V rings give 2 solids in turn 2, and 3 in turns 0, 1, 3.
- Main gave the first body or refused, so two different answers from one operation are new here.
- By DESIGN `[topology.conventions]`, 2 and 3 solids are right.
- Cause: a closed edge in a face that already has a ring keeps a zero-area ring (`a-closed-rider-in-a-face-with-rings-keeps-its-zero-area-ring`, P3). That row needs this evidence.

**m4. The `holes` 5225 note.** DEMONSTRATED on a smaller document, likely on the cause.
- `b ∖ a` hands over a **wrong body**, and the gate is right to refuse it.
- Near (2.25, 3) and (2.5, 2.75) the answer is three wedges touching along lines. The result has one vertex where two wedges meet, and the cap's outline runs from one wedge into the other across the empty side.
- **It is not this PR's.** It arises with one parting per face. Main refuses the same words in all 20 turns of a smaller document:
  - `a` = `[0.5,4.5]²` less the square `[2,2.5]×[2.5,3]`, plus the diamond on that square's side middles;
  - `b` = `[0,4]×[1,5]` less the triangle (1.5,2), (2.5,2.5), (2,3).
- The likely place is the joint at both ends in `slit::part`, which fuses them into one vertex where the wedges need two. The filed row should say this.

## NOTE

- **n1** (by inspection, likely). `MintedMeeting` can no longer be raised by the parting. Two partings in two faces that touch now land on each other's edges, one parting at a time, with no decision cited. README's carry says that a Boolean decides such a meeting. I could not reach it: my rest-on-rest poses refuse earlier.
- **n2** (demonstrated). Where main and head both build crossed grooves in steps, head has one or two vertex pairs that main lacks, and they are right. That is an unclaimed improvement.
- **n3** (by inspection, unsure). In `rest_on_boundary` the carry gets no face-face rows, so a tangent touch beside the edge has nothing to be read beside. That can only refuse.
- **n4** (demonstrated). Where edges cross, up to 6 vertex pairs at a point are unrecorded when it is done in one operation. Main does the same, and 3′ accepts it.

## The claims

1. **Records true after each parting: FALSIFIED by M1** (a pair lost). In 5,743 drawn builds I found no false record, no pair recorded twice, no volume that fails to add up, and no two built turns that differ. Main and head were compared on 118 of the 230 seeds drawn: 327 refusals now build, and nothing that built refuses.
2. **The parting's own records: FALSIFIED by M1.** I found no way for a later parting to divide an edge waiting in `coincident` (by inspection).
3. **`MaterialOverlaps` is a defect: holds.** It never appeared, and I agree with the argument at the site.
4. **`rest_on_boundary` on two pieces: holds** on 4 chain documents and on `tilt` 1067 and 5158, by the point oracle and 3′. I did not compare with an edge split by hand first.
5. **The order asks nothing: FALSIFIED by m3**, on closed edges only. Upright holes, wedges, L and U plates agree in every turn that builds, what each face holds included. Some turns still refuse where others build.
6. **Over a box: holds.** 108 cases in 9 poses at ±1e-6, one base inside the band, six members each: 70 certify and none is wrong. I ran no other widths.
7. **5225**: see m4.
8. **The rows can fail**: carrying only at the end turns all nine red, and leaving out the divided half turns eight red. See m1 for those that pass.
9. **On today's main: holds.** It merges clean, topo's and sweep's tests type-check, and the nine rows pass there.

**Price**: 20 holes 0.6 s, 60 holes 14.4 s. Main spends 13.4 s on the 60 before it refuses, so the carry costs about 1 s.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q8. Q6 and Q7 only in passing. **The ones that matter most are S1 and S2.**

- **S1** (Q4, sure). `slit.rs` `line_backing`: its three-way answer rested on records that nobody had consumed yet, and its doc says so. The PR changed when they are consumed and did not visit it. `joins`, `touches_an_edge` and `riders` also read `records` between partings and deserve the same look.
- **S2** (Q3, sure). `an_edges_record_follows_a_parted_face.rs` is named for records and never looks at which cells one names. Other rows built on `shape` share this.
- **S3** (Q1, likely). `read_on_pieces` is not the only carry. `rest_on_boundary` still orders resting vertices itself, `divide` does the same and refuses `Unplaced` for any other record, and `over_parting` hands out twins by hand. The first and third are filed; `divide`'s is a guess in the new `a-grooved-bar…` row.
- **S4** (Q4, sure). Stale tracker text: `the-parting-carries-its-twins…` still describes `reread_on_parted`, which is gone. `a-ball-less-a-tube…` still waits on the `Recorded` division.
- **S5** (Q2, sure). In `rest_on_boundary`'s Errors list, "of `AtACrossing` where it lies at `v`'s point" now follows "`read_on_pieces`'s", so "it" has lost its noun.
- **S6** (Q2, likely). The test file cites "the review's plates… by their seeds in its generator's `holes`". That generator is not in the tree, so the seeds mean nothing to a later reader.
- **S7** (Q8, likely). `part_riders` keeps seven running lists and defers three checks to the end. M1 is one of them (`coincident`) disagreeing with another (`records`).
- **S8** (Q5, unsure). The file's header promises parting "whichever edge was parted before it", which m3 breaks for closed edges.

## Ran, and only read

**Ran**
- My own crate at `/home/user/rv-lab`: the point oracle, the hunts, the box poses, `least`, `chain`, `rest` and `mini`. The mutants are in `mutants-and-trace.patch`.
- The nine rows, on head merged with main.
- `cargo check --tests` for topo and sweep on that merge.

**Only read**: `landings`, `lineage.rs`, `name_parted` and `descent.rs`, DESIGN's record clauses, and the tracker rows. I did not run topo's unit tests, clippy, the gates, or the author's 115,000-operation comparison.

**State**: nothing pushed and nothing posted. The worktree `/home/user/rv-11874` and its target directory remain; the two scratch worktrees are gone. I once stopped leftover `hunt` processes by exact name without checking whose they were. I had one running, but if another lane lost a process called `hunt` around 13:00 UTC, that was me.

---

# Decisions of the orchestrator (2026-12-27, 12:58Z)

**Mergeable once M1 is cured.** The review stands as it is. Nothing is argued down.

- **M1: TAKEN, first.** The class: *a parting makes a decision structure by putting a cell on a face's boundary, and forgets that it was one.* `line_backing` then takes "on the loops" for "true by construction". Conditions on the cure:
  1. What a parting consumes stays with the cell that it put there. When `over_parting` drops a record because the parting made it structure, the decisions that it cited are kept under the cell and the face (or both pieces of it, if divided), and `line_backing` reads them for an end on the loops. No second copy of the old records, and no reading of the uncarried ones: those name wrong cells, which is why this PR exists.
  2. `LineBacking::Structure` then has to earn its place. Say for which real edge it is still true. If there is one, two coincident edges with no record are what tier 3′ refuses, so it too owes its answer. If there is none, the arm goes, and what reaches it is a defect that is named.
  3. `joins`, `touches_an_edge` and `riders` read `records` between partings as well (S1). One line for each: what it asks, and whether a consumed record can turn its answer.
  4. `(plate ∖ w) ∖ v` loses a record on main. If the cure takes it too, that is a row. If it does not, it is a tracker row of its own.
  5. The proof is counted on CHAINS: every body that both main and the head build, its records compared cell for cell by place, tier 3′ asked, and then one more operation on it. Main against head on the same draws, both directions, plates with holes, wedges, V rings and grooves in them.
- **m1: TAKEN.** `shape` compares the records by what they join and where (the two cells' kinds and their points), and asks tier 3′. `(plate ∖ v) ∖ w` is a row. The three mutants (the key's piece keeps the record; twins given none; `minted` empty) are each seen red somewhere, by name.
- **m2: TAKEN.** One row for each of the three families that main refused with `Recorded` (the groove with a tip in the trimmed top; the block beside a groove; the V ring with one beside it). `a-face-the-parting-divides-refuses-a-record-the-carry-could-place` moves to `work/boxfinish` and closes with this PR, with a line on HELDRECORDS' log.
- **m3: not in this PR.** A wrong body is not new here: main builds the same one where it builds. But one operation with two answers by the order of its faces is more than a P3. The row `a-closed-rider-in-a-face-with-rings-keeps-its-zero-area-ring` takes the evidence and goes to P1 M. The new file's header says what holds, and marks closed edges *Not yet* with a link to it (S8).
- **m4: not in this PR.** The filed row takes the smaller document, the cause (the joint at both ends in `slit::part` makes one vertex where the wedges need two) and the fact that the gate is right to refuse. P1 M.
- **n1**: if the parting can no longer raise `MintedMeeting`, the arm goes or says who raises it. A sentence of the README that is no longer true is mended here. **n2**: a line in the body. **n3**, **n4**: nothing.
- **Style**: S1 with M1. S2 with m1. S4, S5: mended. S6: the plates stand in the test as their corners, not as seeds of a generator that is not in the tree. S3: look that `divide`'s own carry has a row that says so. S7: no rewrite for it, but M1's cure must not add an eighth list if what it keeps can stand on one of the seven.
- **The body** corrects its two claims that the review shows false: "main builds, refuses here: 0" (true of one operation) and "no body that both build differs" (not of the records).

Then: main merged, the rows at 1e-9, 1e-6 and 1.37e-12, the gates and `scripts/doc-gate.sh` by name, and the hosted fast sets of topo, sweep and editor-core. The orchestrator reads the delta since 8720ccf9ff, and so does the same reviewer.
