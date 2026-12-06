# Review: PR 8365 `boxfinish/arc-turn` at the frozen head `f2cdf11e5c` (base `2247d94daf`) — the ONE report; it replaces the one on `184a705963`

## Verdict: APPROVE-WITH-FIXES (no MAJOR)

Rests on: the hosted gate on this SHA (green, step level below); my `f64` differential and symbolic counts, base against this head; 14 mutants over the `profile` + `sweep` fast sets; the re-cut claims read on this tree. Not run by me or by the hosted run: the Python suite, the sym instrument, the viewer app row (all skipped by the filter), editor-core's digest suites, the nightly slow set, the tour.

**Hosted, run 47573510414 (`pull_request`, head `f2cdf11e5c`): success.** `change filter` ok. `lint`: tracker lint, the self-tests, ruff, actionlint/shellcheck, gates, rustfmt, clippy `--all-features`, the doc gate's rustdoc pass — all success. `test (kernel)` and `test (app)`: build, "the tests this diff adds or edits", default-ε test, the 1e-6/1e-12 step, the slow-set step, doc-tests — all success (2 steps skipped in each). `demos (tour + wild)` 12/12, `mesh budget` 11/11, `gate ok` success. Skipped by the filter: python suite, viewer app feature, tools, sym instrument, corrupt input, step fixtures, interval.

## Findings (ranked)

**MINOR**
1. **3′: the hit list lacks a production reader that takes `abs` off a classified arc's sweep.** `profile::validate::loop_orientation`: `let theta = g.arc.sweep; … perimeter + g.arc.radius * theta.abs()`, inside `SegKind::Arc(g)` with `g.turn` in hand. It is the lever of the `loop_orientation` margin, and at `Sym` it is the opaque `abs` atom the body says the unit removed. What the list's pattern could not match is an ALIAS of the sweep (`theta`); my grep keyed on aliases and on comparisons found this and nothing else in production code of `profile`, `sweep`, `editor-core`, viewer, pncad, demos. Each of the list's own dispositions checks out (`mate::reach`, `loft::segment_pieces`, `seg::classify`, `placed_segment_spec`, `turn_past` read `Arc2::span(turn)`; `skin::segment_curve` and the viewer flattener read turn-less arcs; the rest are `cfg(test)`). DEMONSTRATED (grep + read). sure.
2. **4″: the debug check the ruling owed is absent, and the body gives no reason for it** (it says only "No run-time check was added" beside the public-field deferral). Where a `(arc, turn)` pair is assembled, and how the two agree:
   - `seg::classify`: turn = decided sign of `sagitta(tan(Δθ/4), len)`. Agrees with sign(sweep) by ARGUMENT, not by one decision: it needs |Δθ| < 2π, which `sweep_range` decides under `Decide` and nothing decides under `ByConstruction` (a constructed +3π would read `Cw` beside a positive sweep). Convention there, resting on the lattice lowering `4·atan x`.
   - `seg::full_turn`: turn = decided sign of `2r·Δθ/2π`, so it is the sweep's sign only for a positive radius; `check_carrier` runs after, and not at all under `ByConstruction`. Convention on the radius.
   - `Traversed::backward` (both reversed), `half_turn` (one match feeds both), `continued` (`cosurface` refuses unequal turns): by construction. `Traversed::part`: the caller's `arc.sweep * (f₁ − f₀)` with increasing fractions: convention.
   - `blend_arcs`, `lift`, the value channel's point mint: carried.
   A check at the two classifier sites is writable without a decision (the sweep's bracket on one side of zero, as `loft` reads `structure_bracket`), and would not fire on a decided input: a product decided positive with the chord positive forces `tan(Δθ/4)`'s box, hence the sweep's, off zero. It WOULD fire in the `ByConstruction` cases above, which is the kernel-bug case a `debug_assert` is for. A check spelled as a band decision of the sweep would fire on valid input (a long chord with |Δθ| under ε has a decided sagitta). BY-INSPECTION. likely.
3. **The class sweep's unstated blind spot: a `Sign` as a tuple-variant payload** (14 in `crates/*/src`; the body's blind-spot paragraph is unchanged). Re-checked on this head: `geom_brep::props::curved::MaterialSign::Encoded(Sign)` ("Definite (`Positive`/`Negative`) by construction … the `Zero` arms refuse typed before a sign is minted"); `curve_face::composite::walk::Reading::Past(Sign)`, built only from `Positive | Negative`, and the `left`/`far: Sign` parameters it feeds. Candidates by doc only: `sym::report::ShapeOutcome::Definite(Sign)`, `k_stats::SampleOutcome::Definite(Sign)`. Out of fence; to file on geom-brep's and geom-core's owners. DEMONSTRATED. sure / likely for the `Definite` pair.
4. **No row of the PR reads a `BlendArc`'s turn.** M11 (`blend_arcs` hands out the reversed turn): of 3,827 fast rows only the reviewer row goes red. DEMONSTRATED. sure.

