# Designer A, round 2

I hold 1 and 3, move to B on 2 and 6, move to B's end state on 4, and on 5 hold the end state with a limit I had missed. By reading only; nothing was run.

| | Now | Moved? | Ev? |
|---|---|---|---|
| 1 a piece cites | the edge's **line**, with its stretch where the loop shares it | no; one cost conceded | **yes** |
| 2 a corner cites | the **body vertex's name**; a closed edge's seam cites the edge | **to B**, plus one form | with 1 |
| 3 stored type | a separate entry enum, `Each` lifted out | no; one claim withdrawn | no |
| 4 straight side as a revolve's line | writable, judged at evaluation, as its own unit after U2 | **to B** | no |
| 5 a cusp | `.cusp()`, but refused where every joint is a cusp | half | no |
| 6 a run's spelling | a set, in name order | **to B** | no (NS1 decides it) |

## 1. What a piece's name cites: the line (likely)

**B's form needs a record that does not exist for walls.** `Left` in `names/table.rs` is a record of *edges*: `EdgeDescent` is keyed by `EdgeKey`, and `denotes` promises "the one edge that is what is left of it". What a person selects on the new body is a *wall*, and also its rims, struts, and whatever a later fillet builds on them. For B to hold:
- the sweep must translate each shortened edge into an entry for every name that cites it (wall, both rims, a run of several pieces), so `Left` must hold faces;
- every operation after the sweep must carry those face entries, with a descent for faces, which none of them records;
- names that *cite* the wall still break: a fillet's band on the wall's rim cites the rim's row. That is `work/refs/a-blends-band-is-renamed-…`, once more per operation.

A record says what became of a thing that was renamed. Citing the line does not rename it, so nothing has to be carried.

| Upstream of the face | Line (A) | Row and record (B) |
|---|---|---|
| **a cut** shortens the edge: row `e·Ends` | same name | row changes; needs the wall record |
| **a union** shortens it | same name: `edge_line` strips `Ends`, and reads through `From`. No record is used | breaks. No record exists past a union (N4, *Not yet*) |
| **a union** makes it part of a longer edge: `Merged` | another name, loud, as N1 asks | the same |
| **a fillet**, the edge a survivor | same name | same name |
| **a fillet**, the edge named `BandCut(e)` | **breaks**, loudly: `edge_line` does not read through it | holds, given the wall record: `name_blend` records it as a `Part` |
| **a shell** divides or shortens it | same name: its pieces come through the same `name_edge_pieces` | needs the wall record |

- **Conceded:** the `BandCut` row is a real loss, and B named it first. Its cause is that `BandCut` says which operation the edge passed through, against N1. Fix it there: the remnant takes `e·Ends`. That should be a prerequisite of U2 and not a later row. Until then A breaks loudly in that shape.
- **Shortened, then divided.** The wall is `[e]`. Shortened, it is still `[e]`. Divided with both stretches on the loop, both state their stretch, nothing is `[e]`, and the selection refuses. Divided with one stretch removed, the other is `[e]` again, which is what `a_shortened_edge_keeps_its_selection_and_a_divided_one_refuses` asserts for edges ("Divided, then one of the two removed").
- **What A pays, and B would not.** (i) A selection on one of two stretches refuses when the other goes, though its own wall did not change. (ii) If one edit removes the selected remnant and uncovers another stretch of the same edge, `[e]` moves to it in silence. Both are PR 11176's stated costs, and (ii) is its open row. Citing the line should therefore follow whatever Ev answers there. If Ev chooses "always state the stretch", A becomes always-stated, and shortening an edge renames its wall until walls have a record.
- *Was my argument answered?* No. B reached for the record because the fillet needs one, but says it did not check whether the sweep can carry it.

**Needs Ev:** a persisted locator, and a rule on what a name cites, which N1 leaves to the row today.

## 2. What a corner's name cites: the body vertex (likely). I move

**What moved me: the edge at one end renamed.** Cut a slot in the middle of side `a`. Side `a` is now two stretches, so by my own rule its pieces state them, and `Between(a, b)` changes at a corner that nothing touched. That breaks NS3 ("a feature added elsewhere renames nothing that survives"). Citing lines alone in the pair would avoid it, but would then need a tie rule for two corners on one pair of lines. N2 has already solved that for body vertices, with crossings, senses and cited lines, and I was building a second vertex grammar.

- **A fillet at the corner.** B: the body vertex is gone and its name with it, so a selected strut refuses. My reason for the pair, the silent move of "where `b` starts", is answered: that is a fault of the *drawn* locator, which B does not use. It still reaches B by one path. If the fillet is drawn in the *source sketch*, the source's own cap vertex is "where `b` starts" and slides. That is the drawn locator's to fix. File it.
- **A loop of one closed edge.** B's form fails as stated. The body vertex is `ConventionalVertex(e)`, which N2 says no name cites, and `circle` puts the profile's vertex at +x and not there. So a second form is needed: `Seam { step, edge }`, the vertex of a closed piece. It is a different thing, so it is not a special case.
- **A loop of two edges.** Two body vertices with two names. Where they tie, the struts tie too, as anywhere (N2).
- **An edge at one end renamed.** The corner keeps its name.

