## For Ev

**Recommendation (likely):** when a touching-cell reading fails, it should say **which axis** a smaller cell needs, and the walk should halve that axis before falling back to metres. Today the reading only names which *face* to halve (`Outcome::Split { refine: Option<Which> }`), and `clearance.rs`'s `split_axis` has to guess the axis from geometry: `Axes::Metric` picks the longest extent in metres, and its `TURN_FLOOR` rule catches seams that are nearly a quarter turn apart. Concretely:
- `Outcome::Split`'s ground carries `(Which, Axis)`.
- `split_by` honours that axis under the same `LEAN`; where no axis is given, it uses metres as now.
- Once the half-tube rows hold without it, `TURN_FLOOR` is retired, since it is a geometric proxy for this same information.

No new `Zero` and no larger budget. It should fix S and the A residue as well as two open EMBEDWALK rows of the same class (the thin tube with seams 20° apart, and the thin torus with seams not a half turn apart).

**Premise check (sure).** The brief frames S and A as two problems: "the walk keeps splitting in the wrong direction", with a choice between fixing the walk and fixing the presentation. Read against the tree, they are one defect sitting between the two layers. The layer that knows the right axis is not the layer that picks it.
- **S.** `zero_of` returns `Unpresented::Local` when a cell holds two opposite zero sides (`XLo`, `XHi`). `Local` means "a smaller cell may read it". That promise only holds if the cell is halved *across* that axis. The walk is never told this. `needs_smaller` sets `refine` to the cone's side and nothing more, so `Axes::Metric` halves along the ruling, which is the longer side in metres.
- **Cost of S.** The sliver is about 1 long and about 4e-4 wide. Metric halving cuts it into thousands of near-square cells, each of which still holds both rulings, against each of the plane's pieces. That is where the 63,740 last-arm `Local`s come from. The walk is broad (depth 38, 65,530 splits), not deep.
- **A residue.** After PR 8840 (`embedcone/apex-planes`, open: a linear separator's rate is now read in its centred form, `rate_on`), the departure sine's width is almost all the `n·Φ_uu·Δu` term. At `Δu = 0.049` that alone is about 0.05, which matches the measured `[−0.053, 0.004]`. Only halving `u` shrinks it.
- **Why metres pick wrong near the apex.** The cell sits at `|v| ≈ 0.006`, so it measures about 1.4e-4 m across in `u` and 3e-4 m along in `v`. Metres say "halve `v`", but `rate_on` already knows its straddle comes from `Δu`.

**This is not a new finding (sure).** `work/embedwalk/a-narrow-sector-of-a-thin-tube-holding-both-shared-seams-is-halved-along-its-length.md` names the same cause (`zero_of`'s opposite-sides `Local`, metres halving along the length). It proposes the same fix: "`Outcome::Split` could carry that axis beside `refine` … `split_by` would honour it before metres". S is that row's shape on a cone sliver. The thin-torus row (`a-thin-torus-whose-halves-share-both-seams…`) names the same common cause.

**No ratified text stands in the way (sure).** The split rule (`Axes`, `TURN_FLOOR`, `LEAN`) exists only in agent-written code comments. `TURN_FLOOR` came in with commit `0348f6ff23`. Neither DESIGN.md nor any crate README states it. D9's determinism still holds: the axis is a function of the pair. It also decides nothing: a wrong axis only costs splits, never a wrong answer.

**The options, as final states:**

1. **The reading names the axis (recommended).** Two sources of the axis:
   - **Structural:** `zero_of`'s two opposite zero sides give their own axis. This is exact.
   - **Rate:** a failed departure or rate reading gives the axis whose term dominates its width. `rate_on` already computes both terms separately (`n·Φ_wx·Δx` and `n·Φ_wy·Δy`).
   - Any other failure gives no axis, and the walk uses `Axes::Metric` as now.

   What it makes true: the walk's split choice follows the failed reading's own account, so there is one source of truth instead of a geometric guess.

   Worked example, S: the first `u` halving leaves each half with one ruling, read as `Side(XLo)`. The departure `h'` over that half still touches zero at the cut, so the reading again names `u`. After the next halving, the quarter by the ruling reads, because `h'` there lies in `[a/2, a]`. The middle quarters read as `Zero::None` by value: the centred value is about `0.12Δ²g''` against a width of about `Δ²g''/32`.

   Cost: about two `u` halvings per apex-separating cell, against 65k pairs now. A residue: two to four `u` halvings bring the sine's width from 0.05 to about 0.01, below the sine's distance from zero.

   It leaves `TURN_FLOOR` and the collapse sub-rule in place until rows show they are redundant. It is easy to reverse, since it is liveness only.

2. **A second-order `Zero` for two opposite sides.** A cell holding both rulings would read in one piece: if `ψ` is linear, vanishes on both sides and `h''` has one strict sign across them, then `h` has the opposite strict sign inside. It covers S, the 20° tube (under `planes_through`'s two-line plane) and the thin torus, in fewer pairs than option 1.
   - Against it: it is a new arm and a new `Zero` read only by a linear separator through both lines. It does nothing for the A residue, which has one zero side.
   - It is defensible later, if option 1's halvings are measured as costly. It is not needed for liveness.

3. **A larger budget.** Rejected (sure). S's cost grows with the sliver's length over its width, so no fixed budget covers it. A ends at depth 40, not at the pair budget.

**Confidence:** recommendation *likely*. That the cause is the missing axis channel: *sure* for S (read from `zero_of`'s last arm and `split_by`), *likely* for A (from the measured width against the `Δu` term). That S then reads within a few halvings: *likely*. The apex cells still need PR 8840's reading, and this was not probed.

## For the orchestrator

- **Brief.** "The walk keeps halving it" is accurate, but the cost is breadth, not depth: S is depth 38 at `Budget(Pairs)`. I assumed the trace's "`v` ends 3e-4 wide" means the cell's `v` span. I did not check where the apex sits relative to S's cell (`v ∈ (0.9595, 0.96)`; the trace format `XHi@4.0e-4` against `u.hi = 3.83e-4` is unexplained). If the apex is inside the cell, `split_axis` takes its collapse branch (`Axes::Relative`). On a face that is the whole sliver, that would pick `u`. So the one-face-versus-root-window detail should be confirmed by a probe before cutting.
- **Ownership.** The protocol change touches `injective.rs` (adding an axis to `Outcome::Split`'s ground and to `needs_smaller`'s result) and `clearance.rs` (`split_by`). EMBEDWALK's thin-tube row is already this unit, so I would retarget that row rather than file a new one, and pin it with the S sliver, the A cell (30° cone `1v3`/`7v3`) and the 20° rod at `1e-3`.
- **Measurement that would settle the A attribution.** Probe the A cell with the `u` halving forced: `gh workflow run probe.yml` on an `embedcone/fork-sliver-<hex>-…` branch, `split_axis` returning `u` for touching cone cells. I did not run it, per the no-build constraint and to keep this read-only.
- **Off-question, presentation:** the departure sine `∇ψ·Φ_u/|Φ_u|` on a cone does not depend on `v`, but the interval form keeps a `Δv/|v|` term through `Φ_uv` and the norm, which is about half of A's width. A unit-direction centred form would remove it. It belongs with PR 8840's list of sites that still read a rate over the box.
- `a-failed-local-certificate-answers-split-with-no-ground` (closed, PR 8784) concluded "`Outcome::Split` already names `refine`". That holds for the face but not the axis, and the axis is what this question needs. Worth a line in that row's successor.

<!-- Designer B, delivered 2026-12-10; harness: 91,583 tokens, 17 tool uses, 422,406 ms. -->
