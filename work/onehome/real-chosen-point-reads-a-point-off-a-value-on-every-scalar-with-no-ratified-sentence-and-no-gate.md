---
id: real-chosen-point-reads-a-point-off-a-value-on-every-scalar-with-no-ratified-sentence-and-no-gate
kind: issue
title: Real::chosen_point reads a point off a value and returns it as a T on every scalar, with no ratified sentence and no gate on its callers
status: closed
opened: 2026-12-05
closed: 2026-12-12
priority: P1
cost: M
refs: [7835]
pr: 9047
branch: boxfinish/anchor-place
---



Found by a designer of BOXFINISH's over-wide-support weighing
(2026-12-05), verified by the BOXFINISH orchestrator, and filed here
because `chosen_point` and its one caller are ONEHOME's (PR 7659,
`onehome/anchor-at-a-point`; PR 8270, `onehome/sym-anchor-at-a-point`).

## What

`Real::chosen_point` (`crates/geom-core/src/real.rs`, with `Interval`
and `Sym` implementations) takes a value held at a box scalar, picks
the middle of its enclosure and returns it as a value of the same
scalar; at `Sym` the result is a literal that no parameter moves.
Elsewhere it is the identity. Its doc states when that is valid ("it
serves only a caller to whom any point of the enclosure is as good as
the true one") and nothing enforces it: there is no gate, no list of
call sites, and no sentence in `crates/geom-core/README.md` DL5.2,
whose place row says "a place is never a `T`" and whose constant row
says a constant "enters through the door that shows why it is one".
One caller outside tests: `geom_brep::extent` (a face's anchor).

## Why it is a question for Ev, and where it is asked

On PR 7155 Ev accepted a place going in and held back the other
direction ("no obvious way to convert to f64 and back in a way that's
valid"). BOXFINISH's `[ev]` PR 7835 asked Ev for that direction for the
side reader's ray, and its designers rejected "a `place()` projection
on every deciding scalar" on the way. `chosen_point` is that
projection, and it merged in a PR that was not put to Ev.

**It is put to Ev on PR 7835** (rewritten 2026-12-05): (a) ratify it,
with one sentence in DL5.2's constant row and a gated list of callers
each with its argument that any point of the enclosure answers alike;
or (b) take it out and give the anchor a chosen thing with no accessor
that only an evaluator takes. All three designers hold that it crossed
the PR 7155 line; two lean (a), one (b), none sure.

## Owed, after Ev answers

- (a): the gated call-site list (as `register_equal`'s), with the
  anchor's argument; the README sentence lands with PR 7835.
- (b): `chosen_point` removed and the anchor re-posed.

## Closed (2026-12-12): (b), with the choice read inside the slide

Ev answered PR 7835 with the choice read inside the one function
(2026-12-06), and ratified DL5.2's place-row sentence: a place may be
read off a value only inside an operation whose result is the same set
at every place it could have been, and it does not leave that
operation. PR 9047 (BOXFINISH, `boxfinish/anchor-place`) removes
`Real::chosen_point` from every scalar and reads the anchor's place
inside `geom_brep::surface_anchored_at`, through a door
(`geom_brep::AnchorPlace`) the scalar's at-rest policy supplies; its
`Bounds` ledger entry (`anchor_place`) states the admission test. The
gated call-site list is `clippy.toml`'s `disallowed-methods`, which lists
the slide and the door's constructor, with an `#[expect(…, reason)]` at
each production site. The lint job's unforced gating clippy reds a use
in a scope that carries no such expect of its own. It does not see a use
under an expect written for another listed path, nor an arm under
`cfg(not(feature = …))`; examples and `demos/tour` deny nothing. The numbers main
computes are unchanged; at `Sym` the place is now its own unknown
rather than a literal.
