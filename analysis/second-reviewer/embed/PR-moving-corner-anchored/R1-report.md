MOVING-CORNER-2 REVIEW

**Verdict: APPROVE-WITH-FIXES.** PR 9706 at `29f5b00cba`. I found no false sign and no unsound count on a reachable path. The one MAJOR is a test gap, demonstrated by surviving mutants: the production chain this unit adds is pinned by no committed row. Probe branch: `embed/moving-corner-2-review-b246e5` (`254027a4a8`), no PR.

## MAJOR

**M1. The production chain is pinned by no row. DEMONSTRATED (six surviving mutants). Class: test gap.**
Each mutant below leaves all 16 unit rows green, and all 4390 rows of the `topo` lib fast set green:
- `R6` tier 3 keeps no end pins (`validate.rs`, `keep_end_pins` skipped). In production the shared spelling then never opens, so the unit's headline is dead, and nothing is red. Also green: five `sweep` body rows (below).
- `R8` `Facts::of` drops the end pins.
- `R7` `Facts::pin` returns the other end's pin. `R9` `Certificate.ends` swapped in `run_checks`.
- `R11` `planes_through`'s vertex-alone arm returns `Psi::Linear` (no `Anchor::At`).
- `R10` the vertex anchor read skips check 3's verdict (`!from.on_plane` ignored for `Anchor::At`). This is a must-refuse guard with no row.

Why: every composed-read row builds its records with `Recorded::stated` and its plane with the `at_the_vertex` helper; `floor()` writes `facts.end_pins` by hand. Nothing reads `Certificate::ends` → `validate::end_pins` → `Tier3Facts::end_pins` → `Facts::of` → `Facts::pin`.
- No committed row reaches the read on a body. With a trace on `corner_on_its_anchor` returning true: 39 hits in the `topo` lib set, all inside the unit's rows; 0 hits on `sweep`'s `a_box_family_holds_at_sym_interval`, `a_slab_whose_depth_is_the_box_is_embedded`, `a_notched_rod_holds…`, `a_cone_top_against_a_box_edge…`, `a_flush_union_at_the_session_boxs_wall_holds`.
- The "Measured" table (notch, slot, round hole 11/17) comes from an uncommitted harness. PR 9666's one MAJOR was this same shape; this is a fresh instance.
- The head itself behaves correctly here: my `probe_e` drives floor → `present_plane` → `planes_through` → `sign_on` with a vertex shared alone. `At`/`At` reads in parts and signs; the stored vertex lifted 10ε is refused by check 3 and unsigned; the composed read through the fallback signs at pin 0.6ε + held 0, and refuses at 0.6ε + 0.6ε and at 3ε. Those rows are donor material.

## MINOR

**m1. A `Band` record counts `band.zero`, but check 5 passes more than that at f64. DEMONSTRATED (measured). Class: contract / doc.**
`charged_distance` discounts rounding before deciding, and `Recorded::of` stores the discounted distance. Largest lift of a line off `z = 0` that `edge_on_plane::<f64>` reads On (so `Band`), by bisection:
| line half-length | largest lift read On |
|---|---|
| 1 m | 1.0000048 ε |
| 1 km | 1.0043 ε |
| 100 km | 1.52 ε |
| 1000 km | 8.8 ε |
`recorded.rs`'s "all it shows is that the residual is within the band" is not what check 5 shows. Consequence for a sign: at f64 two `Band`s never decide, so nothing signs. `Band + Identity` (possible only at `Sym<f64>`) would sign with the residual above ε by that margin; I did not build one. The one-fact read concedes the same amount by verdict, from before this unit. End pins (`end_residual`) carry no discount.

**m2. The sliver's count is one residual short where the corner is spelled from an edge. BY-INSPECTION. Class: doc / claim.**
The bound `|ψ(c)| + r` within `s = (|ψ(c)| + r)/sin α` is derived correctly, and I found no point past it. But `two_edges`' own comment says `r` at the other edge's end is "the two edges' end pins together". So the worst case is `|ψ(c)|` plus two pins: three residuals, not the "two residuals, each decided at the band" the module doc, the work row and the PR body state. Spelled at the stored vertex it is `|ψ(c)| + one pin` per rim. On the fallback with no pins, `r` is decided by nothing in tier 3, which the text does not say.

