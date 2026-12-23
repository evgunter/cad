# Unit brief: a foot reads its carrier's rounding scale without covering the carrier

- **Row:** `work/scalar/every-foot-read-rebuilds-its-carriers-whole-cover-so-spline-sections-cost-doubled.md` (P1, M). Read it in full; its measurements are the baseline.
- **Branch:** `scalar/a-foot-reads-its-carriers-scale-once`, from `main` at `68718f524e6` or later.
- **Ratified text:** DL5.2 and "Float rounding" in `crates/geom-core/README.md`, for what the scale is and why a foot's pose reads it.
- **Review:** single, letter M. The PR is opened as a DRAFT and stays one until I merge it (busy mode). This replaces "NOT as a draft" in `implementer-common.md`.

## What is wrong

PR 9203, ours, gave every foot one search (`geom::one_foot`). `one_foot::with_reads` takes the carrier's rounding scale, its largest coordinate, off `cover_over_at` over the carrier's whole domain, once per call, and `foot_held` calls it once per foot. On a spline that cover restricts every piece's net. A march reads many feet on one fitted section, so the cover is most of its time: two `sweep` rows went from 32 s to 168 s and from 56 s to 114 s at ε 1e-12.

## The final state

1. **A foot covers no carrier it does not have to.** Reading a foot on a spline costs what its evaluations cost, plus at most one read of the carrier's scale that does not depend on how many feet are read.
2. **The scale is still a bound.** It is at least the largest coordinate magnitude of every number the evaluation rounds against, at every scalar. If it gets smaller than today's anywhere, say why it still bounds the rounding: a smaller scale poses more brackets steep.
3. **No answer moves.** Same foot, bracket, reach and pose, bit for bit, on the feet the suites read. If the new scale differs from the cover's, count how often, and show that no verdict changed.
4. **One home for the scale.** No second copy of "the largest coordinate a carrier reaches".

## Where to look first

These are my reading of the code, to check and not to assume:
- **The scale may often go unread.** `with_reads` computes it eagerly. Its one reader in the search is the lever at `one_foot.rs` about line 580, which the `f64` pose uses. See whether the `Interval` route reads it at all.
- **The control net's own box holds the curve**, with positive weights and no restriction. That is one pass over the net.
- **The rest of a foot's cost.** `foot_held` takes a value view of the carrier for each foot (`on_carrier.rs`, just above the search). Profile first: if that view copies the net each time, it is the same defect.
- **PR 9880 (EMBEDGATE, open)** holds a spline edge's cover once per question, in a memo on `NurbsCurve3`, and adds a test-only counter of restrictions (`geom_core::spline::restrictions`). Do not build a second memo beside it. If the scale needs holding, use its shape or wait for it to land; its counter is the right instrument for item 1's row.

Do not add a global cache, and do not put a cached value where a moved or edited carrier could keep a stale one.

## Rows

- One that counts, not times: many feet on one spline carrier restrict its net no more than one foot does. Show it red on main.
- One that holds the scale: on splines with uneven weights, far from the origin and with a sharp bend, the new scale is at least the largest coordinate the evaluation reads.
- The `ONE_FOOT_MUTANT` rows still go red as their docs say.

## Measure

- The row's two `sweep` tests, before PR 9203 (`78165e506`), on your base and on your head, at ε 1e-12, one at a time on an idle machine. The target is within 10% of the time before PR 9203. If you fall short, say what the rest is.
- `a_cone_and_a_ball_off_its_axis_build_in_every_order` at ε 1e-12, on your base and your head. It takes about half an hour on main, and EMBEDSMOOTH's row `the-whole-edge-contact-readers-turn-bound-runs-curved-cuts-three-times-slower` is in that time too, so it will not come back all the way.
- The `f64` and `Interval` fast sets of `geom`, `geom-brep`, `topo`, `mesh` and `sweep` at the default ε, and at 1e-12 for `geom` and `geom-brep`.

## Coupled lanes

Three SCALAR PRs are open: 9245 (`pcurve_cache`), 9771 (`curve_face/composite`) and 9799 (`curve_face`, `boolean/face_reading`). None edits `geom/src/curves`. CERTREAD's 9806 and EMBEDGATE's 9880 both touch `geom`.

**Stop and report** if no scale meets items 2 and 3 together, or if the profile shows the time is somewhere other than the scale and the view.
