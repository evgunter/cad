# What a review of the unit built on your recommendation found (the reviewer's claims and measurements, on head `6492acfea6` of `oneround/fillet-centre` against main; not re-run by the orchestrator)

Terms below: ε the run's tolerance, K = 10, R a circular leg's radius,
ρ its offset radius, r the fillet radius, `W = K·ε·R/ρ` a nested leg's
fit window in metres of run, u = 2⁻⁵³, s the scene's magnitude.
"Exact" means the 60-digit geometry of a body's own `f64` inputs
(the oracle in `review/PR-9017/battery/gen.py`, `allc.py`).

### MAJOR 1. A fillet whose own runs are decided is refused because a candidate that rounds nothing has its fit in band (DEMONSTRATED, sure)

`crates/profile/src/sugar.rs`, `arc_fillet_trims` (the reach/fit pass)
with `Leg::fit`.

The pass classifies reach and fit for every centre the offset carriers
admit, with no short-circuit, and any escalation aborts the resolve.
That is unchanged. What changed is the fit's currency on a nested leg:
`ρ·Δθ` in place of `R·Δθ`. For the offset pair's other centre, which
stands on the wrong side of the corner (reach Negative) and can never
be emitted, the band now covers `R/ρ` times as many anchor positions.
A fillet with both runs decided Positive is then refused
`Escalated(fillet_leg_fit)` on a margin that is not its own. Main built
these bodies.

Body B1, ε = 1e-6 (`CAD_TOLERANCE_EPS=1e-6`), arc × arc, r = 0.001:

```rust
// crates/profile/tests: lifts as an ordinary row (use crate::common::tol).
let built = Open.arc_fillet_arc(
    Center { c: Point2::new(1.754697229249029, 0.7254182426348718),
             winding: ArcSweep::Cw,
             p: Point2::new(1.7539796718192038, 0.7264520111041111) },
    0.001,
    Center { c: Point2::new(1.7546213527906935, 0.7256409457375187),
             winding: ArcSweep::Cw,
             p: Point2::new(1.7556777937596943, 0.7254255657440445) },
    tol(),
);
// main: Ok (4 vertices, validates). head: Escalated, predicate fillet_leg_fit,
// "margin -6.623156915545606e-6 lies inside the ambiguity band (1e-6, 9.99e-6)".
```

Exact table of that pair's candidates (units of ε; `python3 allc.py R 1e-6 167`):

| corner | centre | ρ in, out | reach in, out | fit on head | fit on main |
|---|---|---|---|---|---|
| 1 | 0 (rounds nothing) | 258, 78 | +209, **−64** | **−6.62**, 276 | −32.3, 3802 |
| 1 | 1 (the fillet) | 258, 78 | +84, +48 | 150.5, 52.7 | 733, 727 |

The designed fillet's runs are 733ε and 727ε; its windows are 49ε and
138ε. It is not "a nested fillet whose run past the joint is shorter
than K·ε·R/ρ".

Body B2, ε = 1e-9: `c1 = (-0.5217524746829308, -1.5961503425510928)`,
head `(-0.5213754267800488, -1.5952240186932736)`, r = 0.001,
`c2 = (-0.5217580462285307, -1.5961515554697876)`, next
`(-0.520771522392176, -1.5959557338211403)`, both `Cw`. Main builds;
head escalates on +6.833ε, the fit of the centre whose incoming reach
is −108ε. The designed fillet's margins are 0.023ε (a landing) and 206ε.

Size: see "THE CLASS".

### MAJOR 2. Two offset circles crossing near tangency: verdicts differ between frames outside any band, on bodies main refused at every frame (DEMONSTRATED, sure)

`crates/profile/src/sugar.rs`, `ArcCarrier::offset_circles`;
`work/profile/two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate.md`.

The filed row says no body was met. The body is the largest circle
inscribed in a lens, less a little: both legs nested, ρ₁ = ρ₂ = ρ,
the offset circles' external clearance g decided positive (3Kε to
300Kε), both ρ decided by twelve orders. Six frames (origin; moved 0.39 m;
moved 500 m; rotated 0.7; rotated 2.3 and moved to (900, −900); rotated
−1.1 and moved 3 m), ε = 1e-12, r = ρ = 30, incoming run 3 m, outgoing
run as listed (`python3 batT.py 1e-12 T_1e-12`):

