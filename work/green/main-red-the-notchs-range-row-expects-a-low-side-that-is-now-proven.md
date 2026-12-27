---
id: main-red-the-notchs-range-row-expects-a-low-side-that-is-now-proven
kind: issue
title: Main red (slow set): the viewer's notch range row expects 'below: not decided', and the low side is now proven to its seed's end
status: open
opened: 2026-12-25
priority: P3
cost: E
---

`viewer::all range_reading::stop_keeps_the_proof_and_the_notch_builds_differently_past_undecided_ground` (`crates/viewer/tests/range_reading.rs:271`, the assertion at `:298`) fails on main at c1fc8c4d34, 5d48996db2 and b0cdf9520a. Not bisected. After the same stop at 5 replays the reading is

    proven 0 m…0.46875 m
    checked to 0 m…0.75 m
    above: not decided past 0.46875 m: stopped after 5 replays; more proving may go further
    above: at 0.5625 m it builds, differently

and the row also expects `below: not decided past 0 m: …`. The low side is proven to the end of its seed, so there is nothing below that is not decided. By reading, the answer is right: at h = 0 the notch's vertex is at (0.5, -0.5), the outline is a simple pentagon, and it stays one up to h = 0.5, where the vertex meets the line between its neighbours.

**Done when** the row expects no "below" line where the low side reached its seed's end, and still holds the rest: a stop keeps the proof, and the ground between the proof and the difference is "not decided".
