# M26 — of all reads over a leaf, who decides

Tree: `boxfinish/probe-switch-off`, commits 8f0fcc4eac to 66d0022ecc, each pushed before its run; main's
reading, nothing answering. Populations: the tour's first drive, `editor-core`'s drives, `m19_tilted_cut`,
the two-parameter plate and the three-parameter slab. A "read" is one `Sym<Interval>` sign decision.
**Measured** unless marked. The notes are as sent, in order; **read §5 first**: it is the one table, and it
corrects §1 and §2.

## 0. Corrections to earlier parts

- §1 and §2 report the tier's "exact zero" count (`SymCounts::symbolic`) as if it were reads the plain
  interval could not decide. It is not: the tier is asked on every read the value did not decide nonzero,
  and on most of them the plain interval already sat in band. §4 splits it; the tier's own share is
  16.9 % (tour), 9.6 % (editor), 9.3 % (cut) of reads, not about 42 %.
- §2's editor row is the observe pass (305 drives reach a leaf under the probe's environment); §4 and §5
  are clean runs (310 drives), so their totals differ slightly.
- The band is taken as 1e-9 when classing the first-order reading of the tier's zeros (§5); reads on a
  least-band row are over-counted as in band.

Switches: `BOXFINISH_M26=<n>` (sample of value-decided reads, `DEF4` lines), `BOXFINISH_M26Z=<n>` (sample
of tier-only zeros, `TZ4` lines), `BOXFINISH_M26_TIEROFF=1` (the drive with the tier off); the per-leaf
`SPLIT` line is written whenever `BOXFINISH_M20` is set. Tabulators: `probe/m26/`.

## 1. Part 1: the tour, from logs

*(as sent 2026-12-06 00:24 UTC)*

M26, part 1 (probe lane): OF ALL READS OVER A LEAF, WHO DECIDES. The tour's first drive, FROM LOGS (no new run): the 11-29 / 12-05 observe passes on `boxfinish/probe-switch-off`, main's reading, nothing acting. "Read" = one `Sym<Interval>` sign decision (`Decide::sign_within`: every `decide` / check / validity ask the leaf makes at the box scalar). MEASURED unless marked; join by leaf box, 0 lines unmatched.

| | leaves | reads | value's interval alone | tier: exact zero | undecided | invalid margin |
|---|---|---|---|---|---|---|
| all leaves | 1,023 | 4,374,109 | 2,469,643 (56.5 %) | 1,832,193 (41.9 %) | 37,229 (0.85 %) | 35,044 (0.80 %) |
| certified leaves | 211 | 899,721 | 510,446 (56.7 %) | 377,901 (42.0 %) | 6,785 (0.75 %) | 4,589 (0.51 %) |
| leaves that split | 812 | 3,474,388 | 1,959,197 (56.4 %) | 1,454,292 (41.9 %) | 30,444 (0.88 %) | 30,455 (0.88 %) |

By the leaf's widest side against the root's (halvings 0 / 1 / 2 / 3 / 4; 5 / 22 / 82 / 350 / 564 leaves):
- value's interval alone: 53.6 / 57.3 / 55.3 / 55.4 / 57.3 %. Tier zero: 44.0 / 39.5 / 43.4 / 41.3 / 42.1 %.
- undecided: 1.41 / 2.45 / 1.01 / 1.39 / 0.42 %. Invalid: 0.97 / 0.82 / 0.24 / 1.84 / 0.22 %.

READ THIS WAY: per leaf about 4,276 reads; the operation-by-operation interval decides 2,414 of them alone; the symbolic tier answers 1,791 as an exact zero (the SAME 1,791 on every leaf: they are the identities of the build, independent of width); 36 are left undecided and 34 have an invalid margin. The shares barely move with width, in certified leaves or in split ones.

THE 1.65 % THE TWO LEAVE (72,273 reads):
- Undecided 37,229: the first-order reading decides 30,181. By sampled members (13 per ask): a TRUE crossing (both signs occur) 703; one sign or within the band at every member, i.e. lost dependence, 23,374; no member value to sample (a Hull on the path) 13,152.
- Invalid 35,044: the first-order reading gives a valid deciding margin on all 35,044. So of the 72,273, the expression read to first order decides 65,225 (90 %); what it leaves is the 812 `assert_bound` crossings (703 of them true at the sampled members, the rest crossing between samples), 3,048 `curve_pair_span_end_side` and 3,188 `period_near_mark` (both through a Hull).
- In CERTIFIED leaves: 6,785 undecided (0 true crossings among them, as it must be) and 4,589 invalid; those leaves certify today because the callers of those reads take a path that does not need them (M20).

