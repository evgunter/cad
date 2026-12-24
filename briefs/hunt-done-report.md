HUNT DONE b54a84d948
PR 10484 does not cure the off-centre rod. The 8 s are `Regions::side` and nothing else: 8 asks a head, about 0.49 s each, two heads to a rest.

1. ONE DEAREST HEAD (20 mm union, Rest 13v1's from its start, spline against a Torus of 4 edges), my tree with 10430's budget, without 10484: 3.957 s.
reader                          | times | seconds
side (`Regions::side`)          | 8     | 3.929
`off_boundary`                  | 2     | 0.027
foot (`guessed`)                | 31    | 0.000
`piece_within`                  | 1     | 0.000
path (`path_on_face`)           | 0     | 0
The head takes one piece, uncut, and ends on Leave. About half of the time is in `course` (30 s of 61 s over the body), the rest in `head_to`.
Over the whole body: 48 heads, 61.2 s of a 70.2 s ask. 16 heads are over 1 s, and side is 60.98 s in 288 asks.

2. WITH 10484's two files (commit 21a729527b): the same head 3.963 s, side again 8 asks. Side asks fall from 288 to 160 over the body, but none of them in those 16 heads: 59.6 s, ask 68.8 s.
body                       | 10430 alone | 10430 + 10484       | off
iodonutz-across-off+ 20 mm | 73 - 77     | 69.7                | 9.5
iodonutz-across-off& 20 mm | 96          | 90.5                | 16.4
iodonutz-across-off+ 2 m   | over 200    | 225.4, Embedded     | 18.6
At 2 m: 16 heads of 8 asks, 197 s, so 1.5 s an ask.
For contrast, the CENTRED rod, `iodonutz-across+` at 20 mm, same tree: 9.3 s, 32 heads that ask a side, 2 asks each, 0.56 s in all, so about 0.01 s an ask.
So two things go wrong off centre: an ask is some 50 times dearer, and there are 8 for 2. From the code, not traced: the first answer is Undecided, and `off_face`'s loop steps on along the edge, doubling, until one is decided. Two readings of 4 asks each would make the 8. If so, `course` and `head_to` ask the same places twice. Why one ask takes 0.5 s I have not looked at.

THE SWEEP, on the mended splines (ae71fc360e), at 20 mm, 2 mm and 1 m; three poses a size, mostly off the origin. Table of all 186 families: `review-probes/hunt-table.md`.
- 1706 poses asked on and off: 0 refused only with the ask. 67 are refused or capped with it off too, so those say nothing about the ask.
- Donuts parted at the equators, at 2 m: 90 more poses, 0 refused only with the ask, 22 refused off too.
- Dearest, on against off, all at 1 m: cross0.35& 72/38, donutz-across& 54/25, donutz-shadow-wide& 52/26, two-crossholes 52/20, donutz-shadow-wide+ 43/19, cross0.2& 47/26, donutz-shadow- 42/20, hollow-crosshole 36/13, donutz-across- 34/14. These nine are over your 20 s, none over 3 times. Over ten times: three small bent tubes at 2 mm, 0.1 s to about 1.1 s.

THE CLASSES
- 2, a rod's cross hole: comes with distance from the origin; mended by 55dcada0c74. The RunFloor refusals (rod through a cone, ball on a donut) went with it.
- 1, a rod across a donut parted into inner and outer halves: 12 of 12 capped before the mend. Centred: Embedded after it, but several still over your bar (at 2 m, before 10430: 0.7 m union 38 to 52 against 17 to 20, cut 74 to 91 against 24 to 34). Off centre: the open one above.
- 3, the hinged loft: I did not ask it.

NOT ASKED OR NOT ANSWERED
- The inner/outer donut beyond what is above: its & at 2 m whole, its shadow, offline, inner, outer and equator rods, and all of it at 20 mm but the two off-centre bodies and one centred. Stopped as you asked.
- The 186 families on 10430 or 10484: the sweep was before them.
- Did not build: a rod through a cone's side parallel to its axis, a cross hole in a loft, a three-section loft (square, circle, square), a domed box shelled, a half-turn cone at 2 mm. So lofts with holes are not covered.
- Left out after refusing or capping both ways at 20 mm by the origin: 17 families, among them a sphere on a rod's side (&), a slanted cut of a loft, some donut and box cuts.
- No loft that closes to a point (only to a 1 % square), and no keyway with a round end.
- Refused with or without the ask, one class: `Uncertified`, arm Departure, mostly at 2 mm, square to the axes: pipes, cross holes, donuts. I have filed no tracker row for it.
- I ran no tests. The tree is scratch: cherry-picks, probe logs in `topo`, 10430's and 10484's test rows not adapted. Nothing of it should be merged.
