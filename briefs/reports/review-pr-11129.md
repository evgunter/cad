# Review of PR 11129 at 4701258a (base c334245e)

**Verdict: APPROVE-WITH-FIXES.** The gate does what the PR is for. No joined planar rest came out as a cracked body at the head, over about 4,200 grid cases and the hand-made ones. One class of sound result newly refuses, and a tested change of one match arm restores it (F1). No silent wrong answer beyond the documented "not yet" ones, so I sent no early message.

My rows and probes are on `scalar/review-an-op-joins-two-pieces` (ca482210): three rows appended to `crates/sweep/tests/an_op_never_joins_two_pieces_that_rest_on_each_other.rs`, one of them red at the head on purpose (F1), and the probes in `crates/sweep/rprobe/`.

## Findings

**F1. MAJOR by the brief's measure (nothing sound may newly refuse), narrow in reach. DEMONSTRATED, sure.**
Two round-sided faces that stand apart sideways, with planes opposed and in band, refuse `JoinedRestUnread`. The base builds them and the bodies validate.
- Where: `crates/topo/src/census.rs:9459`, the `DoorOne::Undecided(why)` arm of `opposed_rest`. It asks only `lane.declared_overlap(.., InBand, ..)`, and any `Err` becomes unread. `opposed_area` (`census.rs:9898`), for decided carriers, also falls back to `face_interiors_meet(.., Facing::Opposite, ..) == Ok(false)`. This arm has no such fallback.
- Evidence: my gap probe (gaps in multiples of ε) has base `Ok` and head `JoinedRestUnread` on 15 cases at ε=1e-9, 15 at 1.37e-12 and 20 at 1e-6. All are disc or half-disc pairs that share no area, about 0.02 or more apart sideways.
- Row: `two_pins_apart_with_planes_in_band_are_joined` (a block cut by two pins). Red at all three ε.
- Fix I tested:
```rust
match lane.declared_overlap(body, fa, body, fb, CarrierPremise::InBand, band) {
    Ok(ChartOverlap::Empty) => None,
    Err(_) if matches!(face_interiors_meet(body, geo, fa, fb, Facing::Opposite, band), Ok(false)) => None,
    Ok(ChartOverlap::PositiveArea) | Err(_) => unread(RestUnread::Carriers(why)),
}
```
- With it the row is green at all three ε. On a 160-case subset of the gap probe, 20 false refusals build and nothing else changes. All 8 PR rows still pass at 1e-9.

**F2. MINOR. DEMONSTRATED, sure.** The PR's row `a_joined_pair_that_is_not_read_refuses_as_unread` (test file, line 273) fails at ε=1e-6 and at 1.37e-12, with or without the F1 fix. Its sliver is a fixed 5e-9.
- At 1e-6 the op returns `Ok`. At 1.37e-12 it returns `TouchesItself`, which is right for a sliver that wide.
- CI and nightly run tests with `CAD_TOLERANCE_EPS` set. I did not check whether this file is in those runs.
- Fix: scale the sliver by ε, or gate the row on the default ε.

**F3. MINOR. DEMONSTRATED, sure.** Two lineage steps of `CameFrom` (`crates/topo/src/boolean/ops.rs:7705`) are pinned by no row. With substitution or parting removed, all 8 PR rows pass, yet the op returns a cracked body as `Ok`. My rows kill both mutants and pass at the head:
- substitution: `a_seat_merged_with_a_flush_bridge_still_refuses`
- parting: `a_seat_parted_along_a_tunnels_edge_still_refuses`

**F4. MINOR. DEMONSTRATED, sure.** For an unread pair, the first half of the recourse does not work. In the PR's own case (sliver 5e-9, also at 2e-9), "unite the resting pieces first" itself refuses `Escalated`. Both refusals share `JOINED_REST_RECOURSE` (`crates/topo/src/boolean/mod.rs:4332`). In F1's case there are also no resting pieces to unite. Suggest the unread refusal gets wording of its own.

**F5. MINOR. By inspection, sure.** Three citations point to a missing file: `work/scalar/a-cut-by-a-curved-seat-keeps-its-two-faces-held-apart-by-the-record.md`. At this head it is under `work/seal/`. They are `crates/topo/README.md:780`, `ops.rs:7833` and test line 314. The PR body says the row's copy is on `scalar/orchestrator`, so merge that first or together. `work.py lint` passes and does not catch it.

**F6. NOTE. DEMONSTRATED that it is unreached.** The remerge step of the lineage was never reached by any probe of mine, and no PR row fails when it is removed.

**F7. NOTE.** Four more mutants survive the PR's 8 rows:
- the hold step: it also changed nothing in my flush and grid probes, although it ran there;
- cut-in divisions: by reading, these divide only sphere faces, so they are likely equivalent for planar pairs. The ball row therefore does not test the lineage of a cut-in seat face;
- the gate call in `finish_fallback` (`ops.rs:10241`): by reading, likely equivalent, since the solids a kept operand brings stay apart. Unsure;
- the remerge step (F6).

