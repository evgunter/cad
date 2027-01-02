---
id: a-clearance-claim-and-a-zero-gap-value-say-one-thing-two-ways
kind: issue
title: a Clearance claim and a Value claim over a Gap measure both say 'the gap between these', and only the second quiets a check
status: open
opened: 2026-11-22
priority: P2
cost: M
---

Found by OFFER's designers (2026-11-22), who were weighing `work/offer/a-check-offers-no-way-to-add-the-assertion-it-asks-for`. Both checked it in the tree.

The document has two ways to assert something about the gap between two things:
- `Claim::Clearance`, which is what the viewer's only assertion door, `SessionOp::AddClearance`, writes;
- `Claim::Value` over the output of a `Gap` or `Distance` measure.

The at-rest checks accept only the second as quieting a coincidence: see [assertions.quiet], and `checks::at_rest::quiet_row`, which matches it. So a person who answers a check's "assert the coincidence" with the clearance tool writes an assertion that leaves the finding loud.

The question is whether both claims should exist, and if so, what each means that the other does not. It may be a `[one-way]` question for Ev. OFFER's offer unit will build a general add-assertion door over the measure claims. It needs this answered to know whether clearance is one of that door's measures or a separate claim. (OFFER orchestrator)

## Evidence: the viewer's one assertion tool writes either (OFFER, 2026-11-22)

`SessionOp::AddClearance` is now `SessionOp::AddAssertion` (`offer/the-viewer-has-one-assertion-tool`), and its claim is `AssertedClaim::Clearance` or `AssertedClaim::Value` over a `Gap` or `Distance` (`crates/viewer/src/session/op.rs`). So clearance is one of the tool's measures, chosen on the form, until this row says otherwise. The row `assertion_tool::a_gap_of_zero_between_touching_walls_quiets_their_contact_and_a_clearance_does_not` (`crates/viewer/tests/assertion_tool.rs`) holds the split this row describes: over the same two picks, a `Gap = 0` quiets the contact and a clearance `= 0` leaves it loud.

## The answer (ERROR-DESIGN E3, PR 11282)

Both claims stay, and they say two things. Over a contact, an
`offset` or `min offset` of 0 says that the parts touch and do not enter.
`min distance = 0`, as a clearance is now written, says only that no
space is left between them, which is true of an overlap as well, so it quiets
no contact of a face. Between two edges, or a vertex and either, it is what the
finding would mint (E3). What is left is the tool's part: where someone writes `min
distance = 0` over a found contact, it says so, and offers the form that the finding
would mint.
