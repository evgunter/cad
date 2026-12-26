# Review of PR 11328 at d4a87abc53

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR, whose cure is a few lines. 1 MAJOR, 2 MINOR, 4 NOTE.
Rows are on `attempts/review-carrier-walk-record`, `edge_wedge/tests/review_carry_rows.rs`. Three of them are red on the head.

## MAJOR

**M1. What the ANSWERING cell size leaves undecided is dropped, so a box certifies over members that refuse.**
`crates/geom-brep/src/edge_wedge.rs:1257` (`Climb::Answered { .. } => return Ok(())`), under `Wanting::reading` at 1221. DEMONSTRATED. **Main does not have it.**

`Wanting::reading` takes every escalation of the climb off the record. `climb` has already superseded the sizes that did not carry, so what is left when one answers is that size's own. It is not always empty: `face_turn` calls `chart_cover::windows_in_domain`, which carries on past two undecided readings of a closed wall:
- `ChartClosure::UClosed` (`spline_net_closes`): undecided is folded into "open". The window past the seam is then clipped, and nothing past the seam is charged.
- `PlacementRead::ChartPlacement` (`Past::turns`): an undecided end of the whole chain is taken as not past the seam, and the seam and what follows it are not charged.

The escalation was the only thing that said so. All poses in `Sym<Interval>`, ε = 1e-9:

| pose | boxes on the head | same boxes on main |
|---|---|---|
| Two smooth walls and a smooth edge that close at a smooth seam, a tight corner just past it; the walk ends at the seam ± 5e-6 | 3 driven: 1 answers with nothing open, and it certifies falsely. The witness at the seam reads `Concave`; the member 2.5e-6 past it refuses `Span`. The other 2 are open | 3 open |
| A tube with a creased seam on a floor; the walk ends within ± 2 ε to ± 1000 ε of the seam | 12 answer clean; 11 have a member that refuses, 8 of them with a witness that agrees with the box | 12 open |
| The same tube, its two sides 0 to 1000 ε apart; the walk ends 0.02 past the seam | 5 answer clean; 4 have a member that refuses (the sides within ε, so closed), and all 4 certify | 5 open |

- The last two give the same counts at 1e-6 and 1.37e-12. The first was run at 1e-9 alone.
- In the smooth pose the member on the seam carries from a flare of 0.439, and the one 5e-6 past it from 1.665, so the window is wide.
- The creased pose's edge runs on smoothly past a corner of its wall, so it is a pose of the walk and not of a body. The smooth pose has no such fault: its row checks that the edge lies on the wall on both sides of the seam.
- No whole document was driven to a false leaf. At document level another reading of the same node may also be open.

**Cause confirmed**: with `let _ = went_without.rests();` put before that `return Ok(())`, all three rows are green, and the lane's two rows stay green (19 clean, 10 across the knot). So nothing the PR gains is lost on its own poses.

The body and row F95 say the opposite of the code: "What a carried piece leaves undecided is on the record" (`docs/predicate-dimension-audit.md`, F95), and the comment at `edge_wedge.rs:1172`.

## MINOR

**m1. The PR's draw cannot see M1.** Both its walls are open charts whose image stays in the domain, so no reading inside an answering size is ever undecided. DEMONSTRATED: it passes on the head. It needs a closed wall and an end about the seam.

**m2. No row holds the one verdict.** With `k_stats::answered(WedgeChartRead::Span, Positive)` (`edge_wedge.rs:1180`) taken out, both of the lane's rows and three neighbours stay green. DEMONSTRATED. Box and member lose it together, so a box-against-member draw cannot show it. The PR's title claim is this line.

## NOTE

- **n1. The second `rests()` is redundant on every row** (`edge_wedge.rs:1290`). Taking out either `rests()` alone (1267 or 1290) leaves the fast row green. By reading, each error out of `carry_halves` has already left an escalation: a gate's, `unread`'s, or the inner cap's. So the row's doc, "dropped though a half refuses", holds only where both go.
- **n2. The order of a refusal's escalations has turned round.** The halves' come first now and the whole span's last; on main the whole span's led. The driver acts on a node's FIRST escalation (`drive.rs`, `log_read`). A middle station's reading that is final would refuse the leaf as a sliver where main split it. BY-INSPECTION, no pose found. For the middle's sine it cannot happen: a member that carries the span whole has a middle sine past the band. For the normal's own gates (`Regular`, `Conditioning`) I did not settle it.
- **n3. The same worry where the walk answers.** A station read only because the box halved leaves, say, a `Line` reading in band, now alone on the record where main's `Span` readings came before it. BY-INSPECTION, unsure.
- **n4. At `f64` the record changes in one more way than the body says.** With the tube's sides 5 ε apart, main leaves `UClosed` open, and with the end 0.3 or 0.5 ε past the seam it leaves `ChartPlacement` open; the head leaves neither. The answer is the same. It is M1 again.