The mutants that turn off the whole check, the divisions, or the assembly/void fallback call (`ops.rs:9869`) are killed.

**F8. NOTE, not this PR's.** Clippy on `topo` as I first ran it fails on `f64::hypot` at `crates/topo/src/chart_region.rs:2580` (disallowed method, denied). The line is in the base, not in this diff. CI gates that lint through a separate step, which I did not run.

## Claims

1. **An op refuses to join two planar pieces at rest, recorded or not: held** for all I reached.
   - Grid: 9 × 9 shapes, 13 offsets, 4 tools (cavity, through, two clamps), ε=1e-9. Every pair sharing an area refuses, or, where recorded, builds and validates.
   - Also held: seats turned to 3 angles, an operand that is itself a result, n-ary union and subtract, posts, slabs, three-part tools.
   - Known gaps confirmed: the curved seat, and pieces overlapping by 1e-6 at ε=1e-9, still return a cracked `Ok`, as the README's *Not yet* says.
2. **The lineage finds the faces: held** where reached; see F3, F6, F7.
3. **Nothing sound newly refuses: falsified** in band (F1). Elsewhere it held: none of the 3,588 grid cases I could compare changed from `Ok` to a refusal. Point and line touches still join, and two solids that stay two still build.
4. **The recourse works: held for `TouchesItself`** (uniting first, in both orders, on all three seats, then the op builds and validates; joining to one bar builds). **Falsified in part for `JoinedRestUnread`** (F4).
5. **Refusal of the base copy: held by reading only.** `finish_completed` copies the same body and refuses with the copy's reason. Not exercised.
6. **`AtRestPolicy::at_base` replaces `roles_at_base`/`claim_at_base` unchanged: held by reading.** Same copy, selection and walk. I did not compare decision logs.
7. **Scalars agree: held.** f64, Interval, Dual64, Dual<Interval> and Sym<f64> give identical answers on 3 seats × 6 ops.
8. **Cost: no measurable change.** A plate with 0/10/20/40 pins united with a lid takes 25 ms/0.51 s/0.86 s/4.5 s at the head and 25 ms/0.41 s/0.87 s/4.8 s at the base (single runs).

**Not settled:** a tool with some rests recorded and some not. I tried to build one, but `record_at_rest` recorded none, so the group fold with mixed records was not reached.

**Changed error kinds:** 74 grid cases moved from `LineWedges` to `TouchesItself`. That is the more accurate name.

## Style
Exercised: Q1 (one idea, one home) and the accuracy of the prose. I did not work through Q2–Q8 one by one.
- **Q1, MINOR.** `OpposedArea` (`census.rs:9882`) and `JoinedRest` (`census.rs:9321`) nearly repeat each other and `CandidateRead`. `RestUnread` (`mod.rs:4338`) stands beside `UnreadOf` (`census.rs:8815`) for the same question. F1 comes from this: two arms answer "do these share an area" with different fallbacks. One helper for both would fix it at the root.
- **Accuracy, MINOR.** `crates/topo/README.md:775` says the gate "asks each flat pair of them itself". Only opposed pairs are asked; aligned ones pass.
- **NOTE.** `CameFrom::of` is called at three sites with near-identical arguments, and nothing makes a new exit call it.
- **NOTE.** The curved-pin row pins a cracked body as a returned result. It will have to flip when the curved seat is fixed, and should say so.

## Executed
- Probes at head and base: grid, gaps, hand cases, spline rim, scalars, cost, recourse. The mutants ran against the PR's rows and mine.
- The PR's file plus my 3 rows at ε = 1e-9, 1e-6 and 1.37e-12. At 1e-9, 10 of 11 pass, only F1's row red, and all 11 pass with the fix.
- `cargo doc -p topo` with broken links denied and the private-link lint allowed: pass.
- `python3 scripts/work.py lint`: pass.
- Clippy on the `topo` library, all features, `-D warnings`, the disallowed-method lint reduced to a warning: pass.

**Cut short by time limits**
- Grid at base: 3,588 of the head's 4,212 rows compared. The grid ran at 1e-9 only.
- Gap probe: 353 rows at 1e-9, 356 at 1.37e-12, 607 at 1e-6, all partial.
- Spline rims: 11 rows. Eight cracked on the base and refuse `TouchesItself` at the head; the other three are unchanged. The stacked-pieces part was never reached.

**Not done:** the fast sets, demos, the doc-gate script, clippy on tests or other crates, the bindings, an imported operand, placed doors. `split` was read only (it never joins). Hosted CI not looked at.

**Deviation from your rules:** I built the `sweep` probes at cargo's default job count, not `CARGO_BUILD_JOBS=1`. Nothing ran out of memory. I also ran most builds in the foreground, and one probe run overlapped a build. The cost timings are single runs on that machine.

## Deviations judged
Leaving curved pairs and overlapping pieces out is acceptable: both are marked *Not yet* beside the rule, and curved pairs are passed by, not refused. F5 needs settling for the first link to work.

**To merge:** F1 and F2 fixed, F3's two rows taken, F4's wording, F5's path. The rest is optional.
