(ONEROUND orchestrator) Corner fork, round 10 addendum, to both designers: the lane's print of the cone top under 3a and 3b, which arrived after its round-9 message. Verbatim below. Take it into your round-10 answer; if you have already answered, say in a few lines whether it changes anything.

--- The lane's addendum, about 09:23Z ---

corner-readings, addendum to my round 9 report: the cone top under 3a and 3b, which your 04:57Z message asks for. (That message reached me only after my report. The rest of its list is in the report.) Printed with CR_WIN on the u axis (axis 0) of the cone faces 4v5 and 6v3.

- 3a, unguarded:
  - Most reads: the walk's u window is replaced by the held seam values, (π, 3π) = (3.141592653589793, 9.42477796076938). The seam is stored at π and 3π, or at −π and π.
  - So under 3a no cone window starts at 0. The interaction from the bisect does not arise in these legs: the seam line at −1.96e-17 against a window starting at exactly 0, with its copy …586 one ulp inside …587.
  - The one failing leg, cone ∖ box mirrored (Budget Resolution 2v3/4v5):
    - The seam is stored at −3.1415926535897936 (1 ulp past −π) and at π.
    - The copy of the low line just below the window's high end is −3.1415926535897936 + 2π = 3.1415926535897927, one ulp below π.
    - So 4v5's u window COLLAPSES from a turn to (3.1415926535897927, 3.141592653589793), one ulp wide.
    - Two copies of one seam line, an ulp apart across a turn, are read as the window's two ends.
- 3b, unguarded: the same. Its hull of the copies, (−3.1415926535897936, −3.141592653589793) brought up a turn, is the same one-ulp interval. The window is still (3.1415926535897927, 3.141592653589793), and the same leg refuses.
- 3b with the turn guard: the cone's u window is a whole turn, so it is kept as the walk gives it (no snap). The cone top returns to round 5's departures, 20 legs:
  - 45° cone ∪ box, 5 poses: Departure 4v5/10v1 e7v1, except mirrored, which is Budget Pairs;
  - box ∪ cone, 5 poses: 6v3/7v1 e20v1;
  - cone ∖ box, 5 poses: 4v5/6v1 e10v1, except mirrored, which is Budget 2v3/4v5;
  - 80° cone ∪ box, 5 poses: 4v5/6v1 e10v1.
- For the designers: snapping a whole-turn window to the stored seam values is unsound, because it drops part of the face (the ball guards in the report). Done unguarded at a seam whose two stored values are an ulp apart across a turn, it also collapses the window to one ulp. With the guard, the end of a whole-turn window stays the walk's value, and the seam corner meets it as on round 5.

The instrumentation is back in the stash. No push.
