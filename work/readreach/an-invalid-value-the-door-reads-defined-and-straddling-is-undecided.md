---
id: an-invalid-value-the-door-reads-defined-and-straddling-is-undecided
kind: issue
title: An invalid value the read door shows defined at every member and straddling is undecided: E12 lists validity among the door's reads and does not say this
status: closed
priority: P2
cost: M
opened: 2026-12-19
closed: 2026-12-23
---


The read door (PR 8459) reads an invalid value's margin over a box
under `Domain::Checked` (`crates/geom-core/src/sym/read.rs:274`): each
operation's domain is checked at every member of the box, and where the
expression is shown defined at every member and its enclosure straddles
zero, the decision is **undecided**, not invalid
(`crates/geom-core/src/sym.rs:5848`, `decide_sign`; pinned by
`sym::read::tests::an_invalid_value_read_defined_and_straddling_is_undecided`,
`crates/geom-core/src/sym/read.rs:1208`). Where the door shows no such
thing, the value's invalid answer stands.

ERROR-DESIGN E12 ("A value that moves is read through its expression",
`docs/ERROR-DESIGN.md:615`) lists "a value's validity" among the reads
that go through the door, and says the door reads on the intersection
of the value's enclosure and the expression's. It does not say what an
invalid value whose expression is defined over the whole box becomes.
The door's answer (undecided, so the drive bisects rather than refusing
the leaf as a domain violation) is a decision the PR states and E12
does not carry.

**For the designers, then Ev**: is "an invalid value the door shows
defined at every member and straddling is undecided" what E12 decides,
and if so, does E12 say it (a sentence beside "a value's validity"),
with its current means (`Domain::Checked`'s per-member domain check)
marked as such? Until then the door's behaviour is as above; E12 is not
changed by PR 8459. (BOXFINISH read-door lane)

- 2026-12-20 — moved from BOXFINISH to READREACH by the track split (BOXFINISH log, 2026-12-20).

## Closed (2026-12-23): E12 decides it (`readreach/one-view-of-ends`)

E12 as it stands ("How a value is read", `docs/ERROR-DESIGN.md`) puts a
validity through the door with every other read. A value whose own number
does not certify and whose expression the door shows defined at every
member therefore has ends and is valid; where those straddle zero its
sign is undecided, as any valid value's is. The sign's answer is now a
consequence of the validity read and no rule of its own, so E12 needs no
sentence for it. `Domain::Checked` is the read's current means.
