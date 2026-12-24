# Review A of PR 10179 at `c384d10530`

The live head is `89f328ce73` (renumbering only), not reviewed. The merge-tree conflicts in `crates/topo/src/props.rs` (main's removal of `rounding_bound`), so that file's −233 lines are merge noise. Nothing of another reviewer seen.

## 1. Verdict
**APPROVE-WITH-FIXES.** No MAJOR. The mathematics could not be broken in ℝ, and no enclosure was unsound. The gaps are in what the tests pin, one avoidable widening at `Interval`, and a few doc claims.

## 2. Findings
**MINOR-1: no face or unit test pins the quadrature's certificate (C7).** DEMONSTRATED, sure. Green on every cone row (45) and `cone_shape`'s unit rows: `LEFT_OUT = 0.0` (`cone_shape.rs:427`); dropping `bend_left` (`:507`); `Interval::left_out` → 0 (`interval.rs:1263`), caught only by geom-core's own row; `REACH = 1.0` (`:403`); `proved` loosened 133× (`:487`). Caught: dropping `d·(A⃗·nₐ)`, apex as reference, swapped arms, area by `/sin α`, nappe ignored, holds-apex dropped, near-form sign, `turn_less_sine` without `ahead`, `cone_foot` without `rest`, `proved` tightened.

**MINOR-2: interval area width near the apex comes from an avoidable dependency (C2).** BY-INSPECTION with widths measured, likely. `Frame::slant` (`:136-141`), `rim_slant`, `radius = (anchors + level)·sin α` (`:201`): `w = slant − level` subtracts two enclosures sharing the anchor's standing. Half wall α 0.5 placed: anchor `stand` 7.5e-13 wide, rim `w` ~3.2e-12, area 1.46e-11 wide (4.6e-12 of itself), against 5.7e-14 at home. Reading each edge's slant difference from the reference edge would drop the anchor from the area.

**MINOR-3: the near-apex ellipse's `/sin α` is disclosed but neither scheduled nor marked (C5, C9).** BY-INSPECTION, sure. `ellipse_near` (`:356-357`) against `.shape`'s "never divided by something that vanishes"; no tracker row and no *Not yet*.

**MINOR-4: `Real::cone_foot`'s f64 accuracy claim fails near a right angle (C3).** DEMONSTRATED, sure. True error ~`u²·ρ/cos α`. On the z axis, point 1e5 off: α ≤ π/2 − 1e-5 within (≤ 0.12 of the allowance); π/2 − 1e-8 180 to 3e5×; π/2 1e8 to 5e9×. Absolute errors 1e-19 to 5e-15 m; Interval held. Doc claim, not soundness.

NOTEs: NOTE-1 the oracle shares the formulation (same Green formula, slant rule, `vr`, holds-apex from the name); NOTE-2 a placed α 1e-3 needle cut at steepness 0.68 misses 4.0e-11 of its area (point 5's mechanism, interval holds); NOTE-3 the doc's condition for where the quadrature stops is loose: the switch falls where the axis distance varies ~19–21% over the arc; NOTE-4 `cone_foot` uses `|h|` while `cone_shape`'s `d` uses signed `h` (an anchor past the apex through rounding; negligible, unsure); NOTE-5 stale prose (`GERM-CONE-SECTOR-SPEC.md:303`, a spiricarm row, two test comments); NOTE-6 `.bound` does not exist in this tree; `Posed` 10–14 collides with the sphere lane's 10 at this head.

Style: S1 `turn_less_sine` (`:287-301`) and `pick` (`:95`) copy the cylinder's inline closures (`curved.rs:1812-1833`) (likely, matters most); S2 `sinh R ≤ 3R/2`, `cosh R − 1 ≤ 5R²/8` hold only for R ≤ 1.6, enforced by another module's refusal; S3 width guards set only an upper bound, so a dropped bound tightens them; S4 the far form evaluated even where near is chosen; S5 the body's before/after tables have no register.

## 3. Claims
C1 held (about 9,400 faces against the old apex form; worst flux 1.6e-14, area 2.2e-14; both arms of both switches exercised). C2 held for soundness (570 records through the oracle), area widening avoidable. C3 held except the f64 accuracy near a right angle. C4 held (hand check; |f| on the complex disc at 30 digits for 277 arcs, max ratio to M 0.79). C5 held but for `ellipse_near`. C6 held. C7 partly broken (MINOR-1). C8 held as far as run (both reds filed as main's; main not built). C9 mostly held.

## 4. Rubric
Idiom and structure 3; test quality 3; doc and comment honesty 4.

## 5. Executed
geom-brep cone/keel/anchor/closure rows (247), `cone_shape` unit rows, geom-core cone/foot/remainder (12), sweep revolve, bowl, keel (29) at three ε; the two named reds; full geom-core and geom-brep at default stopped at 1,479 of 2,686 with no failure. Probes: new-against-old form, 570 oracle dumps, interval widths, `cone_foot` near a right angle; `mbound.py`, `switch.py`, `mutate.py` (15 mutants). SILENT/unscheduled: MINOR-3, MINOR-2, MINOR-4.
