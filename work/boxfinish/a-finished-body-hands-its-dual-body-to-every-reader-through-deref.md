---
id: a-finished-body-hands-its-dual-body-to-every-reader-through-deref
kind: issue
title: A dual's finished body hands its dual body to every reader through Deref, so no site says whether it reads the dual body or the base
status: open
opened: 2026-12-19
priority: P2
cost: H
---


## The finding

The replay switch (PR 9610) made a dual's finished body and leaf the
pair `topo::OverBase`: the base scalar's finished body or leaf beside
the dual body. The orchestrator ruled that the pair should not deref to
the dual body, so that every reader says whether it reads `dual()` or
`base()`, and the review's claim "no reader of a finished body reads a
verdict, fact or certificate off the dual body" holds at each site
rather than in aggregate. That could not be done in the switch:
`Deref<Target = Body<Self::Scalar>>` is a supertrait of
`topo::FinishedBody` and `topo::LeafBody` (`crates/topo/src/finish.rs`)
at every scalar, and every generic door reads its operand through it.
At the switch's head, 121 lines across 30 files name `T::Finished`,
`::Finished>`, `S::Finished` or `T::Leaf`, and every `&finished`
coerced to `&Body` is a further implicit site that only the compiler
counts.

What holds today, by type: `kept_verdict` is `None` at the pair; the
census, the flush, `records` and `try_recite` read `base()`; no
certifying bound admits a dual; an edge's certificate and locus and a
chart row's certificate are `Carries = Uncertified` at a dual. By
convention only: a door may run a `_structural` validation twin on the
dual body it derefs to.

It also costs: the piece sort's role readers are handed the dual body
alone and copy it out per read
(`a-duals-role-read-copies-its-operand-out-though-the-operands-finish-holds-the-base`).

## Asks

Take `Deref` off `FinishedBody` and `LeafBody`. Give the pair a named
`dual()` beside `base()` (holding only what a door computes on, where
the type can), and `AtRestBody` a `body()`; have each door say which it
reads. The role readers can then take `base()`, which closes the copy
per read row with it.
