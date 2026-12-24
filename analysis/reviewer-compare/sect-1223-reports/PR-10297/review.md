# Review of PR 10297 at `bff4d9fb380` (own change `aea6679b862...bff4d9fb380`)

**Verdict: APPROVE-WITH-FIXES.** The code is right: no number moves, and every hold I could reach belongs to its own curve. The fixes are texts and pins. The headline claim is false at the frozen head (finding 1), the loop's hold is unpinned (2), and the sweep is not complete (3).

**What the verdict rests on.** Hosted CI never ran the suites on this head: the only check run on `bff4d9fb` is `merge ref`, conclusion `failure`. A local trial merge with `origin/main` conflicts in `.config/nextest.toml`, `geom-brep/src/locus_certificate.rs` and `topo/src/cell_region.rs`, none in this PR's own diff. So the gate is the implementer's local run, `../scratch/verify3.out` and `v-*.log`: head `bff4d9fb…`, 0 dirty, all exits 0, 17,154 passed, 173 slow, 446 at each ε, doctests. To that I add my own probes, traces and planted faults at the frozen head. The head is 508 commits behind main and does not hold PR 9707.

## Findings

1. **MINOR, DEMONSTRATED, sure. At the frozen head a boolean still computes `f64` meters many times.** `geom/src/carrier_speed.rs:299-303` (`curvature_hi_over`), called from `geom-brep/src/edge_wedge.rs:1048`, under `certify.rs:1040`.
   - I planted a log in every meter's compute and in `speed_pieces_by_span`, on every thread, for curves of more than 60 controls, and ran the sweep row and a planted ball ∖ stub. Computes / distinct curve values:

   | | ball ∪ rod | ball ∖ stub |
   |---|---|---|
   | `speed`, `f64` | 42 / 10 | 42 / 10 |
   | `accel_spans`, `f64` | 40 / 8 | 40 / 8 |
   | `speed_sup`, `Interval` | 4 / 4 | 4 / 4 |
   | held brackets filled | 4 / 4 | 4 / 4 |
   | net passes, `Interval` | 4 / 4 | 4 / 4 |
   | net passes, `f64` | 407 / 10 | 466 / 10 |
   | curves built, `f64` | 614 / 45 | 616 / 43 |

   - On ∪ rod, 40 of the 42 `speed` computes and all 40 `accel_spans` come from that one door, for 8 distinct curves, outside any session; ∖ stub's doors I did not trace.
   - The body's "25 / 25" and "17 / 17" are for base + PR 9707 at an earlier commit. The implementer's logs reproduce them (`ana.py` on `t2-*.txt`: `speed` 8/8), with the repeats moved to the uncached span speeds (49/8).
   - So the title and the body's first sentence do not hold on the tree the PR sits on. The filed row's "On main that is little" is likewise untrue for this tree.
   - No row sees it: the sweep row counts `Interval` passes on one thread.

2. **MINOR, DEMONSTRATED, sure. Nothing pins the loop's hold.** `geom/src/curves/periodic_nurbs.rs:470-481` (`reversed`) and `:447-455` (`held_brackets`).
   - Planted `brackets: self.brackets.clone()` in `reversed`, which hands a reversed loop the other loop's read: all 847 `geom` tests pass.
   - Planted a `held_brackets` that ignores the session: all 847 pass.
   - The existing rows cover `NurbsCurve3` only. The loop's older `scale` and `projection` cells are probably unpinned the same way; I did not plant those.

3. **MINOR, DEMONSTRATED, sure. The sweep is not complete, on either half of claim 8.**
   - *One half by another spelling.* `speed_between(c, a, b).1` and `window_speed(c, m, r).0` take 2 passes on a clamped spline and on a loop (probe). `window_speed`'s spline arm is `kind.range()` (`carrier_speed.rs:160`).
     - Readers of one half: `pcurve_cache.rs:8102`, `curve_face/carrier_distance.rs:807` and `:1024`, `pair_section.rs:4637`, `census/curved.rs:141`, `boolean/join.rs:1985` and `:2006`.
     - `curve_pair::Span::new` (`span.rs:747`) computes both eagerly, and seven `span.speeds().0` or `.1` readers take one: `curve_face/stretch.rs:150`, `cross.rs:1656`, `:1714`, `:2184`, `pose.rs:950`, `:1526`, `curve_face.rs:501`.
     - The body names only `turn_defect_speed_hi` and `_lo`.
   - *Doors that rebuild.* Only `read_brackets` on a bare `Curve3` or `LoopEdge` serves the hold. Probe: `read_brackets_noting`, `read_brackets_whole`, and `read_brackets` of `(Curve3, span)`, `Option<Curve3>` and `Vec<Curve3>` each build a new curve (3 passes where 1 would do). `topo/src/clearance.rs:6861` is such a door (`lift.brackets(curve.carrier())`), outside this boolean.

