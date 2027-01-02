---
id: a-crossing-near-a-met-edges-passage-is-read-off-the-nearest-end-of-its-span
kind: issue
title: Whether a crossing lies near a met edge's passage is decided within the band on a lower bound
status: open
opened: 2026-12-26
---

`topo`'s point-in-solid ray count asks whether a crossing of a face's carrier lies near where
the ray passes a met edge (`near_passage`, `crates/topo/src/solid_contain.rs`), and "within the
band" makes the crossing stand for the edge without asking whether the face holds it.

What it reads is `off = max(span.0 - t, t - span.1, 0)`: how far the crossing at `t` lies past the
nearer end of `span`, the advances over which the edge's passages were found. The passage is
somewhere in that span, so `off` is a lower bound on the crossing's distance from it, and a lower
bound short of the band's far edge does not say that the distance is. `[verdicts.apart]` says so of
any lower bound; `k_stats::decide_past` is a length's question.

**How far out it can be:** where the passages are several, their spread was decided within the band
first (`curved_edges::fold`), so the distance read as within K·ε is under 2K·ε. Where there is one
passage the span is a point and `off` is the distance.

Found by reading each caller of `decide_past` for PR 9460's step 1 on `[verdicts.apart]`. No body is
known to be misread by it, and none was looked for. The other callers read the distance itself
(`curved_edges::fold`), show "within" from an upper bound alone (`edge_gap::Reach::of_line` and
`Reach::under`), or act only on "past" (`both_reach_a_touch`, `boolean/mod.rs`).

**Done** when the crossing is read against the farther end of the span, or the span's width is shown
not to matter here and the site says why.

