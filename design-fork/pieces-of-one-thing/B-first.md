# Designer report: a selection that carries over to one piece of a divided face or edge

## Recommendation (likely)

**Fix it in what a piece's name says (N2), and leave the selection and the resolver's contract alone.** One rule covers both shapes:

> **Whatever a name cites, it cites whole, unless it says that it has a piece of it.** A name is a claim that the table checks. So a name that is true of an entity in two runs is that entity, or what is left of it in one piece.

Two of today's forms break this rule, one per shape:

1. **Shape 2, `Borders`.** A citation of a wall says "I border it", and does not say "I alone border it". Each citation should say whether the piece holds all of the parent's border with that wall (*sole*) or shares that wall with a sibling piece (*shared*).
   - This is derivable from the wall sets already computed: a wall is shared when two or more pieces of one parent cite it.
   - Sole is spelled as today, so only pieces that share a wall are renamed.
2. **Shape 1, a seam.** A seam takes `Ends` only when another edge has an equal name. It should take `Ends` whenever another edge of the table lies along a meeting that it lies along, meaning a pair of constituents, one from each side.
   - This is the rule faces already follow ("where several finished faces hold area of one, each takes `Borders`").
   - It is the row's own proposal, and the means exists: `Lone::Piece` in `name_edge_pieces`.

With both, the old name is no row. The selection is `Vanished`, the pieces are offered, and `BorderDelta` (ladder rung 3) can say which wall is now shared. Nothing is stored in a selection, nothing is matched, and no run is compared with another.

## Premise check

- **No operation divides a named entity in either shape.** The edit changes the input of the operation that mints the piece, and that operation partitions its own output differently and mints again.
  - So no record of descent can answer: neither `NameTable::denotes` on PR 10961 nor the lineage in PR 11085 has an earlier entity in the run to descend from.
  - "What should a selection ask" is therefore the wrong half of the question. The right half is what makes a re-minted name the same name.
- **The two shapes are two defects under one principle.** Shape 1 is about who counts as a sibling. Shape 2 is about a qualifier that does not state the piece's extent.
- **PR 10961 does not cause either; it widens the reach.** The fix is in the emitters, and is the same on main and on that branch. Whether 10961 waits for it is sequencing, not design.
- **Shape 1 needs 10961's N4 to stay loud.** Main's current means in N1 ("resolves while exactly one piece lies on its line") would hand back the piece with `Ends` in silence, since the other piece is on another line by name. 10961's "the line says what to offer, and never what a name denotes" closes that.
- **Brief errors.** There is no `pieces.rs`; it is `plane_pieces.rs`. `denotes` is described in the PR's README, N4.

## What the names say (worked examples)

**Shape 2.** `wy` and `wx` are the slot's two walls on the land.

| | today | under the rule |
|---|---|---|
| land, no notch | `top + Borders{wy, wx}` | the same |
| piece 2..4, notch in | `top + Borders{wy, wx}` (the silent carry-over) | `top + Borders{wy shared, wx}` |
| piece 0..1, notch in | `top + Borders{wy}` | `top + Borders{wy shared}` |
| the rest of the top | its outer walls | the same |

- **A hole that bites the land's edge along `wy` without dividing it:** the land still holds all of that border, so its name stays. This keeps Ev's "a trimmed face keeps its selection".
- **A straight slot (one wall):** the two pieces tie today and still tie. The flag adds information and never removes any, so ties are exactly today's.

**Why this closes the class (likely; argued, not run).** Take an upstream edit that only removes material.
- A sub-piece B of the old piece X must border some obstacle of this cut. Otherwise its whole rim is the parent's rim, and it is the whole parent.
- That border was X's before, so its wall is one that X cited, or a pocket that now divides and is cited.
- Either the wall is shared with the piece that would have kept X's name, or that piece lacks it. Both change the name.
- A separator that runs from parent rim to parent rim divides the face at the upstream operation, which is loud today.

**Shape 1.**

| | today | under the rule |
|---|---|---|
| seam, wall whole | `Seam{top, Merged{w1,w2}}` | the same |
| piece 0..2.8 | `Seam{top, Merged{w1,w2}}` (the silent carry-over) | the same, `+ Ends` |
| piece 3.2..4 | `Seam{top, w2}` | the same, `+ Ends` |

Both pieces lie along the meeting of `top` and `w2`, so both take `Ends`.

## The cost, as a final state

- **A piece is renamed when a sibling starts or stops sharing one of its walls**, even if the piece itself did not move. Example: the notch widens to x 0..2, piece 0..1 is gone, and 2..4 goes from `{wy shared, wx}` back to `{wy, wx}`. A selection made on 2..4 refuses.
  - It is loud and repaired by `Rebind`, never silent.
  - The seam is the same: it loses `Ends` when its sibling goes.
- **A wall lengthened, or a parent grown,** so that another piece reaches the wall also renames. That is rare, and loud.
- **NS3 holds as written.** "Shares this wall with a sibling" is the entity's own relation to its siblings, and not their number. Its check ("a feature added elsewhere renames nothing that survives") needs the two bullets above as stated exceptions, or an oracle that does not count them.

## Alternatives, each as a final state

