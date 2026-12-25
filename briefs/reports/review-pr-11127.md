# Review of PR 11127, a point is placed on a face by values

Frozen head `60d581d0586`, base `2101dde5528`. FULL review.

## Verdict: APPROVE-WITH-FIXES

No silent wrong answer found. One MINOR has to be fixed before the merge: broken doc links. The rest are tests, tracker and prose.

## Findings

**1. MINOR, DEMONSTRATED, sure. The trait split breaks seven doc links.** `within_band`, `chart_arm` and `ROUNDED` are now items of `ValueLanes`, and rustdoc does not resolve them through the subtrait ("the trait `ScalarLanes` has no associated item named ..."). The sites:
- `crates/geom-brep/src/curve_face/pose.rs:17`
- `crates/topo/src/bound_side.rs:1445`, `:1463`, `:1468`
- `crates/topo/src/clearance/part_distance.rs:3952`
- `crates/topo/src/one_record.rs:393`
- `crates/topo/src/props.rs:10150`

To reproduce: `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --no-deps --document-private-items --keep-going -p geom-brep -p topo`. My run printed 39 unresolved links. The other 32 do not name the lanes; those I read name items gated to test builds, which I had not enabled. I did not run `scripts/doc-gate.sh` itself or the base. Plain prose with the same old name: `geom-core/src/real.rs:2769`, `geom-core/src/value_view.rs:299`.

**2. MINOR, DEMONSTRATED, sure. The two `compile_fail` rows no longer pin the bound that `topo` uses.** They moved to `ValueLanes`, and `ScalarLanes` has none. Mutant: `Bounds` added to the `Value` bound of `ScalarLanes` and of its blanket impl, which gives every generic caller a bracket on `T::Value`. Both doctests stay green (2 of 2). The source gate `bounds-allowlist.sh` does go red on it (UNMARKED, `within_band.rs:690` and `:692`), so the guarantee still has a holder, but not the one its doc names. The sentence "It hands out no bracket" on `ScalarLanes` has no row.

**3. MINOR, BY-INSPECTION, sure. Claim 1 is not literally true at `Sym`, and the body does not say so.** The base read a swept witness again at an angle entered by `T::from_computed`, at `Sym` an opaque unknown. The head hands out the sweep's own point, whose angle entered by `from_place`, a node that carries its number (`ruling.rs`, `cell_end`; `sym.rs`, `from_place`). A reading over a parameter box may read a place as its point, and not an opaque value. I think the head is right (it is DL5.2's place row). I saw no difference at `Sym<f64>` or `Sym<Interval>` with literal inputs. Over a parameter box it is **not settled** (finding 7). One sentence in the body would do.

**4. NOTE, DEMONSTRATED, sure. At `DualInterval` some margins move, to the right value.** 12 of 23,880 placements differ (8 at ε 1e-6, 2 at 1.37e-12). All are the loft's, escalated on `ContainRead::SplineClear`, with the same outcome and log and tighter ends. Example: `lo` 9.99978849938131e-9 on the base, 9.99978960354213e-9 on the head. The head's output is `Interval`'s byte for byte; the base's was not. The base's wider enclosure could in principle have read a point near the escalate edge differently from its base scalar.

**5. NOTE, BY-INSPECTION, sure. The tracker is untouched.** The diff has no file under `work/`. The unit's row is still `open`, and `a-place-read-inside-a-reading-held-at-t-needs-the-reading-on-the-value-channel.md` still says that `Cell::chosen` is the one entry left in `ruling.rs`.

**6. NOTE, BY-INSPECTION, likely. One selection still gathers `AsStored`, with no row that owes it.** `containment.rs` `point_in_loop_projected` (about `:1886`) returns a `LoopContainment`, a selection, and reads at `T`. By `read_as.rs`'s own module doc it belongs to `AsValue`. "Not done" names `solid_contain`'s walk, which calls it, but `point_in_loop` (`:1864`) goes through it as well. I found no wrong answer from it.

**7. NOTE, DEMONSTRATED on both trees, unsure, not this PR's.** A Boolean at `Sym<Interval>` with one operand's radius or place given by `Sym::param_over` (half-width 1e-6 and 1e-4) panics in `k_stats::replay_or_derive`: "a held value differs from the one derived again". That assertion is compiled in only under test or `read-pins-testing`. It may be my fixture. Reproduce with probe pairs 9 and 11.

## Claims

1. **Held where run, with finding 3's exception by construction.** Outcome and log (predicate, sign, role, escalation names, mark count) are identical on both trees:
   - *Placements*, 23,880 over 13 bodies (box, turned rod, wedge, frustum, part cone with its apex, ball and part, torus and part, apple, lemon and part, loft), each point also moved off by 0.4, 3 and 40 times the zero band and by 1 cm: `f64`, `Interval`, `Probe` and `Sym<Interval>` complete. `Sym<f64>` agrees on 20,524 lines, then both trees were killed at the same line (exit 137, probably memory, one long session); most of the loft is missing there.
   - *Booleans*, 10 pairs, subtract and intersect: identical at `f64`, `Interval`, `Dual64`, `DualInterval`; at `Sym<f64>` and `Sym<Interval>` 9 of 10 (the loft pair hit my 200 s cap on both trees). Not run at `Probe`.
   - The log I compared carries **no margins of decided verdicts**. Margins were compared only where a refusal states them. Your log comparison is what covers the rest.
