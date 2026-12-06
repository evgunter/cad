# The unit: the storing door admits at a dual on the value channel

You are the IMPLEMENTER of
`work/boxfinish/the-storing-door-admits-at-a-dual-on-the-value-channel.md`
(P1, letter M; review tier DUAL, sequential: a soundness door). Read
the row first; it is the specification. Then its parent,
`work/boxfinish/a-replay-finish-admits-a-body-the-builds-own-finish-refuses.md`
("Decided" and "The cut"), and the pages it makes true: the geom-core
README's DL5.2 (the storing-door paragraph), the geom-brep README's two
dual sentences, `docs/DUAL-DESIGN.md` DL3. Those pages are written in
the present tense and are AHEAD of the code (PR 8350): your unit makes
those sentences true and names them in its PR body.

Evidence, on `boxfinish/briefs` beside this file: `M27-report.md`,
`probe3-dual-side-census.md` and its appendix,
`fork-replay-finish/build-cut-opus.md` (U3) and `build-cut-fable.md`
(units 2 and 3), `fork-replay-finish/probe3-bound-both-cases.md`.

**Base.** Cut `boxfinish/storing-door` from
`origin/boxfinish/body-scalar-map` (the map unit, unmerged, head
`4093bfba50` when this was written). Its mechanism is
`geom_core::scalar_map::MapScalar<T>` (GAT `At<U>`, a `Mapping` with a
sealed `Lift` and an `Arc` memo) with `#[derive(MapScalar)]`; read its
module docs before the door. The map lane keeps working on that
branch: merge it in when I tell you it moved, never rebase. Your PR
goes against `main` once the map has landed; until then push the
branch and open no PR.

Binding, by path: `docs/prompts/implementer-discipline.md` (in full),
`CLAUDE.md`. Foreground rule, both halves: never arm waiters or
background chains for your own builds or tests, and launch any job that
would outlive a 600 s foreground call `setsid`-detached to a log,
record its PID and poll it in the foreground; never end a turn with a
job running. Your own `CARGO_TARGET_DIR` outside the checkout
(`/home/user/storing-door-target`), `CARGO_INCREMENTAL=0`, scratch
under `/home/user/storing-door-scratch/`. No Co-Authored-By trailer,
no model names anywhere.

## What the final state has to be

- `impl StoresCrossing for Dual<B>` (`crates/geom-brep/src/curve_face/store.rs`)
  hands the proposal ON THE VALUE CHANNEL to `B`'s own admitting side
  (the same code a plain build at `B` runs: no second copy of the
  admit), keeps the admitted value's bits and the reach `B` states, and
  adds the tangent of the equation the root solves (DL5.2). The dual
  side has no admitting logic of its own.
- `Proposal`, `Along`, `Span` and `InfSpeed` get their value view
  through the map unit's mechanism (the derive, in their defining
  crate), not by hand in the door. If the mechanism does not fit one of
  them, that is a finding for me and the map lane before you write
  around it.
- `Bounded::Lifted` loses its maker. The variant and its reader arm
  (`Bounded::candidates`, `Reach::restated`) go if nothing else makes
  it; the `StoresCrossing` dual doc's "the base build made that
  finding" goes with it.
- One entry (`Place::stored`), three callers: a split's section vertex
  (`splitting/classify.rs`, `stored_crossing`), the reduce's placed
  crossing (`boolean/reduce.rs`, `span_verdict`), a traced profile step
  (`boolean/trace.rs`, `meetings`). Check the three against the tree.
- Signature claims (`docs/prompts/designer.md` §3): one sentence per
  scalar the door admits (`f64`, `Interval`, `Dual<f64>`,
  `Dual<Interval>`, `Sym<_>`, a dual of a `Sym`), saying what the
  stored value and its reach mean there. Exclude by the bound what has
  no sentence.
- The evaluation's record (`evaluate_recorded`, `BoundToRecord`) STAYS:
  a later unit removes it. While it exists it is your instrument (below).

## An opening note first (under 30 lines), then carry on

1. Today's behaviour, counted: over the dual corpus (the 28 dual test
   files and the tour's dual drives), how many crossings reach
   `Place::stored` at a dual, by caller, and how each is bounded today
   (`Lifted`, `Unstated`, other).
2. Where `B`'s side refuses on a dual run's value bits today (it is
   not asked today): run the base admit beside the dual side on the
   corpus, read-only, and count agreements, base-refuses and
   base-admits-with-another-reach. This is the population your change
   moves; a base refusal on a document the record admits is a finding
   to bring me before the switch of behaviour.
3. Your plan in five lines, and whether the three claims the probe read
   and did not trace hold: every traced profile step is admitted in the
   profile's `f64` first pass; what consumes a refused section verdict
   past the section-pair certifier.

## Rows the unit owes (name the mutant each is red under)

- The dual side refuses exactly where the base side refuses on the
  same value bits: plant a candidate off its surface, at `Dual<f64>`
  and at `Dual<Interval>`.
- No searched crossing that stores at a dual today stops storing:
  counted before and after, by caller; any that does is listed with
  its reason.
- The kept reach is the admitted one, not the search's `along`.
- No number carrying a derivative reaches the admitting check: the
  compile-fail pins stand, and one more if the new path opens a route.
- The tangent: the stored crossing's derivative equals the implicit
  one (a finite-difference row at `f64` on a moving crossing is
  enough), including where the base moved the value from the proposal.
- Against the record, while it exists: on the dual corpus, every
  crossing the dual build stores has the record's value bits and the
  record's reach.

Run, and say what ran: geom-brep and topo fast sets, the slow tests
your diff names, the dual files of editor-core, the 1e-12 and 1e-6
rows of the touched crates. Sweep (§5): every maker and reader of
`Bounded`, every `impl StoresCrossing`, with what the pattern could not
match. What you find outside the unit is filed (§6).

## Report

The opening note; then ONE report when the branch is whole: head sha,
the door in five lines, the counts of items 1 and 2 re-taken, rows and
mutants, the sentences made true (quoted), what ran and what did not,
deviations, rows filed. First line of every message: your estimate of
the time left.