## The charter's questions

1. **Boxes against members**: M1. Otherwise nothing found. For three walks (the round walls; the knotted one ending across its knot, ± 1e-3 and ± 1e-7) I bisected the lean at which the box first carries, and drew boxes there and just above: no member refused or answered otherwise (a parting was not asserted there). Not aimed at: closed rims, a run's start, spans of a few ε, a wedge turning through flat or a half turn.
2. **Is the one verdict true of the span?** Yes, by reading, but for M1. Every piece must carry the same sign: `carry_halves` gates each middle station against its ends' sign, and one refusal refuses the span. Two pieces cannot differ and still answer. With that gate taken out, `a_sine_against_the_stations_sign_is_not_carried_by_a_long_turn` goes red. Where a piece refuses, its verdicts are dropped and its escalations stay.
3. **`f64` answers**: none changed in the ten seam poses read on both sides, and by reading none can: the control flow is the same and only the record moved. Records do change (n4).
4. **Other scalars**: an `Interval` at a point answers and records as `f64` on ten poses at three ε. A `Dual` has no certified lane here, so its spline walls carry no span, as on main; by reading.
5. **Faults planted**, below, each on the head with M1's cure in.

| fault | fast row | slow draw |
|---|---|---|
| the pieces' verdicts logged | green | **red**, 5 parted |
| a refused walk's escalations dropped | **red** | not run |
| the second half not carried | **red** | not run |
| the one verdict not logged | green | **green** (m2) |
| `rests()` at the cap dropped | green | not run |
| `rests()` after a refused half dropped | green | not run |

**The draw**, on one seed, with the cure in: 32 boxes, 19 clean (20 on the bare head, another seed). 14 of the 19 cross a halved span at every member, but only **6 halve differently from some member**, all of them ends across the knot. Those 6 are the ones that test the claim. It does see a member that refuses: `Tally::holds` asserts `refused == 0`. The 13 others refuse, 12 of them beside the first refusal, and a box that refuses is read no further.

## The body's claims

| claim | finding |
|---|---|
| Three readings for each halved span, "and nothing else" | not reproduced; the 54 documents were not run |
| `Span` open on 11 documents before, none after | not reproduced |
| No answer changes | holds on what I ran, and by reading |
| A span's own readings go on the record only where it is refused | true, and M1 is its cost |
| What a station of a carried piece leaves undecided stands | true of stations; false of the faces' windows (M1) |
| Ten boxes across the knot, all clean, none parted | reproduced, one seed at 1e-9 |
| Red where a halved span's readings stay | not planted as such |
| Red where they are dropped though a half refuses | only with both `rests()` gone, or the escalations not forwarded (n1) |
| `edge_wedge`, `dihedral`, `member_rows`, `contact` pass | fast rows: 228 of 228 passed |
| The four `sweep` reds are main's | not run |

F95 has the right kind and argument for the verdicts. Its third bullet is false until M1 is fixed.

## Style

Questions exercised: Q1 to Q5, Q7.
- **(matters most, sure)** Q2, Q5: the doc on `covers` and the comment at 1172 state an invariant, that what a piece left open stands, which the callee breaks fifty lines on. Any `Wanting::reading` whose work can answer has the same trap: its `must_use` speaks of refusals only. Other callers that go on from an answer are worth a sweep; I did not do one.
- (likely) Q7: the record is now shaped in three nested places: `climb` supersedes, `Wanting::reading` holds, `unlogged_but_escalations` filters. A reader has to know all three to say what stands. The last is passed `|_| true`, so its "where refused" is unused.
- (likely) Q7: `carry_halves` takes a pair in a tuple, `(reads, reference)`, only to keep the argument count down, and its doc does not say what `reads` is.
- (likely) Q8: `turning_over` holds two unrelated fixtures behind an enum matched three times, with a `Cell` counting control points to tell a wall's rows apart. Two small builders would read more easily.
- (sure) the doc of `a_span_carried_in_halves_leaves_nothing_open` has a line that was not wrapped (`edge_wedge.rs:4114`).
- (unsure) the draw's own numbers sit in `println!`, and its floor is `clean >= 6 && across >= 3`. A box that stopped halving altogether would still pass, so nothing holds that it crosses a halved span.
- (unsure) the PR carries four tracker notes and a `member_rows` fix with no bearing on the walk.

## Run and not run

Run, on 4 cores: the rows here on the head, on main's production code under the head's tests, and with the one-line cure; the lane's slow draw on the bare head, and with the cure in, alone and under two faults; the faults above; 228 fast rows.
Not run: `sweep`, `topo`, `editor-core`, the 54 documents, clippy and the gates, the slow draw at other ε, `member_rows`' new row with its change undone.
