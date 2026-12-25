---
id: six-doors-hold-a-reading-off-the-record-and-each-why-is-read-by-nothing
kind: issue
title: Six doors hold a reading off the record, each dropping other channels, and the reason each site gives is read by nothing
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found in PR 10499's review. `geom_core::k_stats` has seven ways (six when this was filed; `proved`
gained callers on main and stayed) to take a
reading and leave some of it off the caller's frame. Each says what it drops
in its own doc, and nothing says how they differ from one another. K samples
reach the sink under all of them.

| Door | Verdicts | Escalations | What the site gives |
|---|---|---|---|
| `unlogged` | dropped | dropped | a ledger row |
| `check_unlogged` | dropped | dropped, but handed on inside an attempt of the reader door | a ledger row |
| `unlogged_but_escalations` | dropped | kept where the outcome is a refusal | a ledger row |
| `splice_superseded`, and `supersede` with a reason | kept | dropped | nothing, or a `why` |
| `step` | dropped where settled, kept otherwise | the same | a `why` |
| `one_sided`, `prove_one_sided` | dropped until `rests` | dropped until `rests` | a `why` |
| `proved`, a question asked one way and then the other | kept | dropped | a `why` |

Two things are wrong with that:

- **A site picks a door by which channels it drops**, where what it knows is
  why the answer does not rest on the reading. `Span::clear_by` kept its
  verdicts by using `supersede` where `step` was meant (fixed in PR 10499).
- **`why` is read by nothing.** Every door that takes one starts with
  `let _ = why;`. A ledger row is at least checked to exist
  (`geom-core/tests/flagged_census.rs`).

**An idea from the review:** one door that returns a `must_use` result with
two exits, `rests()`, which puts the reading on the record, and
`dropped(why)`, which says why it is not there. A site then has to say which,
and a reading that is neither is a compiler warning. `OneSided` has the first
exit and not the second: a test read and let fall says nothing where it falls.

Not built, and the sites of these doors were not swept for a wrong pick.

**Built since for a whole run** (PR 11128): `k_stats::sealed` returns a
`must_use` value whose exits are `splice`, `superseded` and
`dropped_under("F..")`, and the census holds the row to exist and to state its
kind. The one-sided doors, `step` and `supersede` still take a `why` that
nothing reads.
