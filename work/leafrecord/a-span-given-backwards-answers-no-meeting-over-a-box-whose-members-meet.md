---
id: a-span-given-backwards-answers-no-meeting-over-a-box-whose-members-meet
kind: issue
title: A span given backwards answers no meeting over a box whose members all meet, and nothing refuses it
status: open
opened: 2026-12-27
priority: P2
cost: E
---

**Found** by the review of PR 11908, whose draw gave some spans with their parameters falling. Main does the same.

**The premise is kept nowhere.** A span's parameters rise: `Span::run_back` says so and rests on it
(`crates/geom-brep/src/curve_pair/span.rs`). `Span::new` takes any two, and neither says nor asks it. With
a falling span `meet` can answer `Ok` with no point and nothing open over a box, where every member crosses.

**A pose**, ε = 1e-9, all in `z = 0` with axis `(0, 0, 1)`, `x` and `y` each over [-1, 1]:

- an ellipse held at its centre `(5e-10·y, 1.3743780718580902 + 1e-9·x, 0)`, `semi_u` 1.3743780716631548, `semi_v`
  0.9161531777587127, `u_ref` `(0, -1, 0)`, span `(6.162143729018408e-5, -4.020418919394385e-5)`;
- a circle about `(-0.0009449923270806435, 1.8695852207710197, 0)`, radius 1.8695854595968384, `u_ref`
  `(0.0005054555394779461, -0.9999998722573407, 0)`, span ±0.213951171874356.

`meet(circle, ellipse)` answers no meeting over the box, and one crossing at each of nine members, which 40-digit
arithmetic confirms. With the same span rising the box refuses (`EdgePairPose::CoplanarSubSide` in band). Four of five such
boxes in 17,731 drawn pairs had a falling span. In the fifth the box is right, and two members refuse.

**No document is known to meet it.** The box's record is not its member's, so a drive refuses the leaf. The
callers that make their own two parameters were read (`topo`, main at df451704e1a), and none that was followed can hand it a
falling span:

- an edge's own parameters or a part of them, which the certificate refuses where they run backwards: `boolean/reduce.rs`,
  `boolean/factored_crossing.rs`, `boolean/slit.rs`, `split.rs`, `splitting/classify.rs`, `census/curved.rs`,
  `touch_arc.rs`, `loop_crossing.rs`;
- two put in order first: `boolean/face_reading.rs` (`ascending`, `Stored::part_about`), `spline_crosses` in
  `boolean/slit.rs`, `stretch_between` in `shell.rs`;
- a length from 0, or from the start: `boolean/trace.rs`, `spline_crossings` in `ring_path.rs`, `offset_derive.rs`.

Not traced: the `overlap` that `line_runs.rs` is handed by `rest_line_in_both_faces` in `touch_at_rest.rs`, and the
span that `runs_in_curved_face` in `census.rs` is.

**Closes when** `Span::new` holds its premise, by its type or by a refusal, and its callers are read against it.
