---
id: a-refused-step-also-reads-as-an-unfinished-program-in-method-names
kind: issue
title: beside a step's own refusal the profile editor says the unfinished path a second time, in method names
status: closed
opened: 2026-12-23
priority: P3
cost: E
closed: 2026-12-23
---

## Finding

Driven at 1280x900 with a second loop of `start at` (0, 0), `line to`
(13, 0) and `continue straight to` (0, 15), in mm. The editor says two
things in the danger colour. The first is the step's own refusal, and is
right: the target is 15 mm off the run's line. The second is the document's:

> pending, not in the document: the edit was refused: Profile 1's sketch
> refused: the program ends at tip state DirectedPoint without closing the
> loop, at loop 1 step 3. Recourse: continue with Angle, Toward, Tangent,
> Cusp, Turn, Line, LineTo, ContinueTo, ArcTo, ArcOnto, Fillet, FilletArc,
> ArcFillet or ArcFilletArc

It names verbs by their identifiers, where every row and menu says a phrase
(`sketch::verb_phrase`), and offers fourteen ways on from a step that is
refused.

## Where it comes from

`is_unclosed` in `crates/viewer/src/pane/profile.rs` recognises this
refusal, and it is dropped only where the preview says that the chain is
unfinished (`says_unfinished`). Here the preview says a step's refusal
instead, so both are shown. Read, not stepped through.

Wanted: beside a step's own refusal, nothing of the unfinished chain, or
the one sentence that `sketch::not_closed` writes.

## Why P3

The first of the two says what is wrong. The second is noise beside it.

## Closed (2026-12-23)

There is no pending change to refuse any more: each step lands, and the
profile's status says one refusal of it. Every sentence about a step's
order is `profile::path::words::Order`'s, in the pane, the checks list, a
hover and a reader's failure. It names steps by the menu's phrases, and
offers what can follow the step before.
