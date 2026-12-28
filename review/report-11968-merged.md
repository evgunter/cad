# PR 11968, the merged head `1d05da4552`: the last round

**Verdict: approve with one small fix** (finding 1). "Main" is the merge base `97ff94cf10`'s three files.

**1. MAJOR against the claim, no worse than main (sure): at `Interval` a height too wide to decide is taken as level.** `wall_conic` (`pcurve_cache.rs`) sends every `Err(_)` of `cylinder_rim_axial` to `WallConic::Level`. At
`f64` that is a height of 1 to 10 ε, inside the bound. At `Interval` it is also an enclosure that reaches from under the
band's edge to half a metre, and the face is then measured with its start's height, as a point.
- Input: wall (2, 1.25), its frame along the axes; the upper half of an ellipse in the wall's tangent plane, 1.6e-5 m by a
  height boxed `[5e-9, 0.5]`, at ε 1e-9. The area is `[0.383433647767, 0.383433647767]`; the member of height 0.5
  has 0.383421229532, which is 12,418 ε outside. The same at 1e-6 (393 ε) and 1.37e-12 (335,505 ε).
  To repeat: `AXIS=1 CAD_TOLERANCE_EPS=1e-9 review_11968_small boxes`.
- A box that is all tall, `[0.2, 0.5]`, goes to the quadrature as it should. Main fails both. Only a hand-built face was tried.
- What the arm needs is that the height is *shown* to be within the band's far edge, not that it is not shown to be past it.

## The claims

1. **Bodies: hold.** The obround splits into two halves of 1.3926991 again. 819 results at `Interval`, 1.37e-12, against main:
   387 built by both with the same volume, 6 built here alone, none newly refused. The four poses build at 1.37e-12, the fifth
   refuses as before, and 240 more cuts give no wrong volume and no `ResultInvalid`.
2. **The too-small arm at `f64`: holds.** About 3,200 ellipses from 2 ε to 1 m in each semi-axis, at three ε, four walls, any roll and
   lean, on the wall over their span, 0.1 rad to a full turn. Every one that measured (69, of them 56 over more than half
   its own turn, full turns included) is within 0.01 ε in area and 0.66 ε in flux; the rest refuse or go to the quadrature. On the
   same draws main is over 20 ε off in 26 at 1e-6 and 34 at 1e-9, and 15,090 ε at worst. The 18 touching circles still refuse.
   By reading, only `conic_turning` sends an edge there: a refused bound returns its error and does not reach the arm.
   An edge the long way round the wall is a section and not this arm's, since a conic that small cannot turn half the wall.
3. **PR 10976's half circle: holds.** `an_elliptic_cylinder_face` passes at the three ε, that row in it.
4. **The hand hunks: hold, by reading.** Splines and spirics still go to the quadrature, a short ruling's projected image
   is still taken, and `conic_turning` is `cylinder_class`'s own decision moved out, so the two cannot part.

## Style

- Q2, sure: the comment on the `Level` arm ("to within the band") is finding 1's premise, and `WallConic::Level`'s doc says the same.
- Q7, sure: two lines of `props/elliptic.rs`'s header are unwrapped.
- Unsure, not probed: a level edge adds `speed_hi · |turn|` to the face's length, but its turn is the wall's and not its own, so
  the length is far too short, and the sliver reading divides by it. Main does the same for these edges.

## Not checked

What the quadrature answers for an edge now sent to it; `Dual` on the new arm; bodies at 1e-9 and 1e-6 on this head; the
bodies' last few poses (time); the whole suite; this head's CI.
