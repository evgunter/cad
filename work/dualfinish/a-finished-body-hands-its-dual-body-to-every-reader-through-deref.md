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
Counted at the switch's last pass (PR 9610, with main merged at `58841ab353`), comment lines left out,
by

```
P='T::Finished|T::Leaf|S::Finished|S::Leaf|Self::Finished|Self::Leaf|F::Finished|F::Leaf|as (topo::|crate::)?AtRestPolicy>::(Finished|Leaf)|F: (topo::|crate::)?FinishedBody|: (topo::|crate::)?LeafBody|impl (topo::|crate::)?(FinishedBody|LeafBody)|dyn (topo::|crate::)?(FinishedBody|LeafBody)|<[A-Z]: (topo::|crate::)?(FinishedBody|LeafBody)'
grep -rEn "$P" --include=*.rs crates demos tools benches | grep -vE '^[^:]+:[0-9]+:\s*//' | wc -l
```

**226 lines in 46 files.** The wider `::Finished\b|::Leaf\b`, same
command: 257 lines in 56 files. Either moves with the tree; the two
reviews' 279/44 and 232/45 were other spellings of the pattern. What the
names cannot match: an implicit `&finished` coerced to `&Body` (only the
compiler counts those), a holder that names neither (`Held<T>`), a type
parameter named other than `T`, `S` or `F`, and `AtRestBody<f64>` spelled
concretely, which derefs too but is never a dual's.

What holds today, by type: `kept_verdict` is `None` at the pair; the
census, the flush, `records` and `try_recite` read `base()`; no
certifying bound admits a dual; an edge's certificate and locus and a
chart row's certificate are `Carries = Uncertified` at a dual. By
convention only: a door may run a `_structural` validation twin on the
dual body it derefs to.

It also costs: the piece sort's role readers are handed the dual body
alone and copy it out per read
(`a-duals-role-read-copies-its-operand-out-though-the-operands-finish-holds-the-base`, merged below).

## Asks

Take `Deref` off `FinishedBody` and `LeafBody`. Give the pair a named
`dual()` beside `base()` (holding only what a door computes on, where
the type can), and `AtRestBody` a `body()`; have each door say which it
reads. The role readers can then take `base()`, which closes the copy
per read row with it.

## Merged from `a-duals-role-read-copies-its-operand-out-though-the-operands-finish-holds-the-base` (2026-12-24, tracker clean-up)

The readers that ask a shell's role at a dual (`crates/topo/src/props.rs` `base_roles`, reached from `members_at_base` and `role_at_base`) are handed the dual body alone and copy it out for each read, though the operand's finish already holds its base body. Hand them the pair's `base()`. A body in construction (the Boolean's own working body) still copies, once per walk. Counted at the switch's head: `far brick` united with `needle` at `Dual64` copies out 3 times inside `topo::union`, 2 of them in role reads.

## 2027-01-02: `LeafBody` and `Leaf` are gone

The box-scalar sweep-leaf switch is deleted, so the pair holds the base's finished body alone, and `FinishedBody` is the
one trait to take `Deref` off. The counts above are from before, and were not taken again.
