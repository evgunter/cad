# Phase 2: a stretched line keeps its general image (P0)

**Read `docs/prompts/implementer-discipline.md` in full** if you have not this session. Its foreground rule binds you:
- never arm waiters or background chains for your own builds or tests;
- launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground.

Branch `scalar/a-stretched-line-keeps-its-general-image`, from your phase-1 head `50113f732`. Open the PR when you first push code. Title it after the unit, and give it a body in the house style (what moved, the rows, the checks).

## The banding: P0

Your phase-1 measurement shows:
- a single rotation never squares a line direction (0 of 7,754,400);
- a chain of one rotation does (3,190 of 3,456 chains; first squaring at step 12, median 78).

Jogging or animating a body is an ordinary verb, so the issue is **P0**. The two red rows you built are this unit's gate.

## The rule

1. **A row whose image is a 2-D net is derived again, never mapped.** A row is a `General` or `Fitted` `PcurveCache` entry on a half-edge whose carrier the map squared.
   - Drop the row from `out.pcurves`. `pcurve_of` / the door then derives it on demand on the moved body.
   - This follows the admitted-fit fork, whose two designers agree. One sentence is going to Ev: "Nothing maps one. A body keeps an admitted value as it was admitted, or derives it again through that door."
   - Today the general lane's fits are stored as `General`, and a stated row may be one too. So drop every net row; do not try to tell the two apart. Re-deriving a stated row restates the description, which is cheap.
   - It keeps transform's "nothing is decided" contract: no fit and no check runs inside the map.
   - **Check first** that `FinishedBody::moved_by`'s carried verdict, and every reader of the moved body, tolerate a missing row and re-derive it. Cite the code. If one does not, **STOP and report**: candidates, the readers in question, your recommendation. Do not build around it.
2. **A description's stated net is restated: scale the knots by `k`.**
   - This applies to `EdgeDescription::Chart` with a `General` image.
   - Give `Pcurve::stretched` a `General` arm built on one knot-scale of `NurbsCurve2`. Control points and weights are kept. A row whose ends equal its knot domain's ends stays bit-equal after both are multiplied by `k`; pin that.
   - `Pcurve::stretched`'s `Fitted` arm stays `None`. Its doc and the comment at the `map_isometry` site must say why: a fit is never mapped. Remove the false "no line carries a 2-D NURBS image" from both.
3. **The `Structural::SharedRow` arm takes the stretch too.**
   - Each wall's mapped image is `.stretched(stretch)` when the carrier stretched, as the `Chart` arm is.
   - Pin it with a row that reds without it. A line rim stated as a `SharedRow`, moved down a squaring chain, should read its image at the new parameter to rounding.
4. **The knot scale's rounding.** `knot·k` rounds, so the restated net's locus moves by a rounding-sized amount. That is the same class as `IsoLine`'s `rate / k` today.
   - Say in the PR body how the map treats the rounding of stated data it restates, citing the `IsoLine` stretch and the carried certificate (`PcurveCache::stretched`'s "its certificate states distances, which the map keeps").
   - Treat the knot scale the same way.
   - If nothing charges either one, file one P2 issue for the class (`--program kernel/geom/numeric/scalar`), naming both sites. Do not charge it in this unit.

## Rows

- Your two red rows go green and are un-ignored. If either is too slow for the fast set, put it in the slow set and say so.
- A row that a moved body's dropped net row is derived again on read: present, and certified on the moved carrier.
- The knot-scale row: control points bit-identical, knots scaled, ends bit-equal; a point at `t` before the stretch equals a point at `k·t` after, to rounding.
- The `SharedRow` row, as in rule 3.
- A mutant per rule (keep the row instead of dropping it; skip the knot scale; skip the `SharedRow` stretch), each named in the row's doc and shown red.

## The side finding

The bowed loft minus the tilted slab refuses `DescriptionUncertified { PlaneNurbs(Limb { ImageMiss, margin 4.3e-5 }) }`. Read `work/embedsmooth/a-boolean-plane-cut-along-a-walls-level-row-is-marched-and-its-image-misses.md` (P2: a tapered loft minus a brick refuses at the march's image, ImageMiss 1.5e-4).
- If it is the same lane and refusal, add your case to that file's body as a dated, measured note.
- If not, file a P2 issue in the program that owns that lane, with your reproduction.

Either way, list it in the PR body.

## Checks before you report

- The fast sets of geom-brep, topo and step-import.
- The transform rows at ε 1e-6 and 1e-12.
- Clippy on the workspace, and `scripts/run-gates.sh`.

Report by `send_message` to session_013mPGJ2tTi93avT9LQ3X7aF: one line per rule, the rows, the checks, the head. Write no tracker rows other than the P2s above; the state-sync is mine. Review: a single full review on Fable 5.2 follows your report.
