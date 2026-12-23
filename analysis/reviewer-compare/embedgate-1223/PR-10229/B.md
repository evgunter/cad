# Review report, PR 10229

**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate and no pass turned into a refusal. Finding 1 is a contract question: if README:678 binds here, it blocks until Ev rules.

Head 9aa3cd9bf5, base a5138760ab. Mutants were switched by env var in a scratch tree, since reverted.

## Findings

**1. MINOR (blocker if the clause binds) — likely; certificate demonstrated, clause reading by inspection.** `present_closed_line` (`crates/topo/src/injective.rs:9324`, the two asks at `:9410`) decides for itself, at order two, which side of the rim a wall running along the rim's own ray lies on. It reads no tier-3 tie.
- `crates/topo/README.md:678` says nothing tier 3 decided is decided again, naming a tied vertex; `:748` says "If tier 3 has no such fact, it refuses". `docs/DESIGN.md:871` and `:969` say the same.
- Main's reader of the same contact does take the tie: the lens on a cylinder's parallel (`LensVertex::tied`, `:16730`, `Local` without one).
- `straight_angle`'s doc (`:14388`) gives the tie as the reason a back-running wall is not read at order two. The new doc (`:9306`) gives a horn instead and never mentions ties.
- Run: posed wall against a pinched cap (unpresented, as in the real bodies), true ellipse carriers, `facts.ties` empty: `Certified`.
- So claim 4 holds in size only. Today a line's corner concedes the depth only for a wall leaving onward.

**2. MINOR — sure, run.** `two_such_walls_folded_over_each_other_are_not_parted` (`closed_line_rows.rs:371`) cannot go red. `wall()` has `facts: None`, and `first_order` returns `Refuse(Unsupported)` at `injective.rs:23252` before any presentation is read. With `.with_runs()` it gives `Cusp`. The body's "asked as a pair, and are not parted" rests on nothing the row runs.

**3. MINOR — sure, run.** `closed(r)` (`:9256`) is load-bearing and no row guards it. With it dropped, all eight rows stay green, and an open 0.6-turn rim arc with walls at its end `V` is presented (cell with `V` at its side). That is the horn case the doc excludes. The "closed elsewhere" row tries only a rim closed at another vertex.

**4. NOTE — sure, run.** Five more conditions stay green when broken, none marked as defence the way `wraps` is:
- the `Map::Chart` check (`:9355`);
- `walls.len() > 1` (`:9271`);
- the `toward` filter (`:9348`);
- keeping `V` in the lone reading's vertices (`:9344`);
- `at == v` (`:12046`), always true by construction.