**What I lose:** `coincide`'s `bounds` can no longer be read off names. B's off-question row is then the right cure: read the evaluated `ProfilePieces`. Until then, coincidences at a face loop's corners go unproven. That should be said in the row, not left silent.

## 3. The stored type: a separate entry (likely)

B's report gives no argument against it, and its own table shows the cost of a variant: an enum for `walk`, `Read` arms in `shape` and `structure`, and a second type parameter on `LoopProgram` for the read. The parameter reaches every holder of a `LoopProgram`: the recorder, the viewer's `HeldStep`, the lift and `resolve_written_loops`. None of them can hold a read loop. With the entry enum the read stops at `ProfileProgram`, which already has `S::Read` for `on`, and `NestedBlock` goes.

- **Withdrawn:** I said a face loop in a `Path` becomes unspellable. It does not: `Node::Path` holds the same `ProfileProgram`, so `path_fault` still refuses it. A face loop on a free profile also stays a door refusal.
- B's note that a face loop has a place among the written loops, which a loft reads, is kept by the entry enum.

**The build's choice.** It is persisted, but nothing is released, and no ratified rule turns on it. V4's "a stored loop is a chain, or one complete form" must admit a read loop under either type. That is the already-ruled PR 7284 written down.

## 4. A straight side as a revolve's line: writable, as its own unit (likely). I move

**What moved me:** without it, revolving a face about one of its own sides means typing that side's place as numbers (`Pose2Def::Moved`), which is what the face loop exists to avoid. I found no other way to write it. B's three answers (straight, arc, read at evaluation) are the same one-sided static reading that we agree on, so my fear of an unanswerable static question was unfounded.

- **What B leaves out:** `Pose2Def::Along` holds a `DrawnPiece { step, role, member }`, which cannot spell a face piece. So "writable" is a change of that type and not only of `straight`. SELFREF's `Centre`, `Vertex` and `Heading` reads and a loft strut's end want the same change. Make it once, for all of them, with SELFREF.
- **In U2:** `DrawnPiece` is unchanged, so the question cannot be put and nothing is refused wrongly. The unit then adds the third answer and the typed refusal of an arc.

**The build's choice:** PATHS-DESIGN §1b already has `Along { piece }` read "a piece that an earlier step drew". The unit's text says "drew or read".

## 5. A cusp: `.cusp()`, except where every joint is one (likely)

**For lowering it.** U1's own fixture extrudes a lune drawn with `Cusp`, and the body builds. So its cap has a legal outline, and refusing it refuses a legal loop over a verb that the lattice has. B calls it "a later choice" and gives no reason against, so my argument stands on the end state.

**The limit I had missed.** The seam can declare a tangent arrival (`Start.arrives_tangent()`) but not a cusp: a cusp at the close refuses `JunctionCusp`. So the loop must start at a joint that is no cusp, which the lowering can arrange, since nothing may read the start. A loop whose joints are all cusps (three mutually tangent arcs, say) cannot be written, and refuses typed as *unbuilt*, naming the seam.

**The build's choice**, including the order. U2 may ship with U1's refusal passed up, if a row is filed. That is B's position as sequencing, and I have no objection to it.

## 6. A run's spelling: a set in name order (sure). I move

**What moved me:** NS1. A sequence is spelled only "where its place means something", and "a set is written in name order, which is a spelling and never a choice". Along one carrier the walk fixes the order of given pieces, so the order adds nothing to the set. My spelling also needed a rule for runs that cross the start. No non-test code in `editor-core`, the viewer or `pncad-py` was found reading a run's first piece as its first in order.

`PieceRun` documents "authored order", and drawn runs keep it. The type should say that a face loop's run is in name order. A run is one loop's, so the two never mix.

**No Ev:** ratified NS1 already decides it.

## What goes to Ev

1. **The names (1 and 2), as one rule:** *a thing swept from a face is named by the cell that it came from: a wall by the edge, a strut by the vertex. An edge is cited as itself, and by its stretch only where another wall comes from the same edge.* It goes beside or after PR 11176, whose answer decides the last clause. It also answers the blend's band row.
2. **The hole over several stretches**, agreed in round 1, as an exception stated beside PR 10510's "a divided one refuses".

3, 4, 5 and 6 are the build's, logged and not asked.

## Before building

- `BandCut` becomes `e·Ends`, or U2 states the ruled-band gap as *Not yet*.
- Measure `.tangent().arc_to(Center …)` on U1's stadium and filleted box at every lane. Both round-1 reports ask for it.
- File: the drawn locator's sliding corner; the all-cusp seam; `bounds` reading the evaluated pieces.
