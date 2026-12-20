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
Counted at the switch's fix pass (PR 9610), over `crates`, `demos`,
`tools` and `benches`, by the names a door spells the finished type or
the leaf with: `T::Finished`, `T::Leaf`, `S::…`, `Self::…`, `F::…`,
`<… as AtRestPolicy>::…`, `F: FinishedBody`, `: LeafBody`,
`impl FinishedBody`/`impl LeafBody` and their `dyn` and `<X: …>`
spellings: **225 lines in 45 files** (207 lines in 33 files of `src`).
The wider `::Finished\b|::Leaf\b` reads 259 lines in 56 files. What the
names cannot match: an implicit `&finished` coerced to `&Body` (only
the compiler counts those), a holder that names neither (`Held<T>`,
114 lines), and `AtRestBody<f64>` spelled concretely (2,128 lines in 514
files), which derefs too but is never a dual's.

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
