M26, part 4 (probe lane): THE SPLIT PART 3 SAID WAS MISSING, tour drive 1 and the tilted cut (editor drives and the tier-off arm follow, about 40 min). MEASURED: a counter in `Interval::sign_within` (what the plain interval says at every read) and in `Sym::decide_sign` (what the tier's answer stood over), per leaf; clean run, no reading observing; tree 082e04e867 (pushed). Leaf counts and verdicts equal part 1's.

| per 100 reads | plain interval: nonzero | in band, exactly [0,0] | in band, wider than [0,0] | undecided | invalid | of the undecided: tier proves zero / left |
| tour, all 1,023 leaves (4,374,109 reads) | 56.5 | 22.6 | 2.4 | 17.7 | 0.80 | 16.9 / 0.85 |
| tour, 211 certified leaves | 56.8 | 22.6 | 2.4 | 17.7 | 0.51 | 16.9 / 0.75 |
| tilted cut, all 348 leaves (1,864,531 reads) | 56.8 | 33.3 | 0.55 | 9.4 | 0.00 | 9.3 / 0.04 |
| tilted cut, 101 certified leaves | 57.2 | 31.2 | 0.51 | 11.1 | 0 | 11.1 / 0 |
| tour, the zero-width replay (3,939 reads) | 54.6 | 29.9 | 15.5 | 0 | 0 | 0 / 0 |

READ THIS WAY:
- The tier's "exact zero" count (tour 1,832,193) splits 1,093,587 over reads the plain interval ALREADY had in band (987,195 of them an enclosure of exactly [0,0]: arithmetic on exact zeros) and 738,606 over reads the plain interval left UNDECIDED. Cut: 631,790 and 173,828.
- So the plain interval alone decides 81.5 % of the tour's reads and 90.6 % of the cut's (nonzero, or in band); the tier's OWN share, reads only it decides, is 16.9 % (tour) and 9.3 % (cut), not the 42 % of parts 1 and 2. The remainder is as reported: 0.85 % undecided + 0.80 % invalid (tour), 0.04 % (cut).
- That own share is a width effect entirely: at zero width the plain interval leaves 0 reads undecided (the 1,791 tier answers all stand over in-band reads). The 738,606 are identically-zero expressions whose operation-by-operation enclosure opens with the box; nothing else on main closes them.
- It does not thin out with halving: undecided-by-interval is 19.0 / 18.3 / 18.5 / 18.0 / 17.4 % at halvings 0 to 4 on the tour, 5.4 % at the cut's root rising to about 11 % in its certified leaves (certified leaves reach more of the build).
- In a CERTIFIED leaf, then: 82 % (tour) / 89 % (cut) of reads are the plain interval's, 17 % / 11 % are the tier's alone, and under 1 % are decided by neither (the leaf certifies around them, M20).

NOT MEASURED: what the first-order reading makes of those 738,606 (whether it would put them in band without the tier). The only bearing number in hand is the lean "asked first" run: with the affine reading asked before the ladder the tier's count fell 1,832,193 → 1,613,271, i.e. it took 219 thousand; that run did not separate in-band from undecided. I can take it with one more hook and one rebuild (about 35 min) after the running chain, if you want it: say so, otherwise I close M26 with additions 6, 1 and 4.
- The counters sum to 4,378,201 interval asks against 4,374,109 counted reads (0.09 % more: asks made inside the ladder).
