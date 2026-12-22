---
id: two-roots-apart-is-read-from-their-stored-places-at-the-doors-other-than-the-composite
kind: issue
title: Two roots apart or one is read from their stored places at the span reading's chord and the doors other than the ring composite
status: open
opened: 2026-12-14
priority: P2
refs: [9181]
---


Filed by the SCALAR orchestrator from `[ev]` PR 9181's ruling (2026-12-14).

DL5.2 now asks whether two roots are apart in a form the crossings' sines do not enter: today, whether the curve between the two stays within the band. Where it does, the two are one meeting, a touch.

**The ring composite already reads it.** Its walk emits a crossing only on a monotone piece whose ends read past the band on opposite sides. So between any two emitted crossings there is a place that reads past the band. The designers checked this against `walk.rs`.

**What is not checked:**
- **`curve_face::cross`'s span reading.** It decides meetings "apart by their chord" (`crates/geom-brep/src/curve_face/cross.rs:3`, `:1088`), which reads the stored places.
- **The other root-placing doors.** The conic's bisected root (`half_angle::Bisected`), the line × spline chart cell (`curve_face::line_patch`) and `spline_face::settle` may compare places. The conics' closed forms have `pose.rs`'s `Touch`.

**Owed.**
- For each door, either show that it already reads the run between two roots against the band, or re-pose its "apart" to do so.
- This is one of the three re-posings that `the-composites-root-pose-and-stretch-are-an-interim-the-9181-ruling-retires` waits on.
