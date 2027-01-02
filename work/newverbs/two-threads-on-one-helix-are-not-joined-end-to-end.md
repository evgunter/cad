---
id: two-threads-on-one-helix-are-not-joined-end-to-end
kind: issue
title: Two threads on one helix, one ending where the other starts, are not united
status: open
opened: 2026-12-27
priority: P1
cost: M
---

Two M6 threads of two turns each about one axis, the second starting in the
plane that the first ends in and on the same helix, share that end and no
more. Their union refuses:

- at 1e-9, `Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted,
  error: Unimplemented })))`: "a Nurbs described surface, or a Nurbs carrier
  whose description names no surface". The walls of the two run on into each
  other smoothly, so an edge between them has no sine to be stated by.
- at 1e-6, whether a wall keeps off the other thread's crest is in the band.

One less the other is right at 1e-9. The same union refuses the same way at
1e-9 where the crest and the root are fits, so the cylinders are not the cause.
Nothing was traced past the messages.

**Way through**: sweep the longer thread as one.

## Done when

The two are united into the body that a sweep of all four turns gives, by
volume and by a clean validation, or the refusal names the way through.
