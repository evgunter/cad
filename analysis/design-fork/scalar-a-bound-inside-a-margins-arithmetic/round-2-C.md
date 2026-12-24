DESIGN ROUND 2: a bound inside a margin's arithmetic

## Position now

**What is computed from a bound is a bound: it can be decided, or stored as an `f64`, and nothing else. The arithmetic runs at the run's own scalar, on the value channel, in one type, `Held<T>`, which has no way back to a `T`.** A bound enters it by its number and a reading enters without its tangent. It leaves as a margin, or as an `f64` end read through the read door. The type records whether a bound went in, so a refusal's finality is computed and never declared. `least_turn`, `swept_along`, the reach and the volume need no `Held`: a constant, or an allowance that exists today, carries them. I now hold A's rule on where the arithmetic runs, and drop my `Interval` split and my `TurnArm`. I keep a type where A has a mark, and the two-part volume.

## D1. Where check 4 runs: at `T`, as A says. **Moved.**

Two things moved me, neither of which any of us cited in round 1.

**1. Ev has already ruled on it.** PR 8421, clause 3 (Ev, 2026-12-06: "the concept is good"): "Over a parameter box a lane computes at the pair", that is at `Sym<Interval>`, and "cannot take a moving value as a plain interval". It rejected by name the sort into lanes that may convert and lanes that may not, which is what my split was. DESIGN `[scalars]` carries it: `Interval` is for "a box in a chart's own coordinates **over fixed geometry**". The parked row `an-incidence-certificate-lifts-an-edges-residual-to-plain-interval-over-a-box` applies it to incidence certificates, `pcurve_cache` among them. Lifting through the door's bracket is allowed there only as a named interim. So B's rule and my split are the interim, not the final state.

**2. I ran it at `Sym<Interval>`** (`sure` for this case). A cubic net on a cylinder, moved along the axis by a parameter `h` over a box of width `w`; band zero 1e-4. The stored net and its twin move together, so `d` is truly zero.

| `w` | `d` by `certified_bracket` | `d` through the door | bounds by `from_computed` (today) | bounds as numbered nodes (A) |
|---|---|---|---|---|
| 1e-6 | up to 1e-6 | ≤ 1.2e-16 | certified | certified |
| 1e-4 | up to 1e-4 | 0 | **refused** | **certified** |
| 1e-2 | up to 1e-2 | 0 | **refused** | **certified**, envelope 2.0e-6 |
| 1e-1 | up to 1e-1 | ≤ 1.2e-16 | **refused** | **certified**, envelope 2.0e-6 |

So the brief's question has a named answer: **the net lanes' `d = |stored − twin|`**. Read by the plain bracket, which is what my round 1 and B's `Interval::from_certified` do, it is as wide as the box, and an envelope holding it cannot clear the band from `w` = 1e-4 up. My round-1 measurement could not see this, since `f64` and `Interval` have no identity.

- **What is left of A's reason if `d` alone is read through the door?** The identity survives, being inside `d`. What goes is the dependence between `d`, the radii and `v_reach`. That is width, not an identity; I have no case where it costs a verdict. Clause 3, not that loss, is what settles it.
- **All three of us missed a trap in the `f64` field.** At `w` = 0.1 the envelope's value channel reads 0.111 while the door reads 2.0e-6. The stored `f64` must be the *door's* upper end. Filled by `certified_hi`, as I wrote and as A's "certified bracket's upper end" reads, the record holds 0.111 beside a verdict taken at 2.0e-6, and the quadrature then charges 0.111.
- **What A's change does not fix:** with the net *and* the cylinder's frame moved by `h`, both spellings refuse from `w` = 1e-4. There `f_sup` itself is computed from plain brackets (`projected_hull_lane`). That is the parked row's work.
- My `Envelope::{Closed, Hull}` enum goes. `Held` keeps the node, so a closed-form total still proves zero, and with no bound in it a refusal keeps its exact finality. One body serves both.

## D2. A bound among several readings: `Held<T>`. **Held, with one change.**

| | A: `T::Value` and `under_bounds()` | B: brackets at `Interval` | C: `Held<T>` |
|---|---|---|---|
| Forgetting the mark compiles | yes | no mark; `Margin::bound` is never final | no mark to forget |
| Can reach a `T` where `Value = Self` | yes; a gate over `from_bound`'s callers | no | no, by type |
| `Sym` over a box | keeps the expression | loses it: D1's table by the plain bracket, dependence only by the door's | keeps the expression |
| Ideas in `predicate.rs` | a mark, its rule, an open `from_bound`, a gate | none new | one type; `HeldBound` stays sealed, minted by `Allowance` and `Held` |

