# Review: PR 10894 at frozen head 6e67de5c895 (base 39ec918e1e5)

**Verdict: APPROVE-WITH-FIXES.** The code change does what it says. No verdict, margin or built body moved in any comparison that I completed. Before merge: the red gate (1), `read_cells`' exemption from the marker (2), and the parallel-axes text in the P2 row (3).

My rows are pushed on `scalar/review-reach-on-values`, on the frozen head, no trailers:
- `cb929b0d75`: two test rows.
- `315c928185`: the gate change of finding 2.

I read the PR body and, near the end, the implementer's results comment on the PR. My runs were done before I read that comment, except the full gate run.

## Findings

**1. MAJOR (a red gate, and small) · DEMONSTRATED · sure.** `scripts/gates/escalation-question-marks.sh` fails at `crates/sweep/src/blend/reach.rs:3924` (`sheet_clip(body, face, sheet?, band)?` in the image closure). I ran the other 83 gates (every `.sh` but `lib.sh`, no self-tests) and they pass. The implementer already has this one and holds a rewrite. The `?` is on an `Option`, so no band refusal is lost.

**2. MINOR, but it decides whether the PR waits for Ev · DEMONSTRATED · sure on the facts, likely on the reading.** `read_cells<T: ScalarLanes> where T::Value: Bounds` (`reach.rs`, `read_cells`) decides and brackets on one scalar with no marker.
- The new doc on `Bounds::on_value` (`real.rs`) says that such a clause "is no seam of its own and carries no marker". The scope rule above it says that a bracket read in code that also decides needs a marked entry. So the sentence is an exemption from that rule, and it binds later code.
- I planted two unmarked functions, and `bounds-allowlist` and `sole-bounds` missed both:
  - `fn f<T: Decide>(..) where T::Value: Bounds`;
  - `impl<V: Decide> BracketHalf<V>` whose `run` says `where V: Bounds`. This is a second unread shape: the impl header and the method clause are two records. The gate's new comment does not name it.
- **The gate can read the first shape cheaply.** My commit adds 5 lines: a `T::Value` target with a bracket door counts where `T`'s own group holds another bound. It fires on `read_cells` and nothing else (489 sites become 490), and the gate's self-test passes. `read_cells` must take its struct whole, because the destructuring pattern's `{` cuts the record. It then carries the existing `blend` marker.
- My commit does not close the second shape and plants no self-test case for the first.
- **Is it a new seam?** I think not. It is the M5 PR 12 blend seam, the same readings respelled. With the marker and without the exemption sentence, nothing here is Ev's. If the sentence stays, I would ask Ev.

**3. MINOR · DEMONSTRATED · sure.** In `a-cone-pairs-crossing-is-stored-...md`, the "Parallel axes" bullet under "To settle" describes a case that does not exist.
- *Cone and parallel cylinder:* a shared tangent plane needs `n·a = −sin α` and `n·a = 0`, so there is none. The unchecked third condition `n·(c − apex) = ∓R` has nothing to apply to. Over 20 000 random cone and cylinder normals, the least sine of the angle between them was `sin α`.
- *Two cones on parallel axes:* a shared tangent plane needs equal half-angles, and the two rulings in it are both the projection of one direction, so they are parallel. They coincide or never meet, so no isolated crossing exists.
- *What may be real* is conditioning near parallel, where `p` and `q` divide by `|a × b|²`. I did not measure that.

**4. MINOR · DEMONSTRATED · sure.** The PR's row `at_a_dual_the_reach_reads_its_bases_verdict` would not have caught the old code. On the base, the dual's verdicts already equal `f64`'s in all 116 of my cases, which include its two shapes. It pins only a clear and one refusal. My first row pins seven endings (clear, bound, crossing, in band, wholly inside, work run out, consumed), and my second pins the tangent of a fillet that consumed a slot. **Mine are also green on the old code**: they pin the guarantee, not the change. What holds the change is the type of `Cell::new` and the `from-computed-sites` gate.

**5. NOTE · DEMONSTRATED · sure.** The bound `T: Real<Value = T>` on `box_corner` and `Cell::new` is held by nothing. With both loosened to `T: Real`, the three bracket and re-entry gates stay green. I did not compile that mutant. A compile-fail row would need a public door, so the doc may be all there is.

**6. NOTE · BY-INSPECTION · likely.** README DL5.3 says that code reached through a dual's value "returns a selection and no `T`, by its return type". `Consumed<T::Value>` still carries `rings[].depth`, a number. After `verdict` nobody reads it: `consume::plan` uses only the ring key, the faces, the creases and the refusal. Dropping it there would make the type say what the prose says.

**7. NOTE · BY-INSPECTION · sure.** `box_corner`'s doc says that the boxes read "cover the face or the edge wherever they are cut". `leads_to_floor` also reads zero-size cells at a piece's middle, which cover nothing. They choose only between `ReachSpent` and `FaceClearance`, and that function's own doc says that the answer varies with depth. So the refusal's name, and the margin it tells, do depend on where places stand, as they did before.

**8. NOTE · BY-INSPECTION · likely.** The ruling-sweep row is P1 and says that `RuledCone::crossing` "leaves this path first". That is the other new row, which is P2. The P1 therefore waits on a P2, and the front matter does not say so.