**5. NOTE — sure, run.** `closed_line_at` takes an image of two turns (and reads it), a 0.51-turn arc named closed (refused later by the line's cover), and a "ruling" closed at one vertex with an image longer than π. The held axis is never asked, so half a turn is compared with metres. Each needs a body whose end pins fail.

**6. NOTE — sure, run.** Dips and starts:
- Slope enclosure holding zero: presented to 0.99 ε, refused from 1.01 ε, at bends 1e-3, 0.75 and 50, cells 0.1 to 1e-6.
- Point slope decided negative at 0.3 ε: `Structural`, a "fact of the face" for a sub-ε dip (the filed slope row's subject).
- A start 0.9 ε below the rim plus a 0.9 ε dip is presented: 1.8 ε together, which the module docs already call "not summed".
- Start past 1.1 ε is refused.

**7. NOTE — sure, run; unsure it is worse than main.** A wall used twice that falls across the rim is passed over and the cell presented. `chart_walls` drops it as a seam before `closed_line_at` sees it.

**8. NOTE — likely, inspection.** The `unread_corners` arm (`:12046`) asks the shape only. Where no cell ever reads the corner (wall on the rim, undecided bend, slope missing zero, a `toward` edge elsewhere), it is now `Local` to the depth floor, where it was `Structural` at once. `far_read` states that cost; this arm and the PR body do not.

**9. NOTE — sure, run.** Three fast-set rows are red on the head and equally red on `origin/main`:
- `every_withdrawn_tolerance_stays_withdrawn`
- `the_public_surface_door_is_read_only_outside_the_crate`
- `production_reads_an_edges_curve_only_through_the_view`

The body's "5,893 passed" was at an earlier merge.

## Claims

1. Not falsified. Posed: a wall coming back, a copy a turn on, a closed second edge (branch not taken), another vertex, a ruling up or down, extents with `V` at the window's end, cells a turn on, linear storage. All presented or refused as argued.
2. Holds for valid bodies (finding 5). Either traversal and either sense read the right side in all eight combinations.
3. Holds. End to end against the pinched cap: tangent-onto and a 0.5 ε dip certify; one wall across, both across, 3 ε and 100 ε never do.
4. Finding 1.
5. Shape-only (finding 8); same pair's `near_edges`. A refusal either way.
6. Not falsified. With the branch disabled, none of 292 posed cells and none of 48 pinched pairs was presented or certified, a shared leaving wall included. By inspection, `corner_of` reads two walls, and a closed shared wall makes no corner (`closed_beside`). `shown_to_cross` reads no presentation.
7. The author's table reproduces. Both second guards are real: the `wraps` mutant is green, and `depth_within` refuses a least bend that is not positive (`order_two.rs:43`). Exceptions are findings 2 to 4.
8. Census reproduced: 489/200 against a pin of 479/200, `ssi/certify.rs` 39 against 38. `work.py lint` clean. The eight rows pass. Body results not re-run.

## Ratings

- **Idiom and structure: 3.** The both-ways case is got by calling `leaves_line` twice with an invented `line_away`, walking each wall twice. The premise `local.vertices == [v]` is checked by the caller (`:11606`), not by the function whose argument needs it.
- **Test quality: 3.** Seven rows go red for the right reasons. One cannot, one load-bearing condition is unguarded, and no row runs the reading to a certificate.
- **Honesty of docs and comments: 4.** Every number I checked is true. The tie goes unmentioned, and five docs are left describing the code before this change.

## Style

- **S1 (sure, Q4/Q5; matters most).** Stale premises:
  - `straight_angle` (`:14385`: "the one test of all three readers", a back-running wall "not read");
  - `leaves_line` on `line_away` (`:18529`);
  - `unread_corners` (`:11995`: "comes through `corner_read`, `beside_read` and `far_read` alone");
  - the module's depth concession (`:223`: "at a straight-angle corner");
  - `curved_walls`' doc and the module's list of corner readings.

  The class is every doc that enumerates the readers. The `straight_angle` one may record an intent the code has drifted from (finding 1).
- **S2 (likely, Q1; matters).** `present_closed_line` is a second copy of `present_line_corner`'s placing (lift of the moving coordinate, the vertex point, hull plus `wraps`, `corner_rect`) and of `beside_line`'s scaffold (`:9159`–`:9185`). The line corner's copy also asks `chart_regular`; the new one does not. That is harmless on a cylinder and a drift once the "scope, not premise" widens.
- **S3 (likely, Q7).** A guard switched off through its own parameter, where a stated case would say what is meant.
- **S4 (likely, Q2).** About 45 lines of argument over 85 of code, and its reason for the old guard differs from the guard's own.
- **S5 (unsure, Q6).** The cylinder-only scope has no row. The slope row carries an orchestrator "Ruling" to drop a guard in `bends_onto_face`, a design choice sitting in a tracker file.
- **S6 (unsure, Q6).** The body table has no register. No row on main runs a pinched body.

Questions exercised: Q1 to Q8.

## Not checked

- The four gate bodies, slow sets, sweep, clippy, fmt, `cover-kind-match.sh`.
- Whether tier 3 keeps a tie at `V` in the real bodies.
- Seam edges proper, sphere poses, cone and sphere parallels.
- A main certificate lost through the arms after presentation (the cusp read stands ahead of `notch_apart` once both faces are presented): inspection only.
- The fast set had run 4,212 of 5,134 at sending, with only the three reds above. I will follow up only if a new red appears.