- **Is A's the same final state, less the guarantee?** Yes, and it buys one real thing: helpers generic over `Real` (`Meters::over_at`) run unchanged. `Held` needs them bounded on the arithmetic they use (`+ − × ÷ max abs powi sqrt`), a smaller trait that `Real` implies. That answers A's fourth alternative: no second copy, and none of `Real`'s doors come along.
- **A's round 1 grants the hole:** "under `T: Certifies` ... it does not, and there a gate ... does the work". All of check 4 is such code. Ev asked on PR 7155 for a compile-time exclusion where there was a runtime one; that was about duals, but the reason carries.
- **Does B's lose a verdict the others keep?** With the plain bracket, yes: the mechanism in D1's table. For `face_turn` I ran nothing; it is a one-sided test far from zero, so I expect lost width and no lost identity (`likely`). B's `Arm<T>` also has no answer for `ReachBounds`, which takes the *least* of read and bound arms before any margin exists.
- **The change:** round 1 said a `Held` margin is never final. That would mark a closed-form refusal splittable for nothing. `Held` carries whether a bound entered, and arithmetic ORs it.

## D3. `least_turn`'s arm: `Lever<f64>`, as A says. **Moved.**

The sum has no customer. I named a sphere's radius in round 1; no production caller passes one, and I can name no other. The two lines are `Margin::levered_at(chord, arm)` and `Margin::sign_of(reach.at::<T>() * chord).less(2.0 * arm.length())`. A future caller with a `T` arm would read its lower end for the pole and its upper end for the conditioning, and can bring its own case then.

## D4. The volume: two parts, ends as `f64`. **Held, with a stronger reason.**

- **The reason:** at `Sym` over a box, a midpoint entering by `from_computed` is an opaque unknown, and the read door declines on any expression holding one. `Round::own_sum` then wraps the ends in `enclosure_hull`, whose node the door reads as its number alone. So *one* quadrature face makes the closed-form faces' whole sum unreadable through its expression. In two parts, `Margin::sign_of(closed).less(-quad_end)` leaves that sum its expression and gives the bound a numbered node. The mechanism is D1's; I did not run it on a volume (`likely`).
- **A's fourth `from_computed` caller is then not needed**, so the page's sentence stays as it is.
- **Readers.** Easier: `read_sign` and the claims (one `less` per end), `own_sum` (no hull), `interval_volume` and the re-derivation (no midpoint and pad to rebuild), `FaceFlux` (one copy of the enclosure). A little harder: whoever wants one number (Python, the GUIDE's examples, tests) reads the middle and half-width of the report, so `volume` and `volume_pad` stay as methods giving `f64`. A dual has no quadrature lane, so its `closed` is the whole volume, tangent included.
- **Type of the ends: `f64`**, through the door. Decisions no longer pass through the ends, so they only report. `Interval` would invite arithmetic at the scalar clause 3 withholds over a box, and `T::Value` would invite deciding on them again. The stored quadrature part stays an `Interval` while that lane computes at one.
- **To keep:** `own_sum`'s doc wants one verdict per check at every scalar. Two `less` decisions must still be recorded as that one check. I have not designed the record.

## D5. The words. **Moved from "one question for Ev" to (a): none.**

Row 1, second column:

> stays a bound: decided at `f64`, or carried by the margin it is decided in. It never becomes a `T`

Below the table:

> **What is computed from a bound is a bound.** It is decided, or stored as an `f64`, and nothing else. *Today's means:* a margin's allowance where one bound meets one reading, `Held<T>` where more meet, and the `f64` read through the read door.

"A place" needs no change.

This is **(a)**. "Never becomes a `T`" is the ratified row, and this paragraph is what it means for a number computed from one. Where the arithmetic runs is PR 8421's clause 3. `Held<T>` is a means, and PR 9181 says a ratified sentence's details are its current means. In round 1 I asked Ev whether a decision-only type may exist; that was asking Ev to approve a mechanism. The new words land with the code, and the PR body should say that the row's wording moved and cite 7155, 8421 and 9181. If you read the paragraph as binding more than the row does, the question is: "May a number computed from a bound be anything but decided or stored as an `f64`?", and I expect no.

## What I ran

One temporary test in `geom-brep`, reverted: 30 runs of `run_projected_checks` at `Sym<Interval>` (moved along the axis, moved with the frame, unmoved; five widths; both spellings). Numbered nodes were stood in for by `from_place`, which the read door reads as it reads a bound's node. The unmoved control certified in all ten. One carrier, one chart, no apex end. `Held<T>` is not built.
