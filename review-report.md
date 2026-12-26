# Second read of PR 11328, at 8c255b3aff6

**Verdict: APPROVE.** M1, m1, m2 and n1 to n4 are cured. New: 0 MAJOR, 1 MINOR (main's fault, which the PR now lets show), 2 NOTE.
Rows are in `edge_wedge/tests/carry_rows/review_aims.rs` on `attempts/review-carrier-walk-record`, which has the PR's head merged in. Two are red, both for the MINOR. My first rows are gone from there, since the PR took them.

## 1. What an answering size read past stands at every way out

Yes, by reading `carry` whole, and by the rows. A size answers: its readings go on the record. A cap runs out: they do. Halves refuse, or carry with something open: the span's and theirs go on as one. Halves carry with nothing open: there is nothing to keep but the span's own, which the halves supersede. `carry_halves` has no way out of its own that drops: its caller holds all it reads. The PR's rows pass at 1e-9 (its fast ones, the seam's, the smooth seam's, and the slow draw: 20 clean, 10 across the knot, 5 halved otherwise). The fast ones, the seam's box and the interval's also pass at 1e-6 and 1.37e-12.

## 2. One escalation where main had several

**Nothing the driver acts on is lost or turned round.** `log_read` takes the first alone. The span's own reading was first on main and is first now. It is a bound from below or unread, and neither is ever final, so the merged one is never final. A middle station's `Regular` or `Conditioning`, final or not, stands behind it and cannot refuse the leaf, as on main. By reading, and by a row on 24 boxes: no halved box is led by a final reading. The row did not meet a `Regular` or `Conditioning` in band at a middle.

- **NOTE a. The middle's reading loses its name.** Where the halves carry and a middle leaves, say, `Crossing` open, the record now says `Span` alone. On main it said both. Nothing decides by it, but whoever counts open readings by name is told that the span is open, when it was carried. So a count of `Span` over the 54 documents can rise again for that reason.

## 3. What I had not aimed at

All in `Sym<Interval>` against members, at 1e-9; the first two also at 1e-6 and 1.37e-12.

| aim | boxes | clean | a member refuses, answers otherwise or parts |
|---|---|---|---|
| a run that starts about a creased seam | 16 | 4 | none |
| walks 1 ε to 1e5 ε long, four creases | 72 | 30 | none |
| a wall that twists, its far end through flat, or through a half turn, by 0.6 ε to 0.06 | 240 | 64 | none |
| closed rims of 3, 5 and 9 phases, over their own seam | 80 | 80 | **5 with a member that refuses**, all 5 with a witness that agrees |

### MINOR. A closed rim's box certifies over a member that refuses by a rounding

`crates/geom-brep/src/pcurve_cache.rs:1448` (`coefficient_span`), DEMONSTRATED. **The fault is main's. On main the boxes stayed open, since a halved span's readings did.**

- **What happens**: a rim's span reads the box of a single point of its image (`SideImage::windows`). At a crest of a harmonic image `f64` puts the point's value one rounding past the amplitude. The box's upper end is cut to the amplitude and its lower end is not, so the box is empty (`v_min 0.25`, `v_max 0.24999999999999994`). An empty box has no bound of a turn, so every piece that ends at that point refuses. Over a box the ends are rounded outward and it never happens.
- **How often**: a flat spline floor in a circle, against a cylinder: 3 of 400 seams at 5 phases, 15 at 8, 6 at 32. At 9, the count that `topo`'s rims are read at (`RIM_PHASES`), none against a cylinder, and **6 of 400 against a ring of tube 0.2 or 0.4**, whose spans are halved.
- **What each side reads**: at 9 phases against the ring, all 32 boxes are clean on the head and open on main. None of those 32 happened on a member that refuses; the 5 that did are at 3 and 5 phases. With 6 seams in 400 refusing, a box ± 1e-3 of the seam holds some.
- **It is also a wrong refusal at `f64`**, on main and here alike: such a rim reads `ChartUnread` for a rounding.
- **Cure tried**: `let lo = lo.min(hi);` after `hi` in `coefficient_span`. Every count above goes to 0 and both red rows go green. I did not run the crate's other rows with it.
- I would file it, or fix it apart. It does not hold this PR: the walk's code is right, and the member's refusal is what is wrong.

- **NOTE b.** With the walk's end or start about a seam most boxes stay open, as they should since M1. A leaf there splits down to its floor.

## Style

Q1 to Q5 on the new code. `carry_halves`, the fixtures and the row's floor on "halved otherwise" answer what I raised. Two small ones:
- (unsure) Q2: "Its bound holds only where that is so" (`carry`, the answering arm) does not say what "that" is.
- (likely) the new tracker row `a-search-that-answers-can-drop-what-it-read-past-undecided` is worth its P1, and its proposed cure at the door is better than a sweep alone. I did not check its table of sites.

## Run and not run

Run: the rows above on the head; the rims on main's production code too; the PR's `carry_rows`.
Not run: the faults that the body says it planted, the rest of `geom-brep`, `topo`, `sweep`, `editor-core`, the 54 documents, clippy, the gates.

---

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
