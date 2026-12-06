Signed: "(`Sym<Interval>`, an interval with its expression; duals)".

KINDS the two decisions retire or replace. Each line: what it is; where; what replaces it; the row (rows were checked against `ls work/boxfinish` on the PR branch).

1. **The plain-`Interval` box lane.** `SymbolicDials::off()` arm in `editor-core/src/drive.rs`; `LeafLane::Numeric` and `LeafPrior::Numeric` (eval). Replaced by: nothing; `AxisScalar for Interval` answers `None` for a span of real width. Row: none known.
2. **Tests, pins and benches whose subject is plain `Interval` over a box.** `m10_3_driver_interval`, `m10_4_stackup_interval`, `intent_s5_a_relation`, `docm2_part_interval`, `m10_derived_frame_interval`, `a_turned_discs_union_refuses_on_the_widened_copy`, and the other `*_interval.rs` suites that widen a parameter. Replaced by: re-cuts at the pair with every rule off, or at zero width. Row: none known.
3. **A read that stops at the value's non-answer.** `Sym::decide_sign` returns `Err(INVALID)` before any other reading. Replaced by: the door, with validity read from the expression. Row: the PR's unit.
4. **The arm choice reading the expression on its own path.** `sym/signed.rs` `enclose_form_deep`, used only at `Select`/`Min`/`Max`. Replaced by: folded into the door. Row: `a-select-arm-read-over-the-whole-box-…` (partial).
5. **A measurement's reported range computed op by op.** `editor-core` measure and stackup, E5's worst case. Replaced by: the door. Row: `check-7s-volume-reading-is-loose-over-a-box` covers volume only; believe none for `Measure` reports.
6. **Re-spellings so a parameter enters once, for the box's sake.** PR 7724's second readings (`line_quadric.rs` `nearest_read`/`along`, `props/closure.rs`) and `Real::meet_readings` with its `Sym` override; the radius gap's `(n−r)·s/s` where the reason is width. Rows that schedule MORE of this, to be re-pointed to "closed by the door", not built:
   - `an-offset-read-twice-…-twenty-five-…`
   - `no-one-spelling-of-the-radius-gap-…`
   - `the-census-reads-an-edges-direction-off-its-two-ends`
   - `the-plane-pairs-offset-encloses-wider-…`
   - `the-ray-walks-curved-…-subtract-an-aim-…`
   - `an-aimed-rays-other-readings-still-carry-…`
   - `a-walls-aim-hangs-from-its-moving-edge-…`
   - `a-moving-face-whose-normal-has-no-zero-component-…`
   - `a-point-built-on-a-frame-of-normalized-directions-…`

   Each landed re-spelling is removed only where a differential shows nothing lost. PR 7724's bounded roots stay.
7. **Compensations a sweep for interval readers would not find:**
   - The box-scalar sweep-leaf switch (`AtRestPolicy::leaf` returns tier 2 at the box scalars; DESIGN's canonical-places row, Ev on PR 6371). Its stated reason was box finishes failing at width, so re-measure it under the door. Row: `delete-the-box-scalar-sweep-leaf-switch`.
   - `max_leaves` and budget settings sized to drives that split for width (tour `tolerance.rs`). Re-measure. Row: none known.
   - The census at plain `Interval` over a joint box (gather-carries). Moves to the pair. Row on `gather-carries`.
8. **Text outside the diff's four passages:**
   - `drive.rs`'s leaf-protocol doc ("With the tier off the replay is the plain Interval one").
   - DESIGN's canonical-places row "at the box scalars (`Interval`, `Sym`)", which becomes the pair only.
   - E5's "certified worst-case gates", which now gates on the door's range.
   - E12's Mechanism "The scalar … the numeric value as today", which needs "a cache" or nothing.
   - Rows: none known.
9. **A derivative's sign over a box at `Dual<Interval>`** (`clearance.rs`). This is the same loss in a derivative. Row: `a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-…`.

NOT replaced, though a sweep would flag it (the roles `Interval` keeps, plus the identity tier):
- **The arithmetic.** `sym/point.rs` (the point refuter) evaluates the graph op by op in `Interval`. It stays as the stop on the identity ladder. False hit: its `Interval` reads.
- **One real at a point.** Admitting a root by its certificate (`solved::decide_admit`), `register_equal`'s exact witness, and the finish's certificates at zero width. False hit: `decide_admit`'s bracket reads.
- **Boxes in a chart's own coordinates.** The surface-intersection certifiers, BVH and covers (`Uncovered`), clearance over (u, v) cells. False hit: `ssi::certify` subdividing a cell.
- **The identity tier's own mechanisms.** The retry ladder (`SymRetry`), `register_equal` and the deferred session. These prove zeros, not ranges.
- **Values found by iteration**, which are read on their interval by the decision's own sentence.
- **`chosen_point`**, which is a choice and not a looseness fix. It waits on Ev's ruling on PR 7835.

HOLDING THE LINE, as a final state:
- Every sign and validity read at `Sym<T>` already goes through one `Decide` impl, so the door holds by construction for those.
- The open path is a raw bracket read (`Bounds::lo`/`hi`) of a box value outside the door. Final state: the existing `Bounds` ledger and gate counts a bracket read of a `Sym<Interval>` value as a read. Each one is either listed with its reason, as construction levers and budgets are, or routed through the door.
- Row: none. I believe one should be filed.
