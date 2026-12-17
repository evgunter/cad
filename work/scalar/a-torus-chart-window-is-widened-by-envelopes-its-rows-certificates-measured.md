---
id: a-torus-chart-window-is-widened-by-envelopes-its-rows-certificates-measured
kind: issue
title: A torus face's chart window is widened by the envelopes its rows' certificates measured, so the cover reads a certificate as data
status: closed
opened: 2026-12-03
closed: 2026-12-06
priority: P1
parent: from-computed-claims-a-zero-tangent-at-a-dual
cost: M
---



From the design fork ruled on `[ev]` PR 8100 (2026-12-03). `crates/geom-core/README.md` DL5.3 now says: "What a certificate measured is read only by certification: a construction or a decision that needs an allowance from a check takes the bound the check decides against (the band), never the number it measured." The designers found two sites that break it; this is the first, measured on PR 8089 and read again on 2026-12-03.

`crates/topo/src/cover.rs` `WindowSteps::step`: `self.envelope = self.envelope.max(cache.certificate().envelope)`. A torus face's chart window is widened by the largest envelope its stored rows' certificates hold (`PeriodicChartWindow`'s `envelope`, through `chord_slack`), in cover code reached at `T: Decide` (`face_window_steps`) and `T: geom_brep::ScalarLanes` (`face_cover_in`): construction, at bounds a dual meets.

**It stands in the way of the pcurve door.** `the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal` asks that no dual hold a pcurve certificate, so a row holds its certificate as `T::Carries<…>`, which only code bounded on a certifying trait opens. This read is the one production reader of a pcurve certificate's fields at a bare bound outside `geom-brep` (the quadrature lane's three reads of `.envelope` in `props/quad_lane.rs` are inside a lane), so the storage cannot change while it stands. That unit's first slice (the bridge, and the at-rest row door on it) left the storage as it was for this reason.

Asks (both designers): the window widens by the band the rows' check 4 decides against, which the envelope is at most by that check; the cover takes the band and reads no certificate. Before changing it: the slack is larger at every scalar, so say what moves at `f64` and `Interval` (the window's ends, and through them a cover's box and whatever prunes on it), which goldens of torus-faced bodies read it, and whether the guard at `ρ/2` (`chord_slack`'s `None`) is reached by a band where no envelope reached it. `work/embedwalk/torus-chart-window-slack-reads-arc-length-where-the-pullback-needs-the-chord.md` is the same function's last change.


## Closed by PR 8186 (2026-12-06)

The window fold takes its allowance as an argument (`cover::RowAllowance`): the cover hands the band's zero at every scalar, and only certifying code (`clearance`, its depth read included) hands what the rows measured. The cover's code names no certificate (a source row holds that). What the wider window met on the way: the axial offset door's support decision read a cover's extent as exact, re-founded on the faces' own extent in the same PR (`the-axial-doors-support-decision-reads-a-covers-extent-as-exact`, closed). Left on rows: the band a cover is handed is the rows' band by convention only; a straight chart image's span box has no tangent at a dual; the support reader's unexercised faces.
