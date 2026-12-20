# Review of PR 9639 `embed/docbox-pair-chart` at `381e0ee0fb` (base `00bcad53af`)

**Verdict: NOT-MERGEABLE-AS-IS.** The reading is sound on every fixed box I sampled and f64/Interval are unchanged, so the fixes are small. Three things stand in the way: `door_bracket` returns a non-enclosure after a bracket moves (M1); `pair_vertices` is never written, so the PR body and a tracker row describe code that does not exist (M2); and the meet is a third, silent spelling beside the kernel's loud one (m1, m2).

Probe branch: `embed/docbox-pair-chart-review-36451b` (`899ebce0c5`). Not for merging: `injective.rs` and `clearance.rs` carry `REVIEW_MUTANT` switches.

## MAJOR

**M1. `door_bracket` across a moved bracket holds neither family.** DEMONSTRATED. Class: contract/API.
- Probe `geom-core::all review_door_bracket_members::review_a_door_bracket_across_a_moved_bracket` is red: `y = 2x` made with `x` over `[0.9, 1.1]`, then `x` re-bracketed `[1.0, 1.2]` in the same session; `y.door_bracket()` reads `(2.0, 2.2)`. The value's family is `[1.8, 2.2]`, the new one `[2.0, 2.4]`.
- `sym::read::bracket` (`read.rs:238`) calls `meet(value, first_order)` with no look at `sess.reads.moved`. The read door beside it guards exactly this: `settled` (`read.rs:368`) lets a `Zero` stand across a moved bracket only on the method alone, because the meet "takes one end from each". `bracket`'s doc covers a decline and a miss, not a partial overlap.
- Reach from `embedded`: could not tell. `boundary_of` builds the coordinate's node at ask time from stored values, so it needs a body made before a re-bracket and asked after. `param_over` debug-asserts one bracket per scope, which limits it. I rate it MAJOR by the brief's rule (a member outside); weigh it down if no session moves a bracket between build and ask.

**M2. `Boundary::pair_vertices` is never populated.** BY-INSPECTION (grep, whole tree at head). Class: doc/claim, dead code, unreported spec deviation.
- Three non-literal uses exist: the declaration (`injective.rs:718`), one read (`:8747`, the whole arm) and a test's `is_empty()` (`pair_chart_rows.rs:179`). `boundary_of` starts from `..Boundary::default()` and `clearance.rs` never names the field. `git log -S'pair_vertices.insert'` over the branch is empty.
- The PR body says `boundary_of` computes it and that the whole arm moved "through `pair_vertices`". `work/embed/a-body-over-a-document-box-…plane-corners.md` ("The slab's half, built") says "each plane face's vertices' chart coordinates are computed in the body's scalar". Both are untrue at this head.
- What the arm does: reads edge ends at the pair (through `segment`) and vertices lifted. That mix is sound (each encloses its member), so no verdict is wrong; the row would merge an untrue account.
- The author's "no row reaches `pair_vertices`" is therefore not a test gap but a missing implementation. `pair_chart_rows::at_f64_and_interval_no_chart_is_read_at_the_pair` asserts `pair_vertices.is_empty()`, which holds at every scalar.

## MINOR

**m1. The meet falls back silently where the kernel's own meet is loud.** Class: code/contract. Mutants DEMONSTRATED.
- `Real::meet_readings` (`interval.rs:986`) has `met`'s stated contract (two readings of one real) and says "a disjoint meet is a kernel defect, loud": debug assertion, NaI in release, weaker decoration kept. `met` (`injective.rs:640`) swallows a miss and returns the lifted reading. `sym::read::meet` justifies its own decline by the moved bracket and says why it is not `meet_readings`; `met` gives no such reason.
- Consequence, measured: with the pair reading swapped u for v, and with it shrunk to its midpoint (an image that drops members), the sweep row still reads `Embedded` at all three widths. A wrong reading that overlaps is accepted; one that misses is hidden.
- Can the meet be empty or inverted: no, `lo <= hi` guards it and NaN ends fall to the fallback. Different quantities: none found. Every production caller I traced passes `piece.surface` with a rim of `piece.boundary`; `Piece` is built from one window, or from a sphere pose, where `posed_boundary` clears the reading. Reversal swaps whole ends after the meet.

