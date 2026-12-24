# Instructions per iteration, 2026-12-23

Method: `tools/scn/count.sh`, one thread, assertions off. Compare the next
day's main with the `c060071bba` column.

## Main through the day

| row | main, Dec 23 03:35Z (`ca57d73b7d`) | main, 18:50Z (`51a5f73960`) | main, Dec 24 00:40Z (`c060071bba`) | day's change |
|---|---|---|---|---|
| validate | 10,982,722 | 8,747,741 | 9,022,529 | -17.8% |
| extrude | 8,174,078 | 8,196,344 | 8,277,402 | +1.3% |
| union (two bricks) | 23,964,180 | 24,109,434 | 24,305,551 | +1.4% |
| revolve (washer) | 16,277,472 | 14,011,633 | 14,288,941 | -12.2% |

No regression. The fall in `validate` and `revolve` came from other people's
merges and was not traced. The rise of 1 to 3% between 18:50Z and 00:40Z is
spread over all four rows and was not traced either.

## Today's two units, together on `c060071bba`

`perf/face-extent-once` and `perf/square-inlined`, both merged onto that main.

| row | main | with both | |
|---|---|---|---|
| validate | 9,022,529 | 8,196,877 | -9.2% |
| extrude | 8,277,402 | 6,766,292 | -18.3% |
| union (two bricks) | 24,305,551 | 18,720,130 | -23.0% |
| revolve (washer) | 14,288,941 | 13,217,245 | -7.5% |

### One more hole in a drilled plate

`onecut N` builds the 110 x 110 x 3 plate with N holes as one profile, then
cuts one more. Counted with
`valgrind --tool=callgrind --toggle-collect='*run_cut*' <scn> onecut N 1`,
which leaves the building out (`count.sh` does not suit these rows).

| holes already there | main | with both | |
|---|---|---|---|
| 24 | 998,786,964 | 493,314,879 | -50.6% |
| 49 | 2,816,164,494 | 1,035,875,546 | -63.2% |
| 99 | 8,979,034,741 | 2,287,769,910 | -74.5% |

From 24 to 99 holes the cut grew 9.0 times and now grows 4.6 times; the holes
grow 4.1 times.

### A chain of cuts, stopwatch

`holes N` cuts N holes one after another; seconds for the whole run, four
threads, two runs each, same machine and hour.

| N | main | with both |
|---|---|---|
| 25 | 1.66, 1.55 | 1.11, 1.01 |
| 50 | 6.72, 6.55 | 3.54, 3.62 |
| 100 | 33.8, 32.1 | 14.1, 13.4 |

### Each alone

Counted by its own lane, on slightly different mains.

| row | face extent once (`51a5f73960`) | square inlined (`a609516744`) |
|---|---|---|
| validate | not counted | -7.3% |
| extrude | not counted | -11.5% |
| union | not counted | -12.0% |
| revolve | not counted | -6.6% |
| onecut 24 | 985M to 558M | not counted |
| onecut 99 | 8,928M to 2,638M | 8,929M to 7,474M |

Of the square's gain most is the `#[inline]`; the direct answer for `n == 2`
adds 0.8 to 4.6% (its reviewer's count).

## The nightly, on its runner

| date (UTC) | commit | CPU | validate µs | extrude µs | union µs | mass props µs | tess 1e-6 ms |
|---|---|---|---|---|---|---|---|
| 2026-12-20 | 3cee88e | EPYC 9V74 | 941.4 | 840.0 | 2697.4 | 37.6 | 89.7 |
| 2026-12-23 | d35fffb | EPYC 9V74 | 984.9 | 891.3 | 2651.5 | 31.3 | 88.9 |

Same CPU model, so the two compare. After day one's fixes the nightly is back
to 5%, 6% and -2% of what it was before the Dec 20 regression, which is what
the counts said (+5.5%, +7.5%, -1.6%).
