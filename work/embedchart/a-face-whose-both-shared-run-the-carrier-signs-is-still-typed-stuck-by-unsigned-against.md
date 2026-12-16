---
id: a-face-whose-both-shared-run-the-carrier-signs-is-still-typed-stuck-by-unsigned-against
kind: issue
title: A face whose both-shared run the partner's carrier signs is still typed stuck at that corner by unsigned_against, which can refuse at once a pair a smaller cell would part
status: open
opened: 2026-12-16
priority: P3
cost: C
refs: [a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run]
---

## Finding

From `embedchart/fat-bar`'s review (PR 9443, reviewer B's MINOR-2).
`injective.rs`'s `unsigned_against` types a face stuck at a corner of
two shared arcs (`OnShared::Both`) unless the corner is read as one conic
or is straight in the chart. Since PR 9443, the partner's carrier signs a
run through such a corner where the face's presentation carries the next
arc's own image (`Curved::next`) and the carrier vanishes along it
(`Curved::run_zero`). `unsigned_against` does not ask that, so a pair
whose two faces are stuck together there (`stuck_together`) is refused at
once rather than split. A smaller cell might part it.

It is fail-closed: the worst case is a false refusal, never a false
certificate. No measured body refuses this way. In the fat corner bar,
the pairs PR 9443 turns are not stuck together, because the torus is
`Local` there and not `Structural`. PR 9443 corrects the doc and leaves
the code.

## What a fix needs

`unsigned_against` should exempt a corner that `reading_in` reads as a
run (`Reading::Curve`) where both arcs carry a form (`form_of`), and
where the partner's carrier is the one the arcs are shared with. Measure
it on the both-shared population, the cylinder pencil and the fat bar,
before and after.

