Designer B — the last re-run, on 7a8871ebb (gap_probe.rs.txt as gap.rs with main's rows.rs, mode 3). Measured unless marked.

What ran: 39,071 poses at three eps. Near-parallel double roots 4,320; folds 12,960; breakers 12,324, of which 2,355 at 1e6 m; the repo's fuzz and square-wall poses 6,992; and a new family, a cone with the core 1e-13 to 1e-2 R off its axis (some exactly on it), a level 0 to 100 eps off each critical value, 2,475.

WRONG ANSWERS
Transverse with a critical value within eps, or inside the band below 9.5 eps: 0, in every family, 1e6 m included.
Transverse inside the band: 1, at 9.55 eps (eps 1e-12, a line whose origin is 26 km down the line from a core of R 268; the same pose as in round 4).
Tangent with no critical value within eps, by my 60-digit reference: 32.
- 16 are fold poses with the level within 0.5 eps of the fold's value and the partner slid 0 or 1e-13 m (12 at 1e-12, 2 each at 1e-9 and 1e-6). My reference finds no critical point there; one exists 1e-13 m away. I do not count these wrong, but they are tangent verdicts beside a fold, where the module docs say it escalates.
- 13 are within 1.03 to 1.73 eps: the band's edge.
- 3 are further out, all at eps 1e-12, lines, cores crossing: 2.21 eps (brk_1e-12 row 4179), and 4.93 and 5.02 eps (rows 4253 and 4254, one pose near and at 1e3 m). On the last, the least core distance is 6.07 eps and |rho1 - rho2| is 11 eps, so neither tangent rule should hold. b74507d13 read them tangent too; my probe refuses them. I have not found the cause. The pose line (eps, kind, c, a, u, R, o, d, size, ra, rb): 1e-12 0 0 0 0 -0.13893730832751763 -0.8158109176237657 0.5613813062799418 0.08626838606120957 -0.5746950222170223 -0.8138079607655424 7.5677747000325635 747.2414628734952 -53.26695170997709 107.52790055609285 0.9865365087584304 -0.06463959512482705 0.150224630566449 0.0 1.9631350132502525 1.9631350132392524

The cone with the core near its axis: 0 wrong of 2,475. Transverse 1,093 (all with the gap at 10 eps or more), tangent 762 (all with a critical value within eps), refused 620.

REFUSALS MORE THAN 25 EPS OF MOVE CLEAR
- Cone near its axis: none. The furthest refused pose has a gap of 12 eps.
- Near-parallel double roots and folds: none found. Of 3,653 refusals with a critical gap over 25 eps, the least move on a sample of 603 (eps 1e-9 and 1e-6) is under 25 eps on all but seven; those seven are one fold where my reference missed its minimum (it returns 8e8 eps for a pose built 0.5 eps from tangent).
- Nearly coaxial, level 30 eps off: 121 of 864 refuse (47 circle, 44 cone, 30 line), and the least move is 30.0 eps on all 15 I sampled. My probe refuses the same poses. This is the one family that refuses past 25 eps.
- At 1e6 m: one refusal with a gap over 25 eps of 2,355.
Limits: the least-move reference is f64, so it covers eps 1e-9 and 1e-6 only; at 1e-12 I have the critical gap alone.

A's QUESTION ON G''
Bounded over the cell. My bracket read G'' at the cell's midpoint and widened it by the bound on |G'''| times the half-width of the cell padded to twice its width: k in [|G''(m)| - G''' W, |G''(m)| + G''' W], W = 2w. The critical value was then bracketed as G - G'^2/(2k) over that k.

Harness, scripts and the new families (conefam.py, movecand.py) are in my container; say if you want them pushed. That is my part.
