---
id: main-red-a-drawn-meeting-is-placed-over-the-least-eps-off-its-root
kind: issue
title: main red (a random draw): a found meeting of a line and a spline is placed over the least eps from its root
status: open
opened: 2026-12-29
---

`geom-brep curve_pair::answered_rows::a_found_meeting_answers_for_its_own_stretch_alone`
(`crates/geom-brep/src/curve_pair/answered_rows.rs:324`) draws its pairs at
random. At the least ε, 1.37e-12, seed `0x42fe4e67593e2244` fails it on clean
main `b472db9be35` (hosted, run 52426359867, the seed pinned in the row):

    Twice 8, turned false: Some("a crossing at 0.049533782889400794, 0.7499999766864672 is 1.476581942027865e-9 from its root")

So `meet` answers with a crossing 1.48e-9 along from the root, a thousand times
that ε. Most draws pass. Whether the row's bound or the reader's place is
wrong has not been looked at.

    CAD_FUZZ_SEED=0x42fe4e67593e2244 CAD_TOLERANCE_EPS=1.37e-12 cargo test -p geom-brep --lib a_found_meeting_answers_for_its_own_stretch_alone