WHAT THE INSTRUMENT CANNOT TELL APART: within "tier: exact zero", the plain zero form from a registered identity or the retry ladder (one count, `SymCounts::symbolic`); within "value's interval alone", reads whose value has a usable expression from those that do not (addition 3: needs a walk of the node at each decided read, not in the logs); the witness's f64 reads and the zero-width control (not in these logs).

NOT IN THIS MESSAGE, coming after the running chain with one probe edit and one pass: the editor's drives, the tilted cut and the plates in the same split; the zero-width control against f64; additions 5 (a reported measure's enclosure against its members' spread) and 3 first, then 1, 2 for the other populations, 4 (time) and 6 (the tier off). For addition 4, from the 11-29 split on this drive (measured then): of 380 to 502 leaf-seconds, 140 s were inside the reads (the tier 117 s of that, the point reading 20 s, the value's own sign test 0.2 s) and the rest, about 240 to 360 s, outside them, which is the eager arithmetic and the kernel's own work together; the instrument does not separate those two.

## 2. Part 2: the editor drives, the cut, the plates; the zero-width control

*(as sent 2026-12-06 02:48 UTC)*

M26, part 2 (probe lane): THE PLAIN SPLIT for the editor's drives, the tilted cut and the plates. One observe pass on `boxfinish/probe-switch-off` at 4070294b4c (pushed), main's reading, nothing acting. "Read" as in part 1 (one `Sym<Interval>` sign decision). MEASURED: counts per leaf are the driver's own `SymCounts` written on each leaf's note, joined to the ask log by leaf label.

| population | leaves | reads | value's interval alone | tier: exact zero | undecided | invalid margin |
|---|---|---|---|---|---|---|
| editor drives, all (305 drives) | 32,885 | 11,384,142 | 6,855,895 (60.2 %) | 4,485,798 (39.4 %) | 32,225 (0.28 %) | 10,224 (0.09 %) |
| editor drives, certified leaves | 751 | 2,532,104 | 56.0 % | 43.7 % | 6,326 (0.25 %) | 172 (0.01 %) |
| editor drives, leaves not certified | 32,134 | 8,852,038 | 61.4 % | 38.2 % | 25,899 (0.29 %) | 10,052 (0.11 %) |
| tilted cut, all (4 widths) | 348 | 1,864,531 | 56.8 % | 43.2 % | 708 (0.04 %) | 9 |
| tilted cut, certified leaves | 101 | 628,018 | 57.2 % | 42.8 % | 0 | 0 |
| two-parameter plate, the 0.16 drive | 31 (none certifies) | 93,110 | 57.5 % | 42.1 % | 280 (0.30 %) | 142 (0.15 %) |
| `m10_3_driver_interval`, all 77 drives (the plate's file) | 18,749 | 2,267,968 | 69.1 % | 30.7 % | 2,670 (0.12 %) | 326 (0.01 %) |
| the same, certified leaves | 225 | 429,912 | 55.6 % | 44.3 % | 596 (0.14 %) | 23 |
| three-parameter slab (`m10_4_r2_probes_interval`, 6 drives) | 6 (all certify at the root) | 10,563 | 55.2 % | 44.8 % | 0 | 0 |

By halvings of the widest side against the root (editor drives): 0: 58.3 / 41.2 / 0.37 / 0.17 %; 1: 56.6 / 41.0 / 1.68 / 0.77; 2: 55.8 / 43.4 / 0.65 / 0.09; 3 to 10: 56.1–56.7 / 43.2–43.8 / 0.06–0.16 / ~0; 11 to 18: value 58.7 rising to 79.0, zero 41.2 falling to 21.0; 19 to 50: 55.3 / 44.6 / 0.05 / 0. The 11-to-18 band is 27,834 leaves of 70 to 440 reads each (a full leaf has ~2,800): leaves that stop at an early node, before the identities of the later build are asked; it is a count effect, not width.
Tilted cut by halvings 0 to 6: value 55.8–57.0 %, zero 43.0–44.2 %, undecided 0.65 → 0.15 → 0.03 %.

WHAT THE TWO LEAVE, and the first-order reading on it:
- Editor drives: undecided 32,225, first-order decides 26,164; by 13 sampled members: true crossing (both signs) 1,615, one sign at every member 21,778, no member value (a Hull on the path) 8,832. Invalid 10,224, first-order gives a valid deciding margin on 9,941.
- In CERTIFIED editor leaves: 6,326 undecided, of which 114 are TRUE crossings at the sampled members (the leaf certifies because the read is behind an unlogged door or its caller does not need it: M20); first-order decides 6,008.
- Cut: undecided 708 (first-order 627; crossing 9, one sign 699); invalid 9 (5).
- Two-parameter plate (0.16 drive): undecided 280, first-order decides only 64; true crossings 81. Invalid 142, first-order 58.

ZERO-WIDTH CONTROL (the leaf lane once per drive over the box collapsed to the nominal):
- Editor: 307 replays, 860,336 reads; value's interval alone 57.4 %, tier zero 42.6 %. Verdict: CERTIFIED 304, BISECT 3. The 3 are loft drives (`an_arc_loft_refuses_the_root_under_a_box_elsewhere`, and both drives of `a_deciding_node_that_reads_nothing_refuses_naming_it...`): the skin refuses a weight that is "an enclosure wider than a point" at zero width; a refusal of the construction, not an undecided read.
- Cut 4 of 4 certified (57.2 / 42.8 %); plate 1 of 1; slab 6 of 6.
- So at zero width the tier's zeros are still 43 % of reads: the plain interval does not decide them at a point either (0 against a band); `f64` decides them only as in-band Zero.
- READ, not counted: a certified zero-width replay holds no logged undecided read by construction (304 of 307, and every other population); the unlogged ones at zero width are M20's (F41, F31's period on tour drive 4).