| g | outgoing run | head, frames A…F | built centre off the exact centre | main |
|---|---|---|---|---|
| 3Kε | 1e3·ε (50 W) | OK OK **refused** OK OK **refused** | 590 to 32,000 ε | lever refusal ×6 |
| 3Kε | 1e4·ε | OK OK **refused** OK **refused** OK | 350 to 3,500 ε | lever refusal ×6 |
| 3Kε | 1e5·ε (5000 W) | OK OK OK OK **refused** OK | 1,450 to 17,000 ε | lever refusal ×6 |
| 30Kε | 300·ε | OK OK **refused** **refused** OK OK | 1,700 to 28,000 ε | lever refusal ×6 |
| 300Kε | 1e3·ε | OK OK **refused** ×4 | 13 to 75 ε | lever refusal ×6 |

("refused" is `AnchorOutsideTrimmedExtent`.) The built circle stays on
both offset circles to rounding, so the loop's shape is right; the
centre slides along the lens by `u·s·√(ρ/g)`, the joints with it, and
the fit reads the centre. On main `FilletOffsetLeverTooShort` refused
all six frames of every one of these rows, so the deleted gate was what
kept them uniform. At r = ρ = 1 the same disagreement exists on main
and head alike (g = 30Kε, run 1e3·ε: frames C and E refuse on both), so
the lever itself predates the unit; the r = ρ = 30 class is newly
built. At ε = 1e-9 no verdict differed on the r = ρ = 30 rows (centre within 2.2ε of exact).

A tracker row is the right home for the lever on bodies main already
built. It is not a sufficient disposition for the bodies this unit
newly admits, and the row's text is wrong on two points: a body exists,
and the removed gate did cover it.

### MAJOR 3. A short straight leg's fit differs between frames at twice the band (DEMONSTRATED, sure; identical on the merge base)

`crates/profile/src/sugar.rs`, `Leg::at_corner` (the `Line` arm) with
`Leg::offset_line_circle`.

Line × nested arc, ε = 1e-12, r = 0.1, ρ = 3e-10, the line's run past
its joint 20ε (2·Kε, exact in every frame), outgoing run 0.03 m
(battery F at 1e-12, group 24138): frames A, B, D, F build; the frame
moved 500 m refuses `AnchorOutsideTrimmedExtent` (told margin −200ε
against an exact +20ε); the frame at (990, −985) escalates
`fillet_leg_fit`. The leg's direction is re-derived from the corner and
the anchor, 8.2 µm apart at 500 m, so it carries `u·s/len` = 7e-9 rad
and the centre moves `r` times that along the line. The authored
direction is known exactly and is not used. Main gives the same six
verdicts, so this is not introduced here; it is listed because the
brief's rule makes any such difference on the head a MAJOR, and because
the PR body's "0 verdicts differ between frames (in band or out)" does
not hold on line × arc with a short straight leg.

Frame A: `Open.at((0.12210609939250015, 0.018941834249286273)).toward(0.3894183423086505, -0.9210609940028851)`
`.fillet_arc(0.1, Center { c: (0.02999999991975035, -0.019999999710932546), winding: Cw, p: (0.027080047680861634, -0.11995736031495514) })`;
frame C is the same moved by (500, −300).

### MINOR 4. "Every such run lies within ε of the fillet's own circle" is false near ρ's band (measured, sure)

