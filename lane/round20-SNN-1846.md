corner-readings, round 20: runs S, N and N′. Probe state pushed: oneround/corner-readings-probe-r14 @ f868a1c5a. Nothing running.

READ-ONLY CHECK FIRST: the torus 3v5's window (π, 3π) does NOT come from full_turn(). The Torus arm builds it with within_turn(chart u) (and v likewise, (π/2, 5π/2)). In N's runs the narrowing logged it as "kept", while the cone's full_turn() windows were seam-started. So the narrowing does separate the two bodies. Items (3) and (4) went in my 17:4x message.

(S) encl + SLACK2 + SHEETFIX: main's outward whole-turn windows, no INNER, no SEAMSTART. Full list, 600 s cap per test, 1200 s for pencil.
- cone top: 28 of 30 REFUSE, all Uncertified at the Departure arm. That is B's prediction exactly.
  - The 2 that hold are both mirrored: "45° cone, cone ∪ box, mirrored" and "45° cone, cone ∖ box, mirrored".
  - Refusals by pose: 6 as built, 6 turned, 6 a hundred units off, 6 off the dyadic grid, 4 mirrored.
  - e.g. "45° cone, cone ∪ box, as built": 4v5×10v1, Edge 7v1, Departure.
- mirrored vertex at f64: PASS 122; at Interval: PASS 139
- two-poles face: PASS, under the old pin and the restated one (main's windows are ≥ a turn wide)
- ball guards: base-cut rim PASS 139; lune's cavity sphere PASS 297; cut-cone wall PASS 87
- base tipped PASS 79; cone cut out (placements) PASS 87; cone cut out (line corner) PASS 396
- cone wedge PASS 39; rod PASS 101; nodes PASS 519; notched rod PASS 42; torus caps PASS 1
- pencil PASS 543 (under the 1200 s cap); pole-cornered PASS 1; three-arc PASS 35; torus cut off its axis PASS 20
- lune's hollow PASS 481; wedge–collar PASS 44; collar bore PASS 1
- rows 2 and 3: GREEN (f64 lunes; half-turn lune at f64 and Interval)
- revolved-ball pin's old half-turn clause: RED, the known pre-existing clause; rows 2 and 3 replace it.
=> S holds everything except the cone top (28/30) and that old clause.

(N) B's narrowed seam start: INNER on; seam start + SEAM3 only where the window is full_turn(); any other turn window kept with its own start (inner end only).
- From my previous message: mirrored vertex at f64 PASS 119, at Interval PASS 141; cone top 30/30 PASS 38; nodes PASS 478; rows 2 and 3 GREEN.
- Added now:
  - pencil PASS 563 (1200 s cap).
  - two-poles face RED, restated pin included. Its width is exactly 6.283185307179585, one ulp under the turn's enclosure: INNER's one-ulp-short window, as reported.
- Where it fired: only the cone top, on u — 4v5 in the cone ∪ box and cone ∖ box legs (20 windows) and 6v3 in box ∪ cone (10). It kept 3v5 in both vertex legs (u and v). It fired on nothing in nodes or the lune rows.

(N′) A's key (CR_SEAMA): main's start and INNER's end, unless a line of the face on that axis holds a window end; then the window starts at that line's near bound and ends at its copy's near bound one turn on.
- mirrored vertex at f64 PASS 124, at Interval PASS 138; nodes PASS 484; rows 2 and 3 GREEN.
- cone top RED: the same 4 mirrored legs refuse, Departure (45° box ∪ cone; 80° cone ∪ box, box ∪ cone, cone ∖ box).
- two-poles face RED (INNER).
- Where it fired: 4v5 (16 windows) and 6v3 (8), u axis, on the line [−8.881784197001252e-16, 0], which holds window start 0 in the non-mirrored legs. It did NOT fire on the mirrored cone, nor on 3v5 (no line at (π, 3π)'s ends), nor on the two-poles face.
- Diff on the mirrored leg (80° cone ∪ box, mirrored), the cone 4v5's lines on u against its window (0, 6.283185307179586):
  - seam 2v3 at ±π (used twice);
  - 9v1 at −π;
  - 7v1 at 5.636750021663334e-17, an exact point a hair above 0.
  - No line holds 0 or the inner end, so A's key does not fire.
  - A's expected seam at −1.96e-17 holding 0 is not what this build stores. The mirrored cone's near-0 line is 7v1 at +5.64e-17, exact.
- So on these legs the two keys are NOT the same rule: B's fires on all 30 cone windows (every full_turn()), A's only where a line holds 0. A's misses exactly the 4 mirrored legs the seam start was built for.

Summary of candidates:
- N: holds every leg run, except the two-poles face, which is INNER's one-ulp-short window.
- S: holds every leg except the cone top's 28 legs.
- N′: fails the 4 mirrored cone legs.
- Neither N nor S holds everything. I have not run N's full list (shard 4, ball guards, the rest); say if N is the candidate.