WHAT THE INSTRUMENT CANNOT TELL APART / DID NOT TAKE:
- Exact zero by the plain form vs a registered identity vs the retry ladder: one counter.
- The count of undecided reads AT zero width: the ask log writes only when a bracket moves. The witness's `f64` reads: `f64` is not counted by the tier, so "reads f64 decides that the interval loses" is the verdict comparison above, not a per-read count.
- Editor drives are the 305 that reach a leaf under the probe's environment (30 tests fail there in every run).

Next message (tour pass running, about 20 min): additions 3 (what the value decides that the expression could not: sampled, first numbers say almost nothing) and 5 (reported measures against member spread), then 1, 2, 4, 6.

## 3. Part 3: what the value decides that the expression could not; reported measures

*(as sent 2026-12-06 03:01 UTC)*

M26, part 3 (probe lane): additions 3 and 5, MEASURED on the same pass; plus ONE CORRECTION to parts 1 and 2 and what is running.

CORRECTION (read from the code, count running now): the "tier: exact zero" column is `SymCounts::symbolic`, which `Sym::decide_sign` bumps whenever the tier answers; and the tier is asked on every read the value did not decide NONZERO, including reads where the plain interval already sat inside the band (`Interval::sign_within` returns Zero for an enclosure within ±band.zero). So the 42 % is not "reads the interval could not decide": some share of it the interval alone reads as in-band Zero, and the rest it leaves undecided. Parts 1 and 2 cannot split that. I have added a counter (pushed, 082e04e867) that records per leaf what the plain interval said at each read (nonzero / in-band zero / exact [0,0] / undecided / invalid) and what the tier answered over; it is running with addition 6. That split is the number the owner's question turns on; treat the 42 % as an upper bound on the tier's own share until it lands.

ADDITION 3, what the value decides that the expression could not have. A sample of the reads the value decides nonzero (tour 1 in 64, editor drives 1 in 256, cut 1 in 16), each re-read from the expression alone by the first-order (affine) reading with no enclosure handed in:

| population | sampled | expression alone decides | does not | path through a Hull | through an opaque atom |
|---|---|---|---|---|---|
| tour drive 1 | 38,587 | 38,587 (100 %) | 0 | 344 (0.9 %) | 0 |
| editor drives | 26,580 | 26,563 (99.94 %) | 17 | 118 (0.4 %) | 18 (0.07 %) |
| tilted cut | 66,137 | 66,107 (99.95 %) | 30 | 0 | 0 |

- "Does not" is in every case an opaque atom with no recorded value. At a Hull or an opaque atom the first-order reading itself takes the node's stored interval, so those rows ARE the value channel's irreplaceable share among decided reads: about 0.9 % (tour), 0.5 % (editor), 0.05 % (cut).
- The rest of the path mix: plain arithmetic 46 % / 73 % / 68 %; a non-smooth step (sqrt, abs, atan2: the reading falls back to the operation's interval image of its child's first-order range) 45 % / 25 % / 32 %; a select atom 7.6 % / 1.4 % / 0.
- Not told apart: frozen forms and iteration results have no flag of their own; they show as opaque atoms where they have no expression. The sample is of nonzero reads only.

