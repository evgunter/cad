---
id: a-straight-cubic-over-a-trim-edge-refuses-once-split-there
kind: issue
title: A solid with a straight cubic edge crossing half a zero band outside a trim edge refuses once the edge is split at the trim, where it was built
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by the trim-side unit (PR 9799), putting the example of PR 8145
through the public Boolean.

**What is wrong.** DL5.2 splits an edge at the trim meeting and not at its
root, so one fragment starts on the trim edge, within the band of the
face's surface, and has its root some hundreds of zero bands along. Where
the edge is a straight cubic that fragment's reading against the same face
refuses. Where it is a line the body builds.

**Measured** at ε 1e-9 through `topo::union`, `subtract` and `intersect`:
a triangular prism whose two long edges cross a brick's face at a sine
`s` in {1e-2, 1e-3, 1e-4}, passing `over` zero bands from the brick's
upright edge, each edge a line or the same line stated as a cubic Bézier.
Twelve poses for each entry (two slopes, two sides, three operations).

| edge | over | main `6fbcbd9eca` | PR 9799 |
|---|---|---|---|
| line | −0.5 | builds | builds |
| line | 0.1, 0.5, 0.9 | refuses (`Escalated`) | builds |
| cubic | −0.5, `s` 1e-2 and 1e-3 | **builds** | **refuses** (`SplineCrossingUnsettled`, `Tangency`) |
| cubic | −0.5, `s` 1e-4 | refuses (`Escalated`) | refuses |
| cubic | 0.1, 0.5, 0.9 | refuses (`Escalated`) | refuses |
| both | 1.5, 5 | refuses (`Escalated`) | refuses (`Escalated`) |
| both | 40 | builds | builds |

So 24 poses that main builds are refused. Main splits those at the root,
500 or 50 zero bands from the trim edge, which is what DL5.2 rules out.

**A second thing the probe showed.** Some of the cubic poses refuse as
`BooleanError::InvalidInput`, with the words of
`face_reading::RUN_PAST_THE_BOUNDARY`: `reduce::spline_verdict` turns an
unbuilt pose into a fault of the operand. The operand is sound.

**Where it belongs.** That second refusal is the one
`work/splice/a-joined-runs-boundary-meeting-is-not-read-as-its-event.md`
holds open as a design question, and the first is likely the same end
reading; that was not traced.
