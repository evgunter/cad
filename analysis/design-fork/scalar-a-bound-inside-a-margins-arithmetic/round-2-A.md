DESIGN ROUND 2: a bound inside a margin's arithmetic

Read and run at `729711c14`. Nothing pushed.

## Position

**What is computed from a bound is a bound, and it never becomes a `T`.** Where the result is a bound (a certificate's envelope, a quadrature's enclosure), the arithmetic runs in `Interval` and the result is stored as `f64`. Where the result is a margin, bounds first combine with bounds; what is left rides as the margin's allowance, and where it meets several readings it goes in a type over `T::Value` whose only exit is a margin that is never final. `from_bound` stays sealed inside `predicate.rs`, no quadrature midpoint enters `T`, and `from_computed` gains no caller. I move to C on D1, D2 and D4, keep my answer on D3, and now think Ev has nothing to decide.

## D1. Check 4: moved, to C's split

The net and fitted lanes run in `Interval`; the closed-form lanes stay at `T`, where no bound takes part. (`likely`)

**No lane has both a bound and an identity at `Sym` that still decides something**, in what I read and ran. The only candidate is the one I named, `d = |stored − twin|` on a net. It does cancel, but the hull has already lost the same cancellation: `projected_hull` reads the twin's controls by their own value brackets. I ran check 4 at `Sym<Interval>` with a spline carrier and its cylinder both moved by `x ∈ [0, w]`, the image stored before the move (band 1e-3 / 1e-2, the `quarter` and `bulge` carriers of `by_turn_rows`):

| `w` | `d`, its own bracket | `d`, through the read door | `f_sup` (quarter) | check 4 (quarter / bulge) |
|---|---|---|---|---|
| 0 | 0 | not asked | 5.6e-4 | passes / passes |
| 1e-4 | [0, 1e-4] | [0, 4.4e-16] | 7.5e-4 | passes / passes |
| 4.5e-4 | not printed | not printed | not printed | in band, `Envelope` / passes |
| 1e-3 | [0, 1e-3] | [0, 4.4e-16] | 2.5e-3 | in band, `Incidence`, **marked final** / the same |
| 1e-2 | [0, 1e-2] | [0, 4.4e-16] | 2.0e-2 | `ResidualExceeded` / the same |

`f_sup` grows by about `2w` and refuses on the incidence term, whatever `d` reads. This covers one chart, two carriers and one translation; cone, sphere, torus and apex ends were not run.

What is left of my reason is one instruction to the builder: **form `d` at `T`, then take its bracket through the read door (`door_bracket`), not `Interval::from_certified`**, which reads the value's own enclosure (its `Sym` impl is marked owed for that). Then nothing is lost if the hull ever reads through the door too.

B's version, everything in `Interval`, gives up the closed-form lanes' proof of a zero total by identity, for no gain: those lanes hold no bound.

## D2. A bound among several readings: moved, to C's `Held<T>`

My case for bare `T::Value` was that check 4 passes through `Meters`, which is generic over `Real`. D1 removes it, and what remains is six sites with a small set of operations.

| | A: bare value and a mark | B: brackets, then `bound_levered` | C: `Held<T>` |
|---|---|---|---|
| Forgetting the mark | compiles | cannot happen | cannot happen |
| Reaching a `T` where `Value = Self` | possible; a gate must catch it | no | no |
| `Sym` over a box | keeps cancellation | loses it between operands | keeps it |
| Ideas to hold | a mark, a gate, an unsealed `from_bound` | none new | one type; `from_bound` stays sealed |

**A's form is C's less the guarantee; it buys nothing.** C's operation list needs `/` and `min`: the sector charge is `arm / min(arm, within)`.

**B loses no verdict I can name.** `WedgeWalk::carry` and the seam's arm gate accept only a definite positive sign, so a lower end serves. Two things still count against it. The sector charge (`CutOnRay`) reads other signs over a quotient of arms, so one end is not enough there. And each operand's bracket would have to be the door's at every site. If the type is not wanted, B is the fallback for `carry` and the seam gate.