4. **MINOR, DEMONSTRATED, sure. `certified_traversed` needs a row, or should leave the PR.** `topo/src/props/quad_lane.rs:235-244`. Reverted to the pair read, the topo rows (19) and the sweep row stay green. The callgrind figures predate it. I did not check that its caller (`loop_winding.rs:524`) asks a meter at all.

5. **NOTE, DEMONSTRATED, sure. Size and memory.**
   - `PeriodicNurbs3<f64>` is 624 bytes at the head, one `OnceLock<Arc<_>>` more than the base (16 bytes by inspection; base not measured). `NurbsCurve3<f64>` (256) and `Curve3<f64>` (136) are unchanged.
   - A spline read at `Interval` keeps that copy and its meters for the life of the stored curve and every clone. A loop keeps three nets.
   - An `Interval` curve read again holds a second, equal copy of itself (probe).
   - Bounded and acyclic: the walk builds through `from_validated_parts`, with a fresh memo.

6. **NOTE, DEMONSTRATED, sure. What the sweep row does not cover.** `sweep/tests/a_ball_and_rod_boolean_reads_what_its_doors_keep.rs:73-90`.
   - Ball ∖ stub has no row (my planted run: 4 passes).
   - With the `Curve3::Periodic` arm reading afresh, the sweep row stays green; only the topo unit row holds that arm.
   - The count is the calling thread's.

7. **NOTE, BY-INSPECTION, likely. The counter counts more than its doc says.** `geom/src/curves/nurbs.rs:1766`, `geom/src/test_support.rs:26-32`. It counts every `speed_pieces_by_span` at a proving scalar, so also `length_upper_bound` and `span_speed_upper_bounds`, which are uncached. A certified reader of either on the main thread would redden the sweep row for another reason.

8. **NOTE, BY-INSPECTION, likely. Meeting main.** PR 9707's contact reader asks span speeds at `f64` (the tesslane row says so, and 4.0 × 10⁹ over 44 passes is the `f64` price), so the sweep row's ceiling of 4 should survive. No run reached it.

## Claims

1. **Held.** Each half is the old expression (`carrier_speed.rs:362-384`). I read all 26 call sites: `.0` became `inf`, `.1` became `sup`, none crossed. 19 are production code and 2 are inside `carrier_speed`, which gives the body's 21. The meters record and decide nothing (read, and grep). A session's `SymCounts` are equal for the half and the pair (probe). Not reached by a run: duals, `Probe`.
2. **Held, unpinned for loops (finding 2).**
   - Probe on `NurbsCurve3`: clones share. `map_points`, `insert_knot`, `refine_knots`, `elevate_degree`, `on_domain`, `knots_scaled` and both halves of `split_at` start empty, and their hold equals a fresh read bit for bit.
   - Probe on `PeriodicNurbs3`: the same for `clone`, `reversed` and `map_points`.
   - Both curve types have two construction sites behind every door. No `&mut self` and no `make_mut` on a curve.
   - Lift and transform by inspection.
3. **Held.** A session is never served the hold (pointer differs, value equal, cell unmoved), for a `Sym` curve and for an `f64` one. The note survives because `_noting` and `_whole` never read the hold: with an uncertified control, after a fill, the flag is set and `_whole` is `None`.
4. **Held, by inspection.** `bracket_read` is a function of the stored value at `f64`, `Interval`, `Sym` and `Probe` (`real.rs:2843`, `interval.rs:1328`, `sym.rs:5874`, `k_stats.rs:3335`). `Interval` also by run.
5. **Held but for size (finding 5).** `Debug` omits the cells. Neither type has `PartialEq`, `Hash` or serde. Eight threads get one pointer. "Not dearer under the workers" was not measured.
6. **Fell at the frozen head (finding 1); held for the `Interval` meters.** The counter counts passes, not meters (finding 7). The 19 % was not re-measured. `cg-after-minus-stub.log` reads 25,965,622,319, which is the table's 25.97.
7. **Held.** Red at the frozen head:
   - loop edge's carrier read afresh: topo 4 not 1, sweep 8;
   - length bound reads the pair: topo 2 not 1, sweep 8;
   - loop arm read afresh: topo 4 not 1;
   - sup read off the pair: `geom` (2, 0, 0);
   - session fills a clamped curve's brackets: `geom` red.

   The cut-count rows pin the contract. The session row reads the cells, as its neighbours do. `certified_traversed`: finding 4.