ADDITION 5, a reported measure against its members.
- Premise: the plates carry no reported volume. A body's volume is not a document value on the leaf lane; the only reported quantities are `Measure` nodes (lengths here). Not taken for volume.
- Tour drive 1: one `Measure` (a length), 1,023 leaves. On the 211 certified leaves (11 f64 members each: the corners and three interior points): leaf enclosure width / member spread = 1.00 on all 211; the first-order enclosure is the same interval; members outside the enclosure: 0.
- Editor drives: 369 leaf-measures, 141 with member replays. Members outside the enclosure: 0. Constant at every member with an enclosure ≤ 3e-16 wide: 33. Enclosure within 1 % of the member spread: 104. Twice the spread: 2 (node 41 of the three-parameter slab, in `the_shared_prior_does_not_move_the_hull` and `a_stale_chamber_verdict_marks_an_edited_document_certified`: enclosure 5e-10 wide, members 2.5e-10). 3.7e7 times the spread: 2 (`r2_the_door_moves_nothing_but_the_receipt_on_every_m10_fixture`, drives 18 and 19: enclosure [0, 8e-12], every member ≤ 2e-19, i.e. a gap that is zero at every member and reported as up to the box's width).
- The first-order enclosure of the editor's measures is not in this pass (the reading's session is closed where the leaf note is written); it is re-taken at the measure node in the run below.
- So on these documents the reported enclosure is tight except where one parameter is read twice (4 of 141), and it never excludes a member.

RUNNING NOW, about 60 min in all (rebuild 12, then tour drive 1, cut and the editor drives twice: tier on with the new counter, and tier OFF = addition 6; then the measure tests for the first-order column). One message when it ends with: the in-band split, addition 6, addition 1's column (it is the already-reported first-order share: tour 65,204 of 4.37 M reads = 1.5 %, editor 36,105 = 0.32 %, cut 632 = 0.03 %; none of it decided on main today), and addition 4's estimate.

## 4. Part 4: what the plain interval said where the tier answered

*(as sent 2026-12-06 03:24 UTC)*

M26, part 4 (probe lane): THE SPLIT PART 3 SAID WAS MISSING, tour drive 1 and the tilted cut (editor drives and the tier-off arm follow, about 40 min). MEASURED: a counter in `Interval::sign_within` (what the plain interval says at every read) and in `Sym::decide_sign` (what the tier's answer stood over), per leaf; clean run, no reading observing; tree 082e04e867 (pushed). Leaf counts and verdicts equal part 1's.

| per 100 reads | plain interval: nonzero | in band, exactly [0,0] | in band, wider than [0,0] | undecided | invalid | of the undecided: tier proves zero / left |
|---|---|---|---|---|---|---|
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

## 5. Close: the three readers, the tier off, additions 1, 4, 5

*(as sent 2026-12-06 04:43 UTC)*

M26, CLOSE (probe lane): the three readers in one table, the tier-off arm (addition 6), additions 1 and 4, and addition 5's missing column. MEASURED unless marked. Tree `boxfinish/probe-switch-off` at 66d0022ecc (pushed before the runs). Clean runs for the counters; the first-order columns are observe passes (nothing answers).

THE THREE READERS, per 100 reads (tour drive 1: 4,374,109 reads / editor drives: 11,410,539 / tilted cut: 1,864,531)

| | tour | editor | cut |
|---|---|---|---|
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


## 6. The same leaves built at f64 (the comparison §5 names as missing)

Tree 66d0022ecc plus one timer (pushed). Tour, first drive, clean run (no reading observing), 4 threads.
Sample: the drive's 211 certified leaves, each built at `f64` at its 11 member points (the corners of the
box and three interior points), one `evaluate` per point, timed singly inside the leaf's own lane, so
under the same load as the leaf. **Measured.**

- Leaf at the box scalar (`Sym<Interval>`): mean 371.7 ms over those 211 leaves (372 ms certified, 374 ms the
  other 812; 383 leaf-seconds in all).
- The same leaf built at `f64`: mean 7.9 ms a build (2,321 builds; median 7.7, tenth to ninetieth
  percentile 6.9 to 9.3).
- Ratio: 47 by sums; per leaf 30 to 130, median 41.

So of the drive's ~383 leaf-seconds, the kernel's own work at `f64` accounts for about 8 s (2 %); about
140 s are inside reads (§5: the tier's ladder 117 s, the point reading 20 s); the remaining ~235 s, about
60 %, is what the box scalar adds outside reads. *Inferred*, not separated: that 235 s is the eager
interval arithmetic together with the tier's bookkeeping at every operation (a `Sym` mints an expression
node per operation); the instrument cannot split those two, and the tier-off lane does not time a whole
build (its leaves stop at the first undecided read).

Not checked: that an `f64` build shares nothing with an earlier one (the call takes no memo, and member
points differ, but corner points repeat between neighbouring leaves); `f64` builds also make their own
reads, which are inside the 7.9 ms.
