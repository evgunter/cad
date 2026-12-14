---
id: lines-meets-point-span-arm-reads-a-deep-interior-end-by-length-not-depth
kind: issue
title: lines_meet's point-span arm reads a deep-interior end by length, not depth
status: open
opened: 2026-12-10
priority: P3
cost: E
refs: [check-9-lines-meet-falls-through-to-a-definite-meet-off-both-spans, 8862]
---

PR 8862's point-span arm in check 9's `lines_meet` (`crates/topo/src/validate.rs:11035-11061`) reads an end on the other's line as a point span `(p, p)` through the `overlap` closure (`:11013`), whose Meet test is `along.overlap().lower_end()` (`:11018`). For a point span that is `0 − noise`: the overlap's length, not how deep inside the span the point lies. So a T or L whose point is deep inside a long edge reads Unsure where it used to read Meet. The T with `a` = (500, −3) → (500, 0) on `b` = (0, 0) → (1000, 0), at band (1e-12, 1e-11), carries noise 3.55e-12 and straddles.

This is the safe direction (Unsure, never a wrong Meet), but it disagrees with:

- `profile::seg::line_span` (`crates/profile/src/seg.rs:1232`), which reads the depth `min(t, L − t)`;
- `OnOneLine::apart`'s doc (`crates/geom-core/src/one_line.rs:128`: "a point … reads how deep inside it lies");
- `seg.rs:1889-1890`, whose "so the two doors give one answer" is then false.

Fix:

- Read depth for a point span (the depth `OnOneLine` already documents, or `min(t, L − t)` as `line_span` does).
- Add rows for the arm's Meet and Apart branches; neither has one. Meet at `:11051` and the `None if on_line => Apart` at `:11058` are unpinned. The Apart branch looks nearly unreachable (a sliver about `1e-15 × length` wide): find a witness, or argue that in the arm's doc.
- The `overlap` closure's comment (`:11007`) says how far `[p0, p1]` reaches *in*, where its lower bound reads how far *out*; fix the wording.