**9. NOTE, not this PR's · DEMONSTRATED · sure.** One refusal can hold a great deal of memory at `Sym`. The wholly inside void peaks at 8.0 GB on both sides. Two facing bands that overlap by `1e-3` died under my 9 GB cap on both sides. I only skimmed `work/` and saw no row for it.

## Claims

1. **What leaves is a selection: held**, with finding 6. Margins end in the refusal's payload. `depth` is compared inside `read_cells` and never after.
2. **At a dual the answer is its base's: held.**
   - 116 cases at `Dual64`, every size seeded: reach, fillet and chamfer answers equal `f64`'s in full, on head and on base.
   - The `Dual64` bodies, tangents included, have the same `Debug` hash on head and base wherever one built.
   - Volume derivatives match central differences at `1e-4` and `1e-5` for 9 fillets, 3 of which consume a feature. The gap is at most about `1e-9` at the first step and `2e-11` at the second.
   - Two chains meeting at a corner have no closed-form volume, so for them I have the hash only.
3. **`on_value` widens nobody's reach: held for the door.** Code over `Decide` alone, over the half's bound alone, or with a strengthened clause on `run` does not compile. The clause itself is finding 2.
4. **The corner is a place: held for the verdicts I ran.** A place is its own unknown to the identity test, as a computed value was. The new identities are those where two corners are the same number, and those are true. No answer moved at `Sym<f64>` or `Sym<Interval>` in the cases below. The margin and the refusal's name depend on the cells (finding 7).
5. **`f64` did not move: held**, 116 of 116, bodies included. Times below.
6. **The walk's own words: held by reading.** Floor before cap and the one closure are unchanged. `CellAt` is needed only because of the gates: `T: Bounds<Value = T>` type-checks in a small function of mine, but `sole-bounds` then calls the marker stale; a `where T: Real<Value = T>` clause makes `bounds-allowlist` ask for a marker. Its doc gives neither reason.
7. **The two rows:**
   - The closed form holds on my own pairs: about 20 000 cylinders, 19 600 cones and 17 900 spheres, worst error `1.3e-13`, near-degenerate ones left out.
   - The parallel case is finding 3.
   - The run at `Dual64` reproduces on my own fixture, the rod on the other side of the cone: three operations build at `f64` with a vertex at the node, and all three refuse at `Dual64` with `Carry(NoLane { scalar: "dual" })`. P2 follows.
   - Of the ruling-sweep row's reader trace I checked only `section_cert.rs`.
8. **The tests would have caught it: not by a test** (finding 4). Putting `from_computed` back in `box_corner` turns `from-computed-sites` red twice.

**Times**, least of repeated runs, opt-level 1, base → head:

| Case | `f64` reach | `Dual64` reach |
|---|---|---|
| slot consumed | 61.8 → 62.6 ms | 334.7 → 62.0 ms |
| slot crossing | 6.10 → 6.13 ms | 24.8 → 6.1 ms |
| two bands at the limit | 49.3 → 49.6 ms | 211.7 → 64.8 ms |
| four-edge rim, clear | 82 → 90 µs | 161 → 142 µs |

`f64` is level within about 1% on the long cases. The projection costs a few µs on the shortest. The dual is 3 to 5 times faster where cells are read.

## Style

Questions exercised: Q1 to Q8. The first two matter most.

- **Q1, likely.** `bracket_half::UnderTheTier` and `certify_half::UnderTheTier` are the same wrapper under the same name, one per half. A third half would make a third copy.
- **Q7, likely.** `CellAt` is a parameter that never varies: every call passes `Cell::new`. A reader will look for the second value.
- **Q1, unsure.** `Stretch`, `StripCore` and `Unclear` are projected by hand, field by field, while `Bound` and `SheetFn` beside them derive `MapScalar`. The struct literals are exhaustive, so a missed field cannot compile.
- **Q7, unsure.** `sheets` is a second list kept in step with `reaches` by order and zipped. It exists only so that `sheet_clip` can read at `T`.
- **Q8, likely.** `band_reach`'s second half is now a separate function of several hundred lines, with `T::Value` on most signatures. The split is a good one, and the module header does not mention it.
- **Q4, likely, older than this PR.** The blend entry in `bounds_allowlist` lists six files, and `reach.rs` is not among them.
- **Q2, sure.** The `on_value` doc's last paragraph explains a gate's blind spot in a trait's API doc.

## Executed

- One probe suite built on both sides in separate target directories. The first builds shared one directory and could have mixed, so I discarded them.
- Full answers and body hashes compared: `f64`, `Dual64`, `Interval` and `Interval` with a widened size, 116 cases each; `Dual<Interval>`, 113 (I stopped the base run there).
- At `Sym` a chosen few, one process each: 9 with parameters, 8 over `Interval`, a handful with literals.
- Both of my rows (green), the 4 new doctests (pass), the timing, the closed-form check, the cone and rod run, eight compile attempts on the door, the planted gate shapes and `work.py lint`.
- `cargo check -p sweep --tests` on my branch: clean.

## Not executed

`sweep`'s fast set (as told), clippy, the doc gate, `editor-core`, the demos, and any hosted CI. `Sym<Dual64>` cannot finish a body, so it is covered only by the doctest. My two rows ran as their own test target; inside `tests/all.rs` they are only type-checked.

## Deviations

- *Leaving the two marks in `ruling.rs`:* better than the brief, since the row's premise was wrong, and it is scheduled in two rows.
- *Not marking `read_cells`:* disclosed and not scheduled (finding 2).
