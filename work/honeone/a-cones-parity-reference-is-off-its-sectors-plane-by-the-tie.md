---
id: a-cones-parity-reference-is-off-its-sectors-plane-by-the-tie
kind: issue
title: A gathered cone's parity reference stands off its sector's plane through p by the tie, scaled out to q's distance
status: open
opened: 2026-11-02
priority: P3
cost: E
---


Found by `link::cone_fuzz::a_given_side_never_contradicts_the_exact_oracle` while it was being written (ties up to `1.5·δ`, `δ` up to `100·Kε`, far past what the boolean builds).

`link::Cone::reads_given`'s parity reads `q` along the arc to a reference `w` on a sector `T`, taking the material as the side behind `T` at `w`; the argument needs `w` on `T`'s plane through `p`, so the arc meets that plane only at `w`. `w` is built from `T`'s rays relative to `p` (`(a − p) + (b − p)`, or the bisector) and carried out to `q`'s distance (`ArcReach::reference`). A gathered cone's rays are fixed at points of faces whose apex stands up to the tie off `p` (`Cone::gathered`; `sectors::line_fans`' opposite ray is `2·apex − l`), so a ray's point stands off `T`'s plane through `p` by up to twice the tie, and the reference by that much times `|q − p| / |c|`. Nothing checks `w`'s side of `T`. Witness (seed `0x7402f11c0fd69872` of the fuzz before its ties were held to `0.9·zero`, ε 1e-9): a line cone of two flanks a hair off a half-turn, tie `2.3e-7`; `q` reads `In` by the first reference and, where the slack refuses the first two references' crossings, `Out` by the third, whose `w` stands `1.35e-6` off `T`'s plane while `q` stands `−6.4e-7` off it, so the arc crosses `T` uncounted.

Not reachable at the ties the boolean builds as far as the suites and fuzzes show (a vertex pair decided one point stands within the zero band, `w`'s offset then within the slack the readings already widen by), but nothing states the bound. Owed: a reference read only where `w` reads on `T`'s plane over the reading (or projected onto it and checked inside `T`), or a stated bound on the offset; the witness pinned.

Moved from ONEREAD to HONEONE on 2026-11-20, by `git mv`, when ONEREAD merged into HONEONE: ONEREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEONE carries.

## 2026-12-05: a change of a query's arm moves which reference answers

From the link's departure unit (`oneround/the-links-cone-takes-the-departure-record`, PR 8333). In a cone of directions a query is read at its arm, and `rest::at_apex` now reads a nappe's centre as its axis direction at the nappe's arm `l` where the point picture read it at depth `l·cos α`. Where a parity arc's meet sits within the band of a sector's bound, the reading at one depth places it and at the other leaves it unplaced, so the reference refuses at one and the climb passes to the next reference (`link::depth_rows::a_meet_in_band_at_the_shallower_arm_places_at_the_nappes`). The verdict then rests on this row's premise, that every reference of a cone that closes reads one material: per decision a definite sign never flips between the depths, but which reference answers can. On a two-sector cone that does not close (not a cone any reader is handed) the unit saw the verdict flip `Out` to `In` between the depths for exactly this reason. The premise carries more weight than before.

- 2026-12-22 (from `a-gathered-cones-tie-is-charged-per-pair-and-a-reach-re-read-at-another-apex-widens`), read on that unit's branch: **the offset this row names is gone from a gathered cone.** `Cone::gathered` builds a cone of directions, so a reference is drawn from the sector's ray directions (`Picture::references` for `Dir`) and lies on the sector's plane through `p` to rounding, whatever the tie; `ArcReach::reference`, `(a − p) + (b − p)` and the far points are the point picture's, which a gathered cone no longer takes. What is left is a planar touch's link of real points (`Link::of` gathered across keys), and the premise the section above names, that every reference of a closing cone reads one material.

- 2026-12-25 (from ATTEMPTS, PR 10855's review): **the premise fails for corners within the band, read by a long probe.** Two sheets less than ε apart as far as they run are past the band at the probe's distance, where a reference was read, so references gave two classes. `link::Cone::end_on_sheets` reads a gathered cone's reference no farther out than the two sheets run along it (`a-long-edge-over-a-tied-seam-is-named-by-a-wedge-that-no-solid-holds`). A link of points is unchanged. Corners that share more than the band allows still break the premise.

- 2026-12-29 (from ATTEMPTS): **one reader no longer takes the premise.** `link::Cone::side_tied`, which `vtxfac::cone_classes` asks, reads the arc between each reference it went past and the one that answered (`Cone::one_class`), and leaves by name one that is not shown to read alike. In drawn corners that share 30 ε and more, a member read the other class than its box and its witness did, with nothing in band. `recl` still takes the premise.