**m3. "No f64 verdict can move" is not by construction. Class: doc / claim.**
The composed read cannot sign at f64 (both kinds are `Band`), and it runs only after the value read fails (`||` short-circuit; a refusal returns `None`). But the re-spelling moves `o` and both chords for every pinned two-line corner at every scalar, so the value read's input changes; and the one-fact read now also applies to `Anchor::At` and to `e2`. Measured: three f64 body rows give the same verdict with the read on, off (`OFF`) and with main's spelling (`A5`). So: held where measured, not proven.

**m4. `Recorded` is not closed to a dual by type. Class: contract / API.**
`Recorded::crossed<U>` has no bound on `U`, so a `Recorded<Dual>` can be minted from a `Recorded<Interval>` in a non-test build. `Recorded::stated` is `T: Real` behind `test-support`, which `verbs` and `viewer` enable on non-dev edges of `sweep`. No current path does either.

**m5. `Recorded::of` takes any decision. Class: contract.**
Its doc says "decided zero by `decided`"; it never reads `decided.sign`. `incidence_recorded_at` hands it every non-`Positive` decision.

**m6. `floor()` states pins check 2 would refuse. Class: test quality.**
`corner_on_its_edge_rows.rs:511-524` says "as check 2 would hold them" and records `Value` pins of 1 mm for the naming row. Production keeps no pin for an edge whose end is 1 mm off, so that row asserts the shared spelling in a state production cannot reach.

**m7. The filings do not carry the measurement. Class: doc.**
- The only `work/` edit is the sliver row. It is accurate apart from m2.
- The measured table lives in the PR body alone. The closed box-body row still ends on part 1's "S1 alone does not certify them". Nothing in `work/` says the harness is uncommitted and that nothing re-takes its numbers (9666's row did).
- The PR cites `work/embed/log.md` 00:15Z 21 Dec; that entry is on `origin/main` (line 2257), not on this head.

## NOTE

- **n1. `AnchorRefused::FrameNotARotation` is dead.** `RigidMotion::rounding` returns `(0, 0)` for `Witness::Exact` before reading an entry, and the read is always at `Interval`, so the guard is a constant. The must-refuse "a frame that is not a rotation" cannot be built; a stated non-rotation at `Interval` would be read as a rotation. The PR says as much.
- **n2. The sliver beside the principle.** `[topology.tiers]` says the conceded crossing "is held within ε on its own". The sliver concedes more than ε near a vertex, is listed in module docs only, and predates this unit for the value read. The orchestrator ruled it listed; I flag only that DESIGN does not mention it.
- **n3. `line_recorded` bypasses the test switch `mutants::skip_incidence`** that `incident_as` honours. Otherwise the two paths read the same span, parameters and decider; I compared them line by line.
- **n4. Hosted runs.** The PR cites probe runs with no run id; I resolved none. My verdict does not rest on them.

## Claims