2. **Held on placements.** On the head, `Dual64`'s whole output is `f64`'s byte for byte and `DualInterval`'s is `Interval`'s, at the default ε, 1e-6 and 1.37e-12, with non-zero tangents on bodies and points. The one arm where a dual answered otherwise before is finding 4, and the head is the right one. In the Booleans a dual's outcome differs from its base's on four pairs (rods crossing, rod and ball, walls touching, loft), each a dual refusal that the base tree gives too.
3. **Held, by inspection.** `SectionComponent::witness` goes to branch matching (already on values), to the `f64` march by `seeds()`, and to the guard. `Component::witness` and `Touch::at` go only to `place`. The door hands back keys, `MarginDiag` and a foot's `uv: (f64, f64)`, as before. I found no reader that re-enters one. The `from_computed` gate passes with 6 owed.
4. **Held, but for finding 6.** The census' cuts are `AsStored`, rightly. I found no reading that gathers one part at `T` and another at `T::Value` and compares them.
5. **Held.** `Held::check` already returned early off an analytic surface and without debug assertions, so no row lost it. The mutant "across" below shows that it still fires, at a dual too.
6. **Held.** At a scalar that is its own value, curves and surfaces are borrowed, and `region::boundary` cloned each carrier before too. `CycleSides` still holds its region between points. `trimmed` built the region for each point before as well. User time of the placement probe (opt-level 1, three runs each): `f64` 1.91 to 1.94 s on the base, 1.88 to 1.92 s on the head; `Dual64` 1.95 to 1.98 s against 1.90 to 1.92 s. No slowdown.
7. **Held on access, not on the pin** (finding 2). `ValueLanes` is sealed, and the blanket impl leaves no room for another `ScalarLanes`.
8. **Held.** The new row goes red with a dual's witness not placed (`FallbackExtentUnsupported`) and with it placed across the axis. The second goes red on the premise's debug assertion, not on the verdict. `chosen_rows` held two readings to each other; one is gone, so nothing is left without a holder.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The two that matter most are marked (*).

- (*) **The new row does not assert its premise** (Q3, likely). It is about a dual *placing* a swept witness, but asserts only the outcome. If a later claim of the certificate clears the loop first, it stays green and tests nothing of this change. `sweep/tests/a_loop_past_an_open_wedge_is_out_at_a_dual.rs:125`.
- (*) **Three suffixes for three different things** (Q1, Q7, sure). `_as` is generic over how the body is read, `_by_value` takes a point already at `T::Value`, `_decided` also returns the margin. They stack: `curved_face_containment`, `curved_face_placement`, `curved_face_placement_decided`, where the last now also takes a value point without saying so, unlike `contfp_decided`, which takes a `T` point. `held_by_value` and `placement_by_value` differ by the premise check, which neither name says. `contain.rs`.
- **`check_held` repeats `Held::check`'s two early returns** (Q1, sure). It avoids copying a spline surface at a dual, but no comment says so, and the rule "analytic only" now has two homes. `contain.rs`, `held.rs`.
- **`SectionComponent::witnessed` and `closed_form` differ only in the witness's scalar** (Q1, likely). `cones.rs` builds closed-form touches through `witnessed`, whose doc says "as the ruling sweep hands it out". `pair_section.rs:1300`.
- **`edge_cover_as` restates `edge_cover_linked` and `edge_cover_of`** (Q1, likely): ends, `Scaffold`, span, in the same order, now in two places. `cover.rs`.
- **`# Errors: As [x]` blocks on every `_as` twin** (Q2, unsure) are longer than the functions' difference.
- **The name `ScalarLanes`** (Q5, unsure) now belongs to a trait with no methods, and the one with the methods is `ValueLanes`, although a dual implements it too.

## Executed

- Probe `placed_by_value_probe` on both trees, own target directories, dev profile at opt-level 1 with debug assertions. Placement also at ε 1e-6 and 1.37e-12 for `f64`, `Interval`, `Dual64`, `DualInterval`; five Boolean pairs at those ε for `f64` and `Dual64`: all the same.
- The new row alone, green, and two mutants of `ops::place_witness` at a dual, both red. The `Bounds` mutant of finding 2.
- `work.py lint`: ok. The scripts of `scripts/gates`, less `build-default-env-agrees` and the `fast-set*` ones, each capped at 40 s: all pass, but for `view-cache-agrees.sh`, which hit the cap with no output (**not settled**).

## Not executed

- The suites of `topo`, `sweep` and `geom-brep`, the repository's slow rows, clippy, `doc-gate.sh`, hosted CI. I started the full test build and stopped it for the narrower probe, so **no slow row of the repository was run**.
- A dual whose witness lies in a face or on its boundary. The body lists it as to come.

The probe is on `scalar/review-a-point-is-placed` (`12452e3c08f`), with a `required-features` entry in `sweep/Cargo.toml`. After the runs I only reformatted it and edited its doc line, and did not build it again.

## Deviations

- Disclosed: `ScalarLanes` parted in two instead of a per-scalar door. Better than the brief's fallback, and argued well; it owes findings 1 and 2.
- Disclosed: the readers outside the door stay at `T`. Owes a tracker row (finding 6).
- Silent: the witness's angle at `Sym` (finding 3), and no tracker change (finding 5).
