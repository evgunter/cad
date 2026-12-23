---
id: a-conic-trim-in-the-bands-gap-costs-two-milliseconds-to-read
kind: issue
title: A conic trim that stands in the band's gap of its face costs two milliseconds to read, a hundred times one within it
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Found by the review of PR 9890 (`placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe`) and measured by its fix pass.

Where an edge is not its certificate's support (a moved body), `EdgeErrors::derived` (`crates/topo/src/cell_region.rs`) takes the within-band reader's answer of the edge and the face. A conic within the band is answered by a closed form in 5 to 15 µs. In the band's gap (`ε` to `Kε` off) the closed form and the measured miss (`first_miss`, `crates/geom-brep/src/within_band.rs`) both hand on, and the enclosure is read (`limb2_offset_sup`, `crates/geom-brep/src/pcurve_cache.rs`): 1.9 to 2.5 ms the first time, 32 to 54 µs again while limb 2's memos hold it (opt level 1, one shared box; the table is in that row). Which of the enclosure's steps the time goes to is not measured.

**What it comes to.** Per edge and face, so a body with 200 conic edges all in the gap would pay about a second (400 readings; computed, not run). Measured: a drum of two circles moved `3e16 ε` out, 2.6 to 4.6 ms for the one of its four readings that lands in the gap, against 0.2 ms for all four in place. At ε 1e-9 that is thirty million units out, where the coordinates' rounding is as wide as ε. The answer is the same as if nothing had been read: the stop is decided at the band.

**One way to mend it.** This reading wants only *within* or not, so a closed form that has read the conic past the band's zero could end it before the enclosure. The reader is also the edge certificate's and the pose's, whose refusals come from the enclosure, so that would be an answer of its own, not a change to theirs.
