---
id: a-tubes-circle-traversal-is-a-hand-copy-of-swept-segments
kind: issue
title: The tube's circle_traversal is a hand-written copy of swept_segments, declared as one and held by no row
status: open
opened: 2026-12-06
---


Found by PR 8365's review (BOXFINISH arc-turn, style S9). Pre-existing.

`revolve::tube::circle_traversal` (`crates/sweep/src/revolve/tube.rs`)
says of itself "A hand-written COPY OF `swept::swept_segments` for a
known two-arc input instead of a call": the tube stores its caller's
centre and radius with no `ValidatedLoop` to traverse, so it spells
the reversal involution's labels (`(n − j) % n`, `n − 1 − j` at
`n = 2`) and the half turns' senses itself, and "a change to that
builder is a change to this function". No row held it (grepped
`work/` for `circle_traversal`, `swept_segments` and the copy's own
words: `work/band/swept-run-walls-style-residue.md` names a sibling
spelling of the index map in `extrude`, not this one).

Owed: one home for the involution's labelling that both the validated
traversal and the tube's two-arc circle read (for instance a function
over `(n, reversed)` that `swept_segments` and `circle_traversal`
share), or a stated reason the copy stays.

**A third spelling of the relabelling (BOXFINISH's constructed-loop
fix pass, PR 8472).** `profile`'s crate-private `retraced_chain`
(`crates/profile/src/lib.rs`) reverses a table and a constructed loop
by the same rule (vertex `j` ↦ `(n − j) mod n`, segment `k` retraces
`(n − k − 1) mod n`), over the profile's stored segments rather than a
validated loop's, so `swept_segments` cannot call it across the crate
boundary. The two now name each other in their docs; neither claims to
be the one home. Whatever holds `circle_traversal` to `swept_segments`
here could hold `swept_segments` to the profile's rule too.