1. **Counts from above: held, with m1.** `proven()` is set only by `Sym::decide_sign` after the identity test discharges the margin's own node. `Value` is `|enclosure|` summed in `Interval` and decided by `hi ≤ zero`. `Band` passes at `band.zero` (f64 `Zero` is `|m| ≤ zero`; the band between zero and escalate is an `Err`).
2. **Composed read: held.** `ψ(c)/|n| ≤ |a − V| + dist(a, plane)`, with the frame's part zero. Pin and chart end read the same carrier parameter and stored vertex; check 5's supremum includes the span's ends. The sum is `Interval` addition (outward). Two `Band`s refuse; `Band + Identity` signs. Order checked.
3. **Frame per member: held by inspection** (n1). A refusal goes to `None` through `.ok()?`, never to a value or sign.
4. **Spelling: held.** Probe: with either pin removed, every piece is spelled from `e1` whatever the pair shares. The vertex plane lists only its vertex, so `(At(w), Through(e))` at another vertex is not listed. A pin matches only an open edge with an end at the vertex. A foreign pin under a reused key: could not tell.
5. **DL5.3: held**, with m4. At a dual `T::certified` returns `Uncertified` without running the half; the `ran` flag then runs the derive read.
6. **Sliver: bound correct, count misstated** (m2).
7. **No false sign: held where buildable.** Family lifted `[0, 20ε]`, `[0, 2ε]`, `[0, 1.01ε]`: check 5 refuses, unsigned under both planes. `[0, 0.9ε]`: `Value`, charge hi 0.9ε; with a 0.2ε pin refused, 0.05ε signed, `Band` refused. `Band + 0.9ε` refused. Edge cases: `0.5 + 0.5` signs, `0.5 + 0.5000001` refuses. Frame: n1. `embedded` on a body: the read never fires on any committed body row I ran (M1).
8. **f64: held where measured** (m3).
9. **Pins: the author's five reproduce exactly.**
   - band pass counted 0 → kinds row. Identity ignored → kinds row. Composed dropped → composed row and kinds row.
   - Frame over the family → turning-frame row and short-normal row. Origin left at `e1` → naming row and reached row.
   - Mine, red: `Value` at the middle → kinds row. `Band` at `escalate` → kinds row. Identity where the margin only passed → `check_five_keeps…`. Spelling without pins → `a_cell_holding_a_thin_faces_end_presents_it` and `a_straight_corner_sharing_one_edge…`.
   - Mine, surviving: sum by plain f64 add of the `hi`s (`R5`, equivalent at the tested values), and the six in M1.
   - Not run: a dual holding a record (needs its own build); answered by reading under claim 5.
10. **DESIGN sentence: held.** It states the shared spelling, the fallback, the parts and the sum, and is a means under the unchanged principle. Unstated: `e1` wins where both edges are shared. Nothing I read changes what the principle decides; see n2.
11. **Cost: held.** The 14 rows take 0.006–0.011 s each. `a_straight_corner_sharing_one_edge_is_parted_in_every_pose` takes 0.20–0.22 s, near the 0.25 s bar for an edited file. Filings: m7.

## Style

Exercised: Q1 (prose sweep over the diff, twins read side by side), Q2, Q3 (by mutant), Q4 (stale-name sweep), Q5, Q6, Q7. Q8 not done: `injective.rs` is 73k lines; I read every hunk of the diff in full plus `two_edges`, `sign_on`'s corner arm, `planes_through`'s plane arm and `mod anchored`, about 2% of the file. `recorded.rs` and the rows file I read whole.