**m2. `plane_chart` certifies an uncertified lifted end.** DEMONSTRATED on a hand-poisoned rim. Class: code.
- Probe `review_what_plane_chart_reads_of_an_uncertified_lifted_end` is red: with the lifted span start given a `Trv` decoration (bounds kept), 20 of 20 moving starts read certified; with the pair reading out, none do. `met` rebuilds with `Interval::from_bounds`, whose doc calls an unargued rebuild "the laundering itself". `strip_rect` and `present_plane` test `is_certified()` on these coordinates.
- Reach in production: not shown. It needs the lifted image uncertified while the same expression at `Sym` is certified. `door_bracket`'s `(f64, f64)` return forces the rebuild at every caller.

**m3. The pins hold the reading but not the meet, and the must-refuse row tests its own copy.** Class: test gap.
- Mutants (env `REVIEW_MUTANT`, rows `pair_chart_rows::*` and sweep `a_slab_whose_depth_is_the_box_is_embedded`):

| mutant | hold-members | cell-between | no-pair-at-f64 | sweep slab |
|---|---|---|---|---|
| M0 door off | red | red | green | red (± 0.1) |
| M1 origin dropped | red | red | green | red (± 0.1) |
| M2 u, v swapped | red | green | green | **green** |
| pair reading alone (no meet) | green | green | green | green |
| lifted alone / fallback always | red | red | green | as M0 (not re-run) |
| pair shrunk to its midpoint | red | green | green | **green** |
| ends swapped (start for end) | red | red | green | red |
| `pair_vertices` returns the edge's end | not applicable: nothing writes it (M2) |

