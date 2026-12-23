---
id: limb-twos-memo-key-is-rendered-as-text-on-every-call
kind: issue
title: Limb 2's memo key is rendered as text on every call, before the first reading that usually makes the memo unneeded
status: closed
opened: 2026-12-22
priority: P2
cost: M
closed: 2026-12-22
---


## The finding

`limb2_memo::Key` (`crates/geom-brep/src/pcurve_cache.rs`) is the carrier,
the surface, the window and the band rendered through `format!`, every
number as text. `limb2_offset_sup` builds it, and a second rendering of it
with the parts, before it takes the first reading (`limb2_quick`, or the
closed form's) that usually decides the limb with no memo read at all;
`limb2_quick` renders the same carrier and surface again for its own key.
Rendering is 16.9M of the 150M instructions of twenty `extrude` iterations
at `3cee88e` (11%).

## What a fix is

The key as words, the way `span_memo`'s key beside it already is: each list
behind its length and each variant behind its tag, each scalar as its
certified bracket's two ends' bits, beside the witness kind. It is still the
whole input, compared whole, so no hash stands for it and no collision can
return another input's round. And it is built once, where a memo is first
read, not on the path that reads none. Every input that had a key of its own
keeps one of its own: two inputs share a key after the change exactly where
they shared one before, or where every number the round reads is the same.

Measured with `tools/scn/count.sh` on the branch `analysis/speed/daily`.

## Closed

The key is words (`crate::memo::Words`, which `span_memo` reads too). The
operands' part of it is written once on every call, since the first reading
of a curved closed form keys its spans by it and every other carrier goes to
the rounds; the rounds' key, which adds the window and the band, is written
only where a round is first read.

It holds more than the text did: every number the carrier's and the
surface's own walks visit, so a frame's stored third axis too, and an
uncertified scalar's ends. Two inputs that differed only there shared a key
and now do not.

Instructions per iteration, before at `f80a820d87` and after with this
change alone on it: `extrude` 10,996,559 to 10,135,905 (-7.8%), the union of
two bricks 27,676,188 to 26,820,676 (-3.1%); `validate` and `revolve` are
unchanged. A first version, whose key held neither the third axis nor an
uncertified scalar's ends, counted the same to 0.01%.