8. **Fell** (finding 3).
9. **The cell is a fair home; the way it is served is not.**
   - Holding the curve's `Interval` image beside its projection is right: they are two instances of "this curve at another scalar".
   - I would not have overridden one of three `Reads` methods on two types, with a hand-written field list on `LoopEdge`. The generic walk still rebuilds, so the hold works only for a caller who spells the read one way.
   - I would have made one named door, `Curve3::certified()`, called by the lanes, or put the hold inside the walk's own treatment of a carrier.
   - I would also have given `PeriodicNurbs3` one `Default` memo struct. It now lists three cells by hand in four constructors, which is exactly what finding 2's fault slips through.
10. **Mostly true.** Untrue or stale:
    - the title and first sentence (finding 1);
    - "On main that is little" in the filed row;
    - the body's sweep sentence (finding 3);
    - `geom/src/memo.rs:5` still says "a meter or its projection";
    - the `Curve3` and `LoopEdge` docs do not say that `_noting`, `_whole` and containers bypass the hold.

    The filed row's three options read true, and the functions I looked up exist. Commit `41872e5024` is as cited.

## Spec deviations

- Reported: no hosted CI; figures from `6949c1d259` with PR 9707; `certified_traversed` has no row; views not held (filed, P2).
- Not reported: findings 1, 2 and 3. Also the item stays `open` with no line saying what is left of it.

## Rubric

- **Idiom and structure: 3.** The cell follows the projection's pattern; the trait override and the loop's hand lists do not carry it.
- **Test quality: 3.** Four rows go red on the right faults; the loop's hold, `certified_traversed`, `f64` and ∖ stub have none.
- **Doc and comment honesty: 3.** Careful about its tree in the tables, wrong in the headline.

## What I did not run

- The suites as they stand, and anything on a merge with main (it conflicts).
- Callgrind, or any release build.
- The `Probe` feature, `Sym<Interval>`, duals.
- A plant on the loop's `scale` and `projection` cells.
- The ε rows.

Two things to disclose: one `git show --stat` printed a commit's author header, which I did not use; and my scratch is in `/root/.local/share/cad-work/sect-respline/review/` (`mut.out`, `trace-*.log`). The tree is clean at `bff4d9fb380`.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8.

- **(matters most) Q1/Q7, sure.** `geom/src/scalar_lift.rs:468-482`, `geom-brep/src/props/mod.rs:440-468`. Two overrides of `read_brackets` stand beside a default walk that does the same job without the hold. `LoopEdge`'s restates its derived walk field by field. The class: any record that derives the map over a carrier.
- **(matters most) Q1, sure.** `periodic_nurbs.rs:193-195`, `:321`, `:480`, `:507`, `:526`. The third cell written by hand in four constructors and a `Debug`. `NurbsCurve3` has one `Memo` with one `Default`.
- **Q3, sure.** `topo/src/props/quad_lane.rs:2609`: `b > 0.0` is close to a codomain assertion; `b == bounds[0]` does the work.
- **Q3, likely.** The sweep row's `(1..=4)` cannot see a pass moved to a worker, or a drop to fewer than four.
- **Q4, sure.** `geom/src/memo.rs:1-6` lists what a spline remembers and was not touched.
- **Q5, likely.** `speed_range`'s new paragraph is headed "For a reader of both" and then addresses the reader of one half. "First read" is true only outside a session.
- **Q5, likely.** `nurbs.rs:226`: a 2-D curve's memo carries a cell typed `NurbsCurve3<Interval>` that is "never read". It follows `projection`, and it is odd in both.
- **Q6, sure.** The 19 % and 15 % have nothing that takes them again, and the body does not say why they can have neither a row nor a register.
- **Q6, likely.** Leaving `speed_between` and `Span::new` unswept is a narrowing with no row under `work/`.
- **Q2, unsure.** `nurbs.rs:258-262` says "Test builds only" over an item also built under `test-support`. The two counters sit under two different cfgs.
- **Q7, unsure.** At `Interval` the read copies the curve to hold it, where the record is its own read.
- **Q8, likely.** `Memo` now has seven cells of three kinds (meters, a scale, two images) under one doc line.