- The author's three mutants reproduce. "Pair alone" survives every row: nothing pins the meet or the fallback.
- `a_cell_between_a_moving_ends_members_is_never_read_inside_the_edge` computes `min(x·len, (1 − x)·len)` in a local closure and compares to `band.escalate()`. `present_plane`'s `along` (`injective.rs:8083`) computes it itself and asks `positive(.., SELF_INTERSECTION_SPAN)`. The row never calls `present_plane`, so a change to `along` leaves it green. Only the sweep row reaches the engine, and it is a positive row.
- The sweep row is outside the fast set (nextest's default filter skips it; 0.24 s alone here).

**m4. `door_bracket` is a defaulted method on a trait whose neighbour refuses defaults.** Class: contract/API.
- `LaneBox` (`read.rs:96`), the door's other half: "Every `Real` declares it and none defaults it, so a new scalar does not compile until it says which side it is on." `door_bracket` defaults to `None`.
- PR 9104's `bracket_read` is required, returns `Interval` with its decoration, and at `Sym` carries an `owed` note that it is taken outside the door. E12: every read of a moving value goes through one door, "any bracket taken of the value" among them. The two answer one question; `door_bracket` is what `bracket_read` owes at `Sym`. As two methods a caller can pick the one outside the door.

## NOTE

- **n1. The cure is narrow.** At head, a plate with a V notch whose tip moves ± 0.0005 and is clear at every member is `Refused(Budget Pairs 65536)`; so is a plate with a square slot whose floor moves ± 0.001. Only the slab's shape certified. This matches the round-hole row.
- **n2.** I could not find the phrase "the lanes run at the pair" with the brief's `git log -S` in `docs` or the crate READMEs; I read E12's ratified Decision instead (`docs/ERROR-DESIGN.md:598`).

## The claims

1. **`door_bracket` encloses every member: held on one box, falsified across a moved bracket (M1).** 15 expressions, 61 × 61 members each, all inside: a product of two moving factors (also about zero), `a² − b²a`, a rotation over ± 0.5 and over `[0, 3]` rad, quotients (one near a pole), a norm, a root at zero, `|·|` straddling, min/max, `a³b² − a`, `atan2·a`, a chart coordinate (reads `[0.63, 0.79]`, the members' exact range, where the value reads `[0.57, 0.85]`), and values at 1e8. The remainder is bounded (mean-value form over the hull of range and centre, cross term `±rad·rad` for a product) and rounded outward (`make`, `radius`, `mid`). The door opens where the session's rules allow and the node reaches a parameter with `lo < hi`; closed, no session, a zero-width bracket, `Sym<f64>`, f64 and Interval all read `None` (probe green).
2. **The meet: sound on one box; the fallback is the wrong response (m1); decoration is lost (m2).**
3. **The image holds every member's edge: held.** Tilted brick, three tilts, ± 1e-6 to ± 0.45, upright and inside out, 41 members: every end of every edge inside. Notched prism (two walls whose planes turn with the tip, references off the axes), axis pose (tip sliding or not) and a rotated pose, four boxes each, 41 members: inside. Carrier origins that are not the edge's start and reversed uses are in both fixtures. Vertices are not read at the pair at all (M2). `chord_on`'s `place` subtracts a pair-read `p` from lifted points of the same edge (`injective.rs:14697`): sound, each encloses its member.
4. **A crossing is never Embedded: could not falsify, and mostly could not reach.** Through `extrude`, 18 notch families that touch or cross at a member are refused by profile validation (`ChordSide`), and 4 thin slabs by `extrude`. In topo, the tilted brick fails tier 3 (`ScaffoldAtRest`) and a collapsing strut does not build. One family reached `embedded` with in-band members (slot floor over `[1e-10, 1e-3]`): `Refused(Budget)`. No `Embedded` on any family with a touching member. I did not find a family that certifies when clear and can be built with a touching member.
5. **f64 and Interval unchanged: held.** By inspection each moved site computes `d = p − origin; d·u_ref; d·v_ref` as before, and `met(x, None)` is `x`. Fast sets, gate profile, topo and sweep (topo lib, `topo::all`, `sweep::all`): head 8,476 of 8,478, the two reds `tilted_cap_rows::an_unanswered_side_reading_leaves_one_escalation_on_one_thread_and_many` and `…::review_a_box_answering_on_another_aim_holds_its_witness_record`. Base (same build env, same box): 8,473 of 8,475, the same two reds; the three extra tests at head are the new topo rows; no test changes status.
6. **The pins: partly empty (m3, M2).**
7. **Architecture: the wrong seam as shaped (m4).**
8. **Cost: held.** The sweep row alone: 0.24 s (0.16 to 0.24 over four green runs; the PR says 0.97 s). Per edge: two carrier evaluations, four dot products and four door reads at lift time, each node walked once a leaf (memoized). Fast sets, one run each: the 8,475 common rows sum to 333.9 s at head and 325.0 s at base (+2.7 %; topo lib 54.4 against 51.1, `sweep::all` 231.4 against 228.9, `topo::all` 46.9 against 43.9). The largest single delta is 0.18 s, on loft, shell and blend rows with nothing in common: noise in shape, though I ran each side once and cannot rule out a 1 to 3 % cost from `pair_chart` at f64.
9. **Filings.** Bands are right by `work/README.md`: the round hole P1, the along span P2 (interval propagation is P2's standing example). The round-hole row says what was traced and marks what was not. The document-box row's "slab's half, built" overstates (M2). The BOXFINISH section matches what I measured.

## Style

Exercised: Q1 (prose sweep and a data sweep for `dot(u_ref)` over production `injective.rs` and `clearance.rs`), Q3, Q5, Q6, Q7. Q2 only for the new docs. Q4 not exercised. Q8: not done for `injective.rs` (68k lines).

- `injective.rs:627` and `:8748`. The whole arm's `chart` closure repeats `plane_chart`'s body line for line (`Point2::new(met(d.dot(u_ref), u), met(d.dot(v_ref), v))`). The unit that makes one spelling mints a second in the same diff. sure.
- `injective.rs:14697-14719`. `chord_on` still spells a plane line edge's chart end itself (`place(line.eval(*t0))`), so `plane_chart` is not the one place. The PR body lists it as not moved; no row schedules it (the P2 row is about `along`). sure.
- `injective.rs:640`, `geom-core/src/sym/read.rs:393`, `geom-core/src/interval.rs:986`. Three meets of two enclosures, with three answers to a miss (fall back, decline, assert). The first two are the same four lines. likely.
- `injective.rs:623` and `:12972`. `plane_chart` filters `!c.is_curved()` inline; `line_edge` calls itself "the one test" of that. `chart_line` now applies both. likely.
- `pair_chart_rows.rs:84-87`. The assertion that the read lies inside the lifted value is true of `met` by construction (it returns the intersection or the value). It can only change a message. sure.
- `pair_chart_rows.rs:118-124`. The row's `span` is a copy of `along`'s formula with another threshold (m3). The doc says "the span `present_plane`'s `along` reads"; nothing holds the two together. sure.
- `pair_chart_rows.rs:93-99`. `narrowed > 0` is asserted for the square cap only; the two tilted caps print their count. A tilt that stops narrowing stays green. likely.
- `pair_chart_rows.rs:179`. `pair_vertices.is_empty()` cannot be false (M2). sure.
- `clearance.rs:6245-6253`. `boundary_for_rows` is a test-only door added to production source for one rows file. unsure.
- `clearance.rs:6266`. `pair_chart` evaluates the carrier and four dot products at f64 and Interval to read four `None`s. Small, but it is work with a known answer. likely.
- The 147 literals. A default that means "no pair reading" is honest: every one is a hand-built `Interval` rim with no body scalar behind it. The spelling varies (`pair_vertices: Default::default()` in some, `BTreeMap::new()` in others; `pair_chart` first in `posed_boundary` and `boundary_of`, elsewhere in field order). likely.
- `injective.rs:6683`. "A pose is another chart: the plane readings do not carry" sits on `pair_vertices`; the `pair_chart` reset fourteen lines up, which is the one that matters, has no comment. likely.
- `real.rs:2476-2485`. The doc says the value is "met with its expression's enclosure" but not what a caller may do with it; the soundness argument and the meaning of a miss are only in `read.rs`. `met`'s doc says a miss does not happen and then handles it. likely.
- `work/embed/present-planes-along-span-reads-a-moving-end-twice.md`. "Not changed in that unit: the form changes `along`'s enclosures at f64 too, which that unit holds to today's bit for bit." This is the tell `output-stability-as-justification` names, softened by being filed as an open question. unsure.
- `a_slab_over_a_box_is_embedded.rs:8`. The module doc cites `editor-core`'s row as the origin; nothing in this PR runs that row at the gate. unsure.

## Spec deviations

- Reported by the author: `chord_on`, the `Harmonic` map and the curved readers not moved; no mutant for `pair_vertices`.
- Not reported: `pair_vertices` is unwritten (M2); the `along` deferral has a row, `chord_on`'s has none.

## Rubric

- Idiom and structure: 3. One clear seam (`plane_chart`), then a duplicate of it, a dead field and a third meet.
- Test quality: 3. Three honest mutants reproduce; the meet is unpinned, one assertion is vacuous, the must-refuse row tests a copy.
- Doc and comment honesty: 2. The body and a tracker row describe a vertex reading that is not there.

## Executed and read

- **Executed** (gate profile, one target dir): head and base fast sets for topo and sweep; the three geom-core probes; five topo probes; the sweep probes; seven mutants against the author's four rows.
- **Read in full:** the diff outside test literals, `pair_chart_rows.rs`, the sweep row, the four work rows, `sym/read.rs` production code (lines 1 to 900), the PR body (no comments on the PR), E12's Decision, PR 9104's `bracket_read`.
- **Not read:** `injective.rs` beyond the hunks and the callers of the six sites; `read.rs`'s tests; the README of geom-core beyond a search. **Not run:** editor-core's 24 asks, clippy, fmt, `run-gates.sh`, `work.py lint`. Hosted CI not read; the verdict does not rest on it.
- Two probes of mine failed in their own fixtures (rotated notch with a sliding tip; wide slot boxes) and say nothing about the PR.
- Wall clock: about an hour, most of it four builds (one lost to an out-of-memory kill, one to a package-set change that rebuilt topo).
