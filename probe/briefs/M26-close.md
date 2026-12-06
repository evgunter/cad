M26, CLOSE (probe lane): the three readers in one table, the tier-off arm (addition 6), additions 1 and 4, and addition 5's missing column. MEASURED unless marked. Tree `boxfinish/probe-switch-off` at 66d0022ecc (pushed before the runs). Clean runs for the counters; the first-order columns are observe passes (nothing answers).

THE THREE READERS, per 100 reads (tour drive 1: 4,374,109 reads / editor drives: 11,410,539 / tilted cut: 1,864,531)
| | tour | editor | cut |
| 1. plain interval decides NONZERO | 56.5 | 59.9 | 56.8 |
| 1. plain interval reads IN BAND (exactly [0,0] + wider) | 22.6 + 2.4 | 27.3 + 2.8 | 33.3 + 0.55 |
| plain interval leaves UNDECIDED | 17.7 | 9.9 | 9.4 |
| … 3. the tier proves zero | 16.9 (738,606) | 9.6 (1,095,703) | 9.3 (173,828) |
| … … 2. first-order alone on those: exactly [0,0] / in band / LEFT wider than the band | 0.04 / 29.6 / 70.4 % | 10.8 / 50.8 / 38.3 % | 0.3 / 5.1 / 94.6 % |
| … the tier leaves | 0.85 (37,210) | 0.28 (32,225) | 0.04 (708) |
| … … 2. first-order on those: decides nonzero / in band / leaves | 30,162 / 0 / 7,048 | 26,806 / 125 / 5,294 (+859 declines) | 627 / 0 / 81 |
| invalid margin | 0.80 | 0.09 | 0.00 |
| … 2. first-order gives a valid deciding margin | 35,042 of 35,042 | 9,941 of 10,224 | 5 of 9 |
(The first-order row on the tier's zeros is a sample: 46,354 / 17,725 / 21,728 reads, 1 in 16 / 64 / 8, read from the expression with no value handed in; band taken as 1e-9.)

READ THIS WAY:
- The first-order reading does NOT replace the tier. Of the reads only the tier decides it leaves 70 % (tour), 38 % (editor), 95 % (cut) wider than the band. Where it leaves them: a root or norm at zero, read as the interval image of a remainder (tour 20,800 of 32,615; cut 13,896 of 20,558), plain arithmetic whose remainder does not cancel (10,780; 6,104), a free variable (1,035; 558). Predicates: `carrier_on_surface_1/2`, `carrier_matches_mapped_source`, the `pcurve_*` rows, `carrier_endpoint_*`.
- Linear against not, as far as the hook tells: coefficients AND remainder exactly zero (the form cancels exactly): 17 / 1,919 / 68 of the samples. In band with a remainder at rounding size (≤ 1e-13): 13,722 / 6,981 / 1,019. In band with a larger remainder: 0 / 2,029 / 83. I cannot say from this which of the middle group are linear identities and which are second-order ones on a small box; not built.
- The editor's higher in-band share is box width: boxes ≤ 1e-8 wide leave 0 %; 1e-8 to 1e-4, 31.7 %; 1e-4 to 1e-2, 79.6 %; wider, 51.9 %. On the tour it is 70 % at every width (6e-6 to 1e-4).
- Each reader's OWN share of 100 reads (tour / editor / cut): plain interval 81.5 / 90.0 / 90.6; tier 16.9 / 9.6 / 9.3; first-order beyond both (undecided + invalid it decides) 1.5 / 0.32 / 0.03; no reader 0.16 / 0.05 / 0.004.

ADDITION 6, THE TIER OFF (`SymbolicDials::off()` forced in `drive`, the leaf at plain `Interval`):
- Tour drive 1: certifies NOTHING (on: 0.9526 of the root, 211 leaves). All 1,023 leaves bisect on `carrier_circles_identity` until the leaf budget; each leaf makes 1,748 reads (56.2 nonzero, 43.7 in band) and meets 2 undecided, which end it.
- Tilted cut: certifies nothing at any of the four widths (on: 1 / 1 / 0.8281 / 0). All 508 leaves bisect on `carrier_endpoint_start`, 1 undecided read each.
- Two-parameter plate (0.16 drive): 31 leaves, none certifies (none on either), all on `carrier_circles_identity`. Three-parameter slab: 6 of 6 certify, 0 undecided reads, as on.
- Editor drives: 191 drives reach their end (the rest sit behind an assertion that fails first; 58 tests fail against 30). On those 191: certified volume 147.24 → 99.86; Budget 31.83 → 85.22; named flips 6.03 → 1.06. Per drive it is all or nothing: 132 unchanged (104 of them certify something), 59 lose ALL they certified, none partly, none gains.
- In the tier-off lane's 1,076 certified leaves (2,351,907 reads): nonzero 55.9, in band 44.1, undecided 178 reads (0.01 %). So where the plain interval certifies a document alone, it is one with no identity that opens with the box.

ADDITION 1, the expression's share beyond the exact zero: on main today it is 0 (nothing but the zero form answers). What it would be is the table's first-order rows: 1.5 / 0.32 / 0.03 of 100 reads (tour 65,204 reads; the form with values takes 5,316 of those).

ADDITION 4, time (an estimate; method: the `BOXFINISH_SPLIT` timers around the parts of `Sym::decide_sign`, tour drive 1, taken 11-29, with today's lean leaf times): leaf time 385 to 411 s. Inside reads about 140 s: the tier's ladder 117 s (64 µs a tier answer), the point reading 20 s, the interval's own sign test 0.2 s. Outside reads 240 to 270 s: the eager interval arithmetic and the kernel's own work, which the instrument does not separate (no f64 replay was timed; that is the missing comparison). The first-order reading when it answers: +15 s (A3) to +165 s (A1), 0.66 ms an ask.

ADDITION 5, the first-order column for the editor's measures (re-taken at the measure node, 112 leaf-measures with members): within 1 % of the member spread on 85 of 87 non-constant ones, and on the four the reported enclosure over-states it repairs all four: the two at twice the spread read exactly the spread (2.5e-10); the zero gap reported as [0, 8e-12] reads 3.8e-18 wide. Members outside: 0.

NOT TAKEN: the tier-off arm on tour drives 2 to 4; the 121 editor drives that do not end with the tier off; the band at each sampled read (1e-9 assumed, so least-band rows are over-counted as in band); frozen forms as a class.
Report files next: `probe/M26-REPORT.md` with these four parts and the tabulators, on `boxfinish/probe-side-reading` (M22's is pushed there: `probe/M22-REPORT.md`, 19810570fd).