`crates/profile/README.md`, "Enclosing tangency" ("every run the window
drops lies within ε of the fillet's own circle"); the statement of the
class on PR 9013 as the brief quotes it.

A run of length x past the joint stands `x²·ρ/(2rR)` off the fillet's
circle. At the top of the window that is `K²ε²R/(2rρ)`, which is under
ε only for ρ above about 50ε. Measured at ε = 1e-9, r = 1: ρ = 1.2Kε,
run 0.98 W (0.82 rad of the leg): 3.78ε; ρ = 1.5Kε: 2.91ε; ρ = 3Kε:
1.34ε; ρ = 5Kε: 0.81ε. In the batteries 117 to 206 of 717 to 937
newly refused in-window legs stood past ε. The runs that are actually
dropped (a Zero fit landing on the anchor) are fine: worst 0.041ε over
9,769 landings. The sentence is true of the Zero window and false of
the K window.

### NOTE 9. The box-edge row is closed by deleting its sentence; its question has a measured answer (executed, likely)

`work/oneround/offset-circles-representation-floor-claim-is-false-at-the-box-edge.md`
asks whether an accepted corner at large scale and small ε can carry a
defect above ε that no gate sees. On the head at ε = 1e-12, r = 1000:
a stored fillet end stands up to 0.8ε (structured battery) and 2.2ε
(random battery) off its own circle, and a centre up to 34 u·s off an
offset circle. Main refused most of these bodies by the lever (one
message: "offset lever rho 1124 m is shorter than the 7938 m this
corner needs"). The row's closure should say this rather than only
that the sentence is gone.

### NOTE 10. A Zero fit can drop a long run where ρ is a few Kε (executed, sure)

ε = 1e-9, ρ = 12ε, r = 1, scene at (−892, −293): the offset circles are
decided tangent (clearance 0.36ε), the single centre stands 2.9ε from
either exact crossing, the fit reads Zero, and the fillet ends at an
anchor 0.202 m past the exact joint. The anchor is 0.24ε off the
fillet's circle, so the stored loop is right; the two circles lie
within 24ε of each other all the way round. This is the stretch
argument doing what it says, recorded because the dropped run is long.

## Per claim (extract)

- **P1, the centre.** Stands (executed) for decided crossings: worst miss of an offset circle 7.6 u·s on 4,833 structured arc × arc fillets and 41 u·s on 8,012 random ones (one at 229), against 4.6e5 to 7.5e5 u·s on main. Falsified as to the second lever: it is real, has a body, and nothing gates it (MAJOR 2).
- **P2, no verdict reads the joint.** Stands (read for the path doors, which branch only on the fit's sign; executed for fit against the exact oracle on the structured and six-frame batteries: 0 mismatches outside a band at 1e-6, 8 at 1e-9, all zero runs on a straight leg that main refuses the same way; the random battery's mismatches are MAJOR 1 and NOTE 10). The fit's currency is right on both nestings (`min` is R exactly on an outside tangency, ρ on a nested one; the leg-inside-the-fillet nesting is ρ < 0 and refused). Its rounding is not "at most u·s whatever R/ρ" where the centre itself is coarse: decided tangency (NOTE 10) and near tangency (MAJOR 2). `turned`'s branch is right by reading; no row pins it (MINOR 5). The pick (`fillet_select::nearest_joint`) still ranks on `R·θ`: see Style.
- **P3, frames.** Falsified: MAJOR 2 (head only at r = ρ = 30), MAJOR 3 (head and main). Otherwise 0 door verdicts differ across six frames (rotated and at the box edge included) on 6,090 and 6,576 designs at 1e-6 and 1e-9 outside the ρ band; main differs on 144 designs outside a band at 1e-9. One ulp of r: 0 flips on 5,440 positions on head; I did not reproduce main's 43 (my scan is coarser).
- **P4, the class.** Falsified: MAJOR 1. Section below.

## THE CLASS (P4)

What newly refuses on the head and built on main, on my bodies:

1. **A nested fillet whose run past its joint is inside its window.**
   A fillet that sits inside one of its legs' circles, with the leg
   continuing past the tangent point by less than `K·ε·R/ρ` and more
   than `ε·R/ρ` (and more than Kε, below which main refused too). Every door refusal of this kind is
   `Escalated(fillet_leg_fit)`. At ρ = 1.5Kε the window is two thirds
   of a radian, so a leg of 0.3·R refuses too. One body: the unit's own
   `nested(0.5, 1e-4, 0.6, 2e4·ε)` (`fillet_centre.rs`); battery A at
   1e-9, body 31. This is the class Ev was told, with the correction of
   MINOR 4.
2. **A fillet refused for a rival candidate** (MAJOR 1). Its own runs
   are decided, or it would land on its anchor; the refusal's margin
   belongs to the other centre of the same offset pair. Not the class
   Ev was told. Bodies B1 and B2.
3. **A Zero ρ.** None on my bodies: wherever I put ρ within ε of zero
   with a real fillet behind it, the carriers are tangent and both
   sides refuse `NoCornerForFillet`. On the unit's fixtures main
   refused in other words.

Counts, random battery (12,000 bodies per ε; all families, either turn,
r from 1e-3 to 1e3, rotated and moved frames):

| ε | built → refused | in class 1 | class 2 (exact attribution) | near a boundary |
|---|---|---|---|---|
| 1e-6 | 1,171 | 1,162 | 9 | 0 |
| 1e-9 | 1,127 | 1,122 | 3 | 2 |
| 1e-12 | 685 | 684 | 0 | 1 |

Structured battery (8,308 / 8,794 / 8,872 bodies): 840 / 843 / 647
built → refused, all in class 1. Nothing newly refuses on line × arc
with no nested leg, on outside fillets, or for a run on a leg that is
not nested. Class 2 has the same measure in anchor positions as class
1: `2(K−1)·ε/ρ` radians of the leg per rival centre.