- `geom-brep/src/pcurve_cache.rs:15448` (`incidence_recorded_at`), `:15873` (`line_recorded`), `:15910` (`point_recorded`). Each is a second spelling of `incidence_at`, `incident_as`'s line arm and `point_incident`, and each doc says "the same … and the same decision". Nothing holds them the same; n3 is already one drift. The fix for "the derive path holds no record" minted three twins. sure
- `geom-brep/src/certify.rs:5067` (`end_residual`). A third copy of the Zero / exceeded / escalated match beside `check_residual` and `residual_verdict`. sure
- `pcurve_cache.rs:13003` and `:13062`. Two near-identical `Held` structs, each learning whether the half ran through a `&mut bool`. A side channel around `T::certified`, written twice. likely
- `recorded.rs:36-41`. `value` is read only for `Value`; for `Identity` and `Band` it is carried and never used, and for `Band` it is the discounted distance, not "the value the check read". An enum with one payload would say this. likely
- `recorded.rs:75` `charge`, against `pcurve_cache.rs` `charged_distance` / "the charge". One word, two meanings, one crate, and the first is built from the second. Docs elsewhere say "counts". likely
- `topo/src/rest_facts.rs:651`. `keep_first` was inserted under `keep_once`'s doc line, so `keep_first` opens with `keep_once`'s sentence and `keep_once` has none. sure
- `rest_facts.rs` `keep_first` / `keep_once`, and `validate.rs` `vertex_on_plane` / `edge_on_plane`. Parallel pairs differing by a payload. unsure
- `topo/src/injective.rs:20345-20348` and `:20531-20533`. `sign_on` still describes "the line edge the corner is presented off" and "three parts"; the vertex anchor and the composed sum are missing. sure
- `injective.rs:20563`. `corner_on_its_anchor` is titled "read in three parts" and lists four. sure
- `injective.rs:20607-20609`. "Refused … never read by value in its stead": the value read has already run first, and the refusal is unreachable. The sentence describes nothing that happens. likely
- `injective.rs:20660-20685`. `Parts`, `AnchorRefused`, a `Result` return and `.ok()?` serve one dead arm (n1). The turning-frame row's second doc paragraph defends it too. Justification longer than the behaviour. sure
- `injective.rs:8917-8921`. The spelling condition mixes `||` and `&&` unparenthesised over four facts. I had to tabulate it to read it. likely
- `injective.rs:261-274`, `two_edges`' comment, three hold claims and the work row. The sliver's argument is written twice in full and pointed at three more times; m2's miscount is in the copies, not in `two_edges`. A class: look at each restatement. likely
- `corner_on_its_edge_rows.rs:1-3` and the file's name. The header says "off the line edge … in three parts"; the function is `corner_on_its_anchor`. Also `work/embed/shown-to-cross…md:47` and the box row `:250` name `corner_on_its_edge`. sure
- `corner_on_its_edge_rows.rs:93-117`. `checked` sets `pin: None` and the composed rows set `on_plane: true` by hand, so no row holds a record and a verdict that one check produced together. likely
- `docs/DESIGN.md:1133-1135`. "as before" is history inside ratified text that is otherwise present tense. unsure
- `certify.rs:2440-2447`. "Not in the `Debug` form, whose bytes the replay pins read": a field hidden from `Debug` to keep bytes. It reads as output stability choosing a shape; the bytes are a regenerable golden. unsure

## Spec deviations

- Reported by the author: the sliver listed, not closed; the two equivalent frame mutants; no mid-rim fixture.
- Not reported: the composed read is tested only on stated records (M1). The part-1 frame-slack value read is removed and replaced by a constant guard (n1; argued down at 9666's fix pass). The measuring harness is uncommitted and no row or filing says so (m7).

## Rubric

- Idiom and structure: 3. The record type and `mod anchored` are clean; three decider twins and a dead refusal arm came with them.
- Test quality: 2. The kinds row is sharp (five mutants red on it), but six mutants of the production chain survive and no row reaches the read on a body.
- Doc and comment honesty: 3. The site arguments check against the code; the sliver count, `Band`'s meaning and several "three parts" sentences are wrong or stale.

## Executed, against read

Executed, all at the `ci` nextest profile on the cargo test profile, `CARGO_BUILD_JOBS=3`, ε 1e-9:
- The 14 rows and the two fallback rows on the pristine head: 16/16.
- Five probe rows (`review_probes` in the rows file).
- 17 runtime mutants (`REVIEW_MUT=<name>`, defined in the probe commit) over the 16 rows; nine of them over the whole `topo` lib fast set.
- The trace over the `topo` lib fast set (4399/4399 green).
- Five `sweep` body rows under `NONE`, `OFF`, `R6`, `A5`, `R11`: 5/5 each, same verdicts.

Read only: the PR bodies of 9706 and 9666, the whole diff, DESIGN `[topology.tiers]`, `Sym::decide_sign`, `Interval::sign_within`, `RigidMotion::rounding`, the incidence readers. Not read: `geom-core` README DL5.3 in full, and the round-6 design brief; I checked claim 5 against the code and `certify_half.rs` instead. Not run: fmt, clippy, rustdoc, the gates, hosted CI, the ε 1e-6 and 1e-12 rows.

Wall-clock: about 50 minutes.
