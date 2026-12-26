---
id: an-op-does-not-see-an-operands-unread-contact
kind: issue
title: A union joins two solids of one operand whose contact did not read, and says nothing
status: closed
opened: 2026-12-25
priority: P0
cost: M
closed: 2026-12-25
pr: 11129
---

`Held::apart` (`crates/topo/src/boolean/ops.rs`) refuses a result that holds both
faces of a carried face–face record in one shell. It reads records alone. Where the
census could not read whether two solids of an operand rest on each other over an
area, there is no record, and a union that joins the two elsewhere can build the seat
in as a crack.

**Why the op cannot say so today.** The census's findings are beside the finished
body (`Censused::findings`, `crates/topo/src/finish.rs`), and not in it. An operand
is the finished body: its records and its `Bar`. The bar cannot say it either.
`Bar::Tier3` says that something was not read, and not which pair, and a body with
nothing to record has it as well; `Bar::Tier3Prime` is over the body's records, and a
contact that was never recorded does not lower it. Measured on the assembly of a plate
and a round boss less a slot across the seat: the operand is `Tier3` with 5 findings,
and the result is `Tier3Prime` with 2 records and no pair of faces, which
`validate_pseudomanifold` refuses. So no guard may ask the bar.

**What reaches it (measured).** Two bars at rest across each other whose outlines
hold an arc: far ends round with flush sides, near ends round, or one round corner on
a flush side (`SEATS` in `crates/sweep/tests/a_rest_with_an_arc_is_one_record.rs`).
Finishing the two hands back 9 to 12 findings, the seat's pair of faces among them,
and records nothing: the walls about the seat stay `CensusUndecidable` against the
other bar's cap (`Undecidable::MayOverlap`), and `record_at_rest` records no touch
between two solids with such a finding. `boolean_op_with(Union, u, bars)`, `u` a U
that joins them away from the seat (the row in `crates/topo/tests/
a_rest_is_one_record_however_many_segments.rs`), then returns `Ok` for all three:
one solid, one shell, `Bar::Tier3`, no record, and four faces left on the seat's
plane, a crack through the solid. `validate_pseudomanifold` refuses that body; the op
says nothing. For the second shape, a slab less the bars builds with two faces
left on that plane as well.

The refusals did not come from this: a curved pin in a bush, three poses, refuses
every union with a slab (`Escalated`).

**Two ways to close it.** The finished body carries the pairs its census found and did not
record, or left unread,
and the result gate refuses where one shell holds both faces. Or a finding of an
operand is handed on as a finding of the result. The first refuses at the op that
would build the crack, and needs the pairs to follow the op's lineage as records do.

## Closed by PR 11129 (2026-12-25)

Neither of the two ways: the result gate asks the faces, and no list of open pairs has
to follow the op. Where a solid of the result holds faces of two solids of one operand
(`CameFrom`, `crates/topo/src/boolean/ops.rs`), each opposed flat pair of them is read
(`Held::joined`, `census::joined_rest`). A pair at rest refuses `TouchesItself`, and a
pair whose reading does not decide refuses `JoinedRestUnread` with the reason. The three
pairs of bars above now refuse in both operand orders, or build where the seat is clear
of the op. The bars finish with 8 to 11 findings, not 9 to 12.

No op in the fast sets of `sweep` and `editor-core` newly refuses: 24 ops there join two
such pieces, and all 166 pairs that they ask read clear.

**Left to other rows.** A curved seat still builds its crack:
`a-cut-by-a-curved-seat-keeps-its-two-faces-held-apart-by-the-record` (PR 11161). Two
long bars turned by a few tolerances on each other refuse a cut as a kernel defect:
`work/parting/a-cut-by-two-bars-a-few-tolerances-off-their-seat-refuses-edge-in-face.md`.