One simplification for whoever builds it: `chart_arm_over` bounds its arm by the reach it was given, so `crossing_arm`'s `arm.min(below)` is always the bound once a spline face takes part.

## D3. `least_turn`'s arm: held, `Lever<f64>` (`sure`)

The sum has no customer. C's named caller, "a sphere's radius", and B's `Held` variant for one do not exist on main, as your first fact says. C's reason against an `f64` lever (a radius read at `T` loses its identity at `Sym`) is sound for `Lever` in general, which keeps its `T` form, and does not touch this door. If such a caller comes, the variant can be added then.

## D4. The volume's store: moved, to `closed: T` beside `quadrature: Option<Interval>`

What moved me is that my form keeps a `from_computed` whose only purpose is a midpoint nobody needs at `T`, and pays for it by amending the page. That midpoint is an unknown at `Sym`, so it also makes the whole volume of a mixed body unreadable by expression, its closed-form faces included.

Each reader in the second form (by reading, not built):

- **Role and sign** (`read_sign`, `own_sum`): `Margin::sign_of(closed).less(−q_end)`, end by end. Today `own_sum` takes a hull, which the read door reads as a number and nothing more.
- **Claims** (`relation_step`): the margin already carries `less(change)`. The quadrature's end is an `f64` too, so they add, rounded outward: `sign_of(bound + τ − closed).less(change + q_hi)` for `≤`, and the mirror for `≥`. `bound − closed` stays an expression at `T`.
- **At a dual**: `quadrature` is `None` and `closed` has its true tangent, as now.
- **What my form makes easier**: one number for reports (`emit_topo`, Python, the demos). It becomes an accessor that returns the middle as an `f64`.

**The ends are `f64` (C), and only for reports.** No decision needs an end as a value. B's `Interval` ends would bracket `closed` before the claim's bound meets it, and lose that cancellation over a box. My `T::Value` ends have no reader left.

One caution: `less` with a negative bound does not fit `no_smaller_bound_decides`, which assumes a bound shrinks toward zero. It does no harm here, because under `Band::enclosure_sign()` almost nothing is in band, but its doc should say so.

## D5. The words, and Ev: moved, to (a)

Row 1, second column:

> stays a bound, and so does what is computed from it. It never becomes a `T`. *Today's means:* it is decided at `f64`; or carried in the margin, as its allowance or, among several readings, in a type whose only exit is a margin; or, where the result is itself a bound, computed in `Interval` and stored as an `f64`

"A place" needs no change, and neither does the sentence on `from_computed`'s three callers. The reach needs none either: the constant row already covers it.

**This is (a): it restates and binds nothing new** (`likely`). The ratified row decides that a bound never becomes a `T`, and all three means obey that. By Ev's rule on PR 9181, "carries it as an allowance" is the means of its day and not a limit on others. That a refusal under a bound is never final is already E6 (PR 10008). My round 1 question existed only because I opened `from_bound` and added a caller to `from_computed`; both are gone. So the text can land with the code that changes the means, and its PR should say so for Ev to see. If you judge that a new type in the margin's doors is itself a choice, the question is C's: "may a decision combine a bound with several readings in a type that can only be decided on?"

## Found while measuring

- **Lost finality is now shown, not only argued.** At `w = 1e-3` check 4's in-band refusal has `terminal_sliver: true`, on both carriers, though each certifies on a smaller box: the bulge at 4.5e-4, the quarter at 1e-4. `Margin::bound` is never final, so the `f64` form fixes this.
- **A defect none of the three designs fixes.** At `w = 1e-2` check 4 answers `ResidualExceeded`, a definite refusal, though the pair is one shape translated and certifies on small boxes. An upper bound past the band does not show that the residual is. `Margin::bound` would decide it positive in the same way. An envelope's verdict should be "passes" or "open", never "fails". I did not check whether the drive splits on `ResidualExceeded`; if it does, the cost is only the wording. It deserves its own row.
- **Round 1 correction.** I wrote that running check 4 at `Interval` "loses cancellation at `Sym` over a box". True of `d` alone, but by the table above it changes no verdict there.
