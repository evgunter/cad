---
id: revalue-declared-tangency-reads-a-contacts-touch-that-does-not-re-value
kind: issue
title: revalue_declared_tangency is red on main: a contact's Touch margin does not re-value
status: open
opened: 2026-12-24
priority: P2
cost: M
---

**What happens.** The slow-set row
`editor-core::all revalue_corpus::revalue_declared_tangency` fails on main at
`b1b9779bc2`, run alone at the default ε. It passed on the gate before that
main came in (the gate's `b3b6b6b248`, main at `f6c8ec80dd`).

With that main merged into the gate (`501a7dcc61`) it fails at
`crates/editor-core/tests/revalue_corpus.rs:789`: the margin of
`geom_brep::ContactRead::Touch`, evaluated from the first build's expression
at the second build's parameters, is not the margin the second build took. The
row calls that a laundering, a computed value that came back as a constant. It
is the only one of 4,014 compared decisions. The text of main's own failure was
not kept, so that it names the same decision there is still to be checked.

**Where to look.** `ContactRead::Touch` is decided under
`CONTACT_TOUCH_ROWS` in `crates/geom-brep/src/contact.rs`, which PR 9707
rewrote. No run separates that PR from the others of its range.

**Why it was not seen.** The row is in the slow set, which a pull request's
checks do not run.