- **A. Nothing: redefine N1 so that a piece is whatever its qualifier describes.** Coherent, and no name changes. It loses because it is the "store a question" answer that PR 10510 turned down for landing on something the author did not mean without a word, and because the person in the problem is then never told.
- **B. A piece states its whole rim**, as an edge states both ends. Every division is loud, but so is every trim (a hole, a chamfer at a corner). It contradicts "a face trimmed keeps its name" and Ev's "the third case doesn't seem like it needs to be loud".
- **C. Cite each wall by the stretch held, with the names of the stretch's end vertices.** It tells more pieces apart than the flag, so fewer ties. It loses because it renames on any trim that moves an end of the border, which is far more often than the flag does. It could be added later, for shared citations only, if ties prove common. That makes the flag the easier of the two to reverse.
- **D. The resolver refuses when a sibling cites one of the name's walls, with no flag in the name.** It loses because a piece that has always shared a wall (two lands either side of a tooth on one tool wall) could then never be selected.
- **E. The selection stores context** (the group's size, the siblings, a tombstone to match). The size breaks NS3 in stored form: a second land elsewhere would refuse the first. A match breaks "resolving is a lookup, never a match". Either one keeps identity in two places.
- **F. A record of descent or lineage.** Not applicable, per the premise check.
- **For shape 1 only: the seam's side cites the wall's piece, qualifier included.** It is loud, but it renames a seam whenever its wall is divided anywhere, even far from the seam. That undoes N3's "named the same wherever the cut crosses it".

## Ratified text to change

- **N2, the principle.** Add the rule above as the principle. Its current means are `Ends` for an edge, sole or shared for each `Borders` citation, and siblings by shared source for every kind.
- **N2, Faces table, the `Borders` row.** "the walls that divide it here, each cited by its parent, and whether another piece of the face borders that wall too".
- **N2, Edges.** A seam's pieces are the edges that lie along one meeting of two constituents. Equal names are not required.
- **N3, "A seam's side is the parent…".** The sentence stays, with: where another seam lies along one of its constituents' meetings, both state their ends.
- **N1's "current means" sentence.** Add the face's means beside the edge's.
- **N5, "A cited line".** Offers read every row that shares a source with the line, so that both seam pieces are offered.
- **Provenance.** The N1 sentence "divided … does not resolve, and says so" is agent-written text that Ev approved on PR 10510 ("this sounds good!"). The same claim was put to Ev in the thread, and Ev objected only to making trims loud. I weigh it as wanted.
- This changes what N2 decides, so it waits for Ev.

## Confidence

- The recommendation: **likely**.
- `Borders` flag closes shape 2: **likely** (argued for edits that remove material; not run).
- Sibling rule closes shape 1 on 10961's N4: **likely** (read from the README diff and `name_edge_pieces`; not run).
- Ties are unchanged by the flag: **sure**.
- B and C rename on ordinary trims: **sure**.

## Runs that would decide (none run; no builds allowed)

1. **The reviewers' edit oracle on a branch with both changes.** The flags "face divided, one taken" (13 in R1-second) and the seam shape (11) should go to zero, with no new "named → refused" beyond the two cost cases above.
2. **Shape 2 with a straight slot.** Expect `Ambiguous` on main. R1-second reasoned this and did not run it.
3. **Corpus name digests after the change.** Expect only pieces that share a wall, and seams beside a partly merged wall, to move. A wide move would mean shared walls are common, and would favour alternative C for the shared ones.

## Off the question: three shapes the rule predicts, none run

Each wants a probe, and a row if it is real.

- **Flush member edges at a union.** `Merged{e1,e2}` covers all of `e2`. A value edit shortens `e1`, and the result is `Merged{e1,e2}` for the overlap and `e2 + Ends` for the rest. The merged name probably carries over to the overlap in silence, since N2 gives `Ends` only to the stretch "outside the set". The sibling rule covers it.
- **`Keeps`, at a split.** It cites edges that the piece "holds a stretch of", which is the same incompleteness as `Borders`. A notch upstream that runs from the split's chord to the parent's rim should leave one sub-piece with the old set. The same flag fixes it.
- **A holder that meets no divider** (`name_held_faces`, "takes no wall … its base tells it apart"). It is named bare while it shares a member face with another holder. Under the rule it is a piece that does not say so. Unsure whether a selection can reach it.

## What I did not check

- I ran nothing, and read `borders.rs` and `emit_topo.rs` only in their headers and the two functions named.
- How `Borders` is serialised, and how `words.rs` would say "shared", are not designed here.
- I did not read the probes under `analysis/opus-first/perf-1224`, only `R1-second.md`.
- The dimensions of shape 2's slot arms are my assumption. The argument does not depend on them.

Paths:
- `/root/.local/share/cad-work/fork-pieces/b/crates/editor-core/src/names/README.md`
- `/root/.local/share/cad-work/fork-pieces/b/crates/editor-core/src/names/role.rs` (`Qualifier`)
- `/root/.local/share/cad-work/fork-pieces/b/crates/editor-core/src/names/emit_topo.rs` (`name_held_faces`, `name_edge_pieces`, `Lone`)
- `/root/.local/share/cad-work/fork-pieces/b/crates/editor-core/src/names/borders.rs`