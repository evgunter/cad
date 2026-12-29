---
id: an-edge-lying-in-its-own-operands-face-reaches-the-parting-unrecorded
kind: issue
title: An edge lying in a face of its own operand reaches the parting with no record, so only the geometric reading parts it
status: parked
opened: 2026-11-01
priority: P1
cost: M
blocked_on: [the-at-rest-gate-certifies-embedding]
---


Found by the PARTING lane on `parting/parting-reads-records`, measuring
before it rewired `topo::boolean::slit::riders` to ask a plane face of a
line edge only where an edge-on-face record names the pair (its row,
`the-parting-reads-no-edge-lying-in-a-face-no-record-names`). Blocks
that rewiring.

## What

`reduce::sweep_direction` reads one operand's edges against the other
operand's faces only, so a line edge lying in a plane face of its own
operand is recorded only if the operand brings the record with it
(`Glue::records_a` / `records_b`, `OperandRecords`). The public doors
over at-rest operands (`subtract(&AtRestBody, &AtRestBody, tol)` and
its siblings) bring none: `AtRestBody` holds no records. Such a pair
reaches `slit::part_riders` with no record, and today only the
geometric reading in `slit::holding` (`carrier_on_surface`, then the
midpoint's containment) finds it.

Measured instance: `crates/topo/tests/a_vertex_read_again_classes_every_edge.rs`,
`every_edge_a_vertex_read_again_reads_is_classed_against_the_germ`, the
scenes over `tipped_b` ("a tip in the notch": a block less an octant at
`MEET`, union a tet tip whose edges lie on the notch's faces). The tip's
edge along `(1, 0, 1)` lies in the notch face `y = 1` of `tipped_b`
itself; in `tipped_b` both its walls leave on the face's empty side, so
it stays one edge in contact. In an op that flips `tipped_b` (it is the
subtrahend), the walls go into the face's material, and the result
needs the parting. In 10 result cells (over the poses) the records
`part_riders` receives are empty, and:

- the geometric reading parts the edge (the result has one more edge
  and one more face);
- a records-only reading leaves one edge, and `validate_geometric`
  passes the result, so the test (tier 3 asserted) passes too: D1-wrong
  topology shipped silently.

The same measurement saw unrecorded line-in-plane pairs the geometric
reading finds, both walls leaving on the empty side (so no parting
moves), in `a_vertex_read_again_classes_every_edge`
(`partners_along_the_face_build_sound_against_the_germ` and the row
above), `a_vertex_read_by_two_sector_passes`,
`three_solids_on_one_line::a_contact_line_beside_a_face_holding_it_builds_in_every_op`,
`three_solids_on_one_line::a_split_of_an_edge_lying_in_an_earlier_face_reads_its_vertex_against_it`
and `editor-core`'s `names::emit_topo::touch_reread_rows`; unclassified
whether each is the same class (operands built by earlier ops) or a
sweep gap.

## Fix

Either record an operand's own edge-in-face contacts where the Boolean
takes the operand, or carry a result's records on the body the next op takes, so
that every line lying in a plane face reaches the parting with its
record. Then the parting's rewiring can drop the geometric reading for
lines in planes.

## Parked (2026-11-01)

The second fix this row names is HELDRECORDS' ratified unit
`a-finished-body-holds-its-contact-records-at-every-door` (Ev, PR 5967): an `AtRestBody` holds its contact records and
every door carries them, so `tipped_b`'s own tip-in-notch record,
written by the union that built it, reaches the next op. Parked on it.
When it lands, re-take this row's measurement: a body no door built
(a primitive, an import) whose edge lies in its own face still arrives
unrecorded unless its build door records it, and the walls-outside
reads above may be that class. (PARTING orchestrator)

- 2026-11-30: its trigger fired. `a-finished-body-holds-its-contact-records-at-every-door`
  landed as PR 7124 (main `f767b3f1e9`), so a finished body holds its
  contact records at every door and this row is open. Nothing here was
  re-measured on that main. (EMBED orchestrator, closing the trigger)

## Re-measured (2026-12-26, main `23036757e`)

**A body that a door built reaches the parting with its records. A body
imported from STEP does not, and a records-only parting would ship it
with one edge too few, silently.** So this row stays open for that one
class, parked on
`work/embedgate/the-at-rest-gate-certifies-embedding.md`.

**How it was measured.** A scratch probe at the head of `part_riders`
read every edge of the result against every face that it does not bound,
whether or not anything named the pair: the carrier on the surface, and
15 points along the edge read against the face. It printed each pair the
face holds a piece of, with its record or the lack of one, the walls'
side, and the operand of each cell. It ran
over the topo, sweep and editor-core suites at the default ε: all 14043
fast tests, and the 4603 slow ones, of which 893 were stopped at 8 s and
are measured only as far as they got.

**The cells this row named arrive recorded.** Over
`a_vertex_read_again_classes_every_edge`, `a_vertex_read_by_two_sector_passes`,
`three_solids_on_one_line` and `touch_reread_rows` (with the closed-rider
suite, 9967 result cells): 2136 recorded pairs of a line and a plane, 11
of them the subtrahend's own edge in its own face with both walls going
in (`tipped_b`'s class), and none unrecorded. The walls-outside reads
that this row left unclassified were operands built by earlier ops, as
the row guessed: all are recorded now.

**What still arrives with no record, for a line:**

| Class | Walls | Does it need a parting? |
|---|---|---|
| Two pieces of an assembly that rest on each other over an area, or overlap (`an_op_never_joins_two_pieces_that_rest_on_each_other`, `a_boolean_of_overlapping_solids`, `ops_over_an_overlapping_assemble`, `docm6_seam_declarations`, `a_run_over_a_memo_is_the_run_from_nothing` and others) | one wall flush with the face (tangent), or the walls on opposite sides, or both outside | No: the touch is the two faces', which the seat's record or the op's own question holds. In one refusing scene, a bar a few tolerances out of true, both walls read inside, and the op refuses |
| The hand-built bodies of `slit.rs`'s own unit tests | any | Not an operation's result |
| **A solid that a STEP file states** | **both inside** | **Yes** |

**The import, measured through public doors.** A block with a notch,
united with a prism that spans the notch with its lower edge along the
floor: the union records the edge in the floor. `step_string`, then
`import_step`, gives the same solid with no record. A larger block less
that solid:

| | Faces / edges / vertices | Volume | Tier 3 |
|---|---|---|---|
| as built, either reading | 21 / 48 / 32 | exact | passes |
| imported, the geometric reading | 21 / 48 / 32 | exact | passes |
| imported, records only | 20 / 47 / 30 | exact | passes |

The geometric reading finds it because both the edge's ends lie on the
floor's own loops. Its two edges ship unrecorded all the same
(`LineBacking::Structure`), so tier 3′ on that result says
`UnrecordedContact`: the parting is right, and the record is missing.

**Where the record should have been owed.** The gate finishes such an
import. It looks inside one solid for a few kinds of touch only, and an
edge whose ends lie on the face's own loops is not among them. With the
prism held clear of the notch's walls, its ends inside the floor, the
import refuses `UnrecordedContact`. `crates/topo/README.md` says whose
question it is: two cells that meet inside one solid are the embedding
question's to refuse, which the gate does not ask yet. When it does, no
finished body holds such an edge unrecorded, and this row closes.

Pinned by `step-import`'s
`an_imported_solid_resting_on_itself_is_parted_as_the_one_that_was_built`,
which goes red if the parting reads records only before then. Once the
gate refuses this import, that test changes to say so.

## 2026-12-27 — the import's cut holds its record (PR 11874)

The parting cites its own row for a line that nothing cites, so the imported solid's cut passes
tier 3′ on its own records, and a cut and a union across the parted line give what the
native one's do. The same test holds it. What this row owes is unchanged: the import itself
still arrives with no record.
