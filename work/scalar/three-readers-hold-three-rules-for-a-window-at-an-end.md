---
id: three-readers-hold-three-rules-for-a-window-at-an-end
kind: issue
title: window_at_an_end, region::landings and carrier_distance::departure each hold their own rule for a window at an end
status: closed
opened: 2026-12-14
closed: 2026-12-23
priority: P2
cost: M
refs: [a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run, 9249, 9241]
pr: 9771
---

Found by the review of PR 9249 (MINOR 3 and a style finding, `likely`). Three readers each decide, by their own rule, whether a refused window is an end's meeting:
- `topo` `splitting::classify::window_at_an_end`: the window's far end must be decided outside the span. Its composite arm is deleted by PR 9249, since no walk-made window reaches it.
- `topo` `region::landings`: a gate PR 9249 adds for legs past a spline arc's vertex inside the gap.
- `geom-brep` `carrier_distance::departure` (called from `topo` `boolean/sectors.rs`): a tangency or touch window whose near end is in band of the span's end is the end's meeting. Its stretch starts past the window's far end.

Since PR 9249 the windows are runs, and the same run reads as the end's to `departure` and not to `window_at_an_end`. Over 579 refused starts no verdict moved, so no wrong answer is known. The rule still has three homes, and their premises diverged in one PR.

**Done when** one function answers "is this window the end's, and with what allowance". It reads the end's meeting as PR 9241's end carries it (the run and the arc), and the three readers call it or say at the site why their question differs. The class to sweep is any reader that compares a window's extent with an end's band.


## 2026-12-21: PR 9688 deletes one of the three

SPLICE's `one-owner-of-an-end` (PR 9688) deletes `classify::window_at_an_end` and `edge_roots`' window arm: at the split plane a window left at an end now refuses `CrossingEscalated` like any other window, and what an end owns is `cross`'s answer alone. Two homes remain, `region::landings` and `carrier_distance::departure`; the row stays open for them.

## 2026-12-22: answered by PR 9688; read against it (unit `a-recorded-end-is-crosss-meeting`)

PR 9688 (`crates/geom-brep/README.md`, merged 2026-12-21) settles the question this row asks: "What an end owns is `cross`'s answer", and a vertex's record only agrees (`curve_face::ends_agree`). `window_at_an_end` is gone, and `edge_roots` refuses on any window. With the SCALAR unit above, an end the composite walk reads ON is now `cross`'s meeting rather than a window, so the composite's end windows left are those of an end it could not place. The other two readers ask a different question:
- `carrier_distance::departure` starts past the run an end's meeting stands for, and asks the side past every meeting a touch or tangency window at the end may hold. It holds no vertex record, so `ends_agree` has nothing to check for it.
- `region::landings`' gate asks where a window's root stands against the leg, not what the edge's end owns.

Neither calls `ends_agree`, so no dropped-call row applies. With that reading the row can close.

## Closed by PR 9771 (2026-12-23)

As the section above proposes: one of the three readers is gone, and the two left ask another question than whose the window is.

## 2026-12-23: `region::meetings` holds no rule of its own

`inside/ruled-face-spline-bounds` removes its gate: it reads any window
over all of it, and asks nothing about an end. `departure` is the one
home left.
