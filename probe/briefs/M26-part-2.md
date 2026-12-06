M26, part 2 (probe lane): THE PLAIN SPLIT for the editor's drives, the tilted cut and the plates. One observe pass on `boxfinish/probe-switch-off` at 4070294b4c (pushed), main's reading, nothing acting. "Read" as in part 1 (one `Sym<Interval>` sign decision). MEASURED: counts per leaf are the driver's own `SymCounts` written on each leaf's note, joined to the ask log by leaf label.

| population | leaves | reads | value's interval alone | tier: exact zero | undecided | invalid margin |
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
