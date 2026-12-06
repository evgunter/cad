---
id: a-family-slots-member-fault-repeats-the-nodes-failure-words-in-properties
kind: issue
title: A family slot's member fault says the node's failure words a second time in Properties
status: open
opened: 2026-12-05
---


Found by the GRAPH unit `graph-status-in-properties`'s sweep for
every surface that draws a node's failure words (GUI-DESIGN G4: "a
failure is said in words once, in its node's status").

`crates/viewer/src/props.rs`, `MemberFault::slot_fault`: a slot whose
expression reaches indices whose members cannot be listed carries
`SlotFault::Members { said }`, and `said` is
`spoken_by(&MemberFault::node_error(), doc)` — the kernel's own words
for the refusal the evaluation then records against the node
(`NodeErrorKind::TwoBinders`, or a member count's
`MemberCountFault::node_error`). The slot row draws it under the slot
in the Properties pane (`pane::properties`' `slot_notes` /
`reading_faults`), and since that unit the node's status section at
the top of the same pane (`pane::status::status_ui`) draws the
node's failure words too. A node refused this way therefore says the
same sentence twice in one pane.

Not verified with a live document: whether every `MemberFault` the
slot reads is exactly the refusal the evaluation records (a draft's
slot read before it commits is not yet a node failure, and there the
slot's words are the only ones). The fix is probably that the slot
row points at the status (or says its fault in its own, shorter
words) while the evaluation carries the same refusal; the census
`tree_badges::a_failures_words_have_one_drawer` does not see it,
because the words reach the slot as an already-spoken `String`.