**NOTE**
5. `sweep::extrude`, `SideWall`'s sense doc: "iff its turn is `Positive` … iff `Negative`" — `Sign` words for an `ArcSweep`. sure.
6. M14 (`loft::segment_pieces` reads the signed sweep's bracket where it reads `arc.span(turn)`) passes all 3,827 fast rows and leaves my 8 lofts over clockwise-arc sections byte-identical: the reader the body lists as fixed is unexercised for a clockwise arc there. The slow set may hold it; not run. DEMONSTRATED. unsure of the gap's size.
7. `profile::lift` (`chain_form`): `winding: if arc.sweep > 0.0 { Ccw } else { Cw }` — a sense taken off a stored arc's number, zero falling to clockwise. Pre-existing, `f64`, a development-side tool, a STORED arc (so outside 3′ and claim 5 as worded), and my first claim-5 grep missed it (the `if` spans lines). It is the shape claim 5 names; on profile's ground. sure it is there; unsure it matters.
8. `fillet_stored_form::on_the_doors_carrier` (`cfg(test)`): writes `(sweep 0.0, turn)` for a classified line, a pair out of step by design. The sense it carries is the stored arc's own quarter-tangent sign; the `Cw` arm is never taken with a classified line (11 such rows, all bulge > 0). I did not print the base table. sure.
9. 13′: `Arc2::span` has its `f64`, `Interval` and `Sym` sentences and none for `Dual`; the turn's own doc ("Which way the arc winds about its centre", on `ArcGeom`, `SegmentKind::Arc`, `BlendArc`) says nothing per scalar — that at an enclosure scalar it is one sense for the whole box because a straddling sagitta reads `Zero` and is a line, and what it is at `Sym`. likely.

## Per claim
1. **Readers** — held. Arm by arm on this tree; 78 dumps (11 profiles' stored segments and blends, extrude ×2, revolve ×3, loft ×8, tube ×4) byte-identical base vs head; every reader mutant dies.
2′. **The pair** — held on base and head through every door: no arc of the corpus (18, 8 clockwise, 4 full turns) has turn ≠ sign(sweep); lift is `from_f64`, the value channel takes point values, traversals move both. Unreachable disagreements and what would read them: finding 2. A reader handed one gets a negative `span(turn)` (a negative `param_end`, a backward window in `mate::reach`).
3′. **Only reading** — broken by one site: finding 1.
4′. **Who can write** — any crate can write `SegmentKind::Arc`, `ValidatedSegment` and `BlendArc` literals with a disagreeing turn (fields `arc`, `turn`, `radials`; the 8364 question, I stop there). None can enter a `ValidatedLoop`: its fields are private and nothing public takes a kind or a segment; `SegmentKind::map` is `pub(crate)` and `test-support`. That is a private-field fact, not only a sentence. The `compile_fail` snippet fails with one error, E0308 at `turn: Sign::Zero`.
4″. finding 2.
5. **Conversions** — held: `seg::full_turn`, `seg::classify`, both total at the refusal; the authoring ones each refuse their `Zero`/`Tie`; note 7 aside.
6′. **Tube and latitude** — held: `(Cw,true)`, `(Cw,false)`, `(Ccw,true)`, `full.rs` ×3 `Ccw`, `partial.rs` `reverse ⇒ Ccw` are base's literals; `half_turn` builds the same `Arc2` by the same expression (same node at `Sym`); tube dumps identical; M2/M3 turn `the_traversals_sweep_reads_its_turn_as_the_carrier_does` red.
7. **Test doors** — held (note 8).
8′. **Digest** — held by inspection: the fixture's diff is the two match arms (`Cw` 2, `Ccw` 1), and the fields it feeds are in my stored dumps, identical. I did not build editor-core. My old finding 2 is gone: `r1_dual_probes` and `r2_m10_di_probes` feed the signed `arc.sweep` as on base.
9. **`f64`** — held by my differential; symbolic counts at `Sym<Interval>` (a point box) identical too: validate 39/114/0, extrude 723/901/10, revolve 788/877/86, 731/1103/685, 731/1110/685. Tour not re-run by me (hosted demos job green).
10. **`BlendArc`** — held, with finding 4. 11. **`Display`** — held. 12. **Sweep** — finding 3; five dispositions and the `bool` search as before, unchanged files. 14. **Reds** — two inherited reds identical base vs `184a705963` (not re-run on this head: same files); gate above. 15. **Neighbour** — `BlendArc.radials` is a new spelling of the radial type (a compile error on merge); no reader rebuilds a radial from the turn.
No trace of the span shape remains (no `ValidatedArc`, no `sweep()`, no row or doc describing it).

## Mutants on this head (3,827 rows; unmutated all pass)
M1 `Arc2::span` arms swapped 1,645 · M2 `half_turn` never reverses the arc 57 · M3 `half_turn` stores the other turn 57 · M4 `centre_on_material_side` inverted 1,568 · M5 `classify_segment` ignores `reverse` 776 · M6 `latitude` swapped 1,008 · M7 `backward` keeps the turn 747 · M8 `param_end` the signed sweep 943 · M9 `heading_on` swapped 4 · M10 full-turn sense swapped 46 · M11 `BlendArc.turn` reversed **1 (the reviewer row only)** · M12 `turn_past` 146 · M13 `classify`'s sense swapped 1,568 · M14 loft bracket off the signed sweep **0**.

## Old findings on this head, one line each
2 gone · 6 gone · 7 still there (note 8) · 8 gone · S1 changed (now three fields copied, below) · S2 gone (`Arc2::span` is the one spelling) · S3 still there · S4 gone.

## End-to-end
The public doors build every body and give base's bytes. `blend.arc` / `blend.turn` read well. To hand a `BlendArc` to a reader of the arc variant I still rebuild `SegmentKind::Arc { arc, turn, radials }` from its three fields.

## Style
Exercised Q1, Q3, Q4, Q5, Q6, Q7; Q2 partly (no blame); Q8 not done (no file read end to end).
- S1 `validate.rs` (`BlendArc`): the variant's three fields and their doc lines copied into a second struct; the pair-plus-radials has no type of its own. likely.
- S3 `seg.rs` (`classify`): `match straightness → Option<ArcSweep>` is `sugar::turn_sense` re-spelled inline. sure.
- S5 the sign is held twice by design now (`ArcGeom`, `SegmentKind::Arc`, `BlendArc`, each `Arc2` + turn) with nothing holding them together (finding 2). sure.
- S6 "span" names two things: `Arc2::span` (an angle) and `seg::ArcSpan` / `seg::arc_span` / `ArcGeom.span` (which carrier points). likely.
- S7 `geom-core/src/arc.rs` (`Arc2::span`): "Where `turn` is the sweep's decided sign" is a precondition nothing enforces; any `ArcSweep` is accepted and the wrong one returns a negative span silently. likely.
- S8 `loft.rs`: gone on this head.
- S9 `revolve/tube.rs` `circle_traversal`: still "A hand-written COPY OF `swept::swept_segments`", re-worded, not closed (pre-existing). sure.

## Spec deviations
Reported: no debug check; public fields left to 8364; Python job and nightly slow set not run. SILENT: the `loop_orientation` reader missing from the hit list; `SideWall`'s doc.

## Executed / read
Executed: probe on base and this head (dumps, symbolic counts); 14 mutants + baseline; the `compile_fail` snippet through `rustc`; jobs API. Branch `boxfinish/arc-turn-review` at `13af231202`: the frozen head merged in (`4fe76bc3e8`, which does not compile on its own; the next commit re-spells the rows). `a_validated_arcs_turn_is_its_sweeps_sign` is red under M1, M9, M10, M11, M13; the two `#[ignore]`d evidence rows assert nothing. `rustfmt`-clean; clippy not run on it. Only read: editor-core, viewer, the tour, `geom_core::sym`.
