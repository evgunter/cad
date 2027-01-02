---
id: a-seam-regions-cover-is-counted-without-a-face-that-a-later-round-would-decide
kind: issue
title: A seam region's cover is counted without a face whose side is still open, though a later round would decide it
status: open
opened: 2027-01-02
priority: P2
cost: E
---


Found by the review of PR 11666 (2027-01-02), in `told`
(`crates/geom-brep/src/props/quad/rotational/region_cover.rs`). Checked by
reading it again on that PR's head.

**What it does.** A face whose side reads in band pushes no claim, and so does
one whose side is zero. With two others that read, the count is taken over those
alone, and a cover is answered at once. `narrows` is set and not looked at, so
the later rounds that would have decided the face are never read.

**What it says then.** The review ran `told` on three faces that claim 40, 40
and 50 of a surface of 100, which is twice:

| the third face's area | answer |
|---|---|
| 50 ± 20 | `Over { times: 2 }` |
| 50 ± 51 and wider | `Once` |

So it errs towards passing bits that overlap. It takes three members or more,
one of them entered by the lane and read wide at round 0. **No body is known
that shows it.** The same lines stood in `torus_cover.rs` before sphere regions
came to be counted here too.

The row `a-torus-face-too-thin-to-have-a-side-has-its-bit-held-by-its-edges-alone`
is about a face that no round decides. This one is about a face that one would.

**Done when** a round with a side still open to refinement goes on to the next,
and a cover is counted without a face only where no later round could decide it.
