# The lane's run of two forms of a rule for the double-double sign, and which curve each reader reads

Received 23:44Z on 2026-12-11 from the conic-distance-walk lane. These are the lane's
figures (its claims). Probe `oneround/conic-distance-walk-wip-alt-probe` at
`89f7b40a1`; rows `analysis/oneround/conic-distance-walk/r8/{v2,v3,edge}_LD{F,P}.tsv`.

The state both round-11 reports hold ("LD-W2i"): the local-lever pose; its undecided
arm reads the distance in double-double at the root ± ε/2 of arc; an unplaced root
refuses over the narrowest bracket whose ends read definite, opposite signs at
`Interval`; the sphere and wall walk arms on the same step.

Two forms of a check that shows the double-double sign, each added to that state:

- **F, a floor on the value.** The arm's two reads place the root only if each |δ|
  read in double-double is past 16·u²·box (u = 2⁻⁵³; box = the session box's size as
  the `f64` admission floor reads it, with u² for u). A read not past it is
  undecided and the root goes to the window.
- **P, a second pose.** The run's rounding reach with u² in place of u; decide
  `reach_dd·|δ′|/|C′| − L` with the slope δ′ read in double-double too (the same
  lever L). The arm reads signs only on that pose's definite arm; otherwise the
  window.

F and P give identical outcomes, and identical to LD-W2i without either:

| set | answered | main answers now refused | main refuses now answered | decided → different | roots beyond ε |
|---|---|---|---|---|---|
| v2 (2,982 rows) | 2,171 | 0 | 315 | 0 | 0 |
| v3 (3,426 rows) | 2,486 | 0 | 389 | 0 | 0 |

Edge rows (864): 229 right, 517 refused, 118 one meeting more (all end meetings, as
before), 0 missed.

Roots the new check sent to the window that LD-W2i had placed: 0 for F and 0 for P,
on all three sets.

The least margin by which a placed root cleared the check (placed roots checked:
edge 293, v2 1,122, v3 1,157):

| check | quantity | edge | v2 and v3 |
|---|---|---|---|
| F | least |δ_dd| / (16·u²·box) | 2.24e8 | 2.10e8 |
| P | least (reach_dd·|δ′_dd|/|C′|) / L | 2.28e11 | 4.56e11 |

So both checks pass every placed root by eight orders of magnitude or more; on these
sets neither ever changes an answer.

## The double-double square root

The probe's: s = the `f64` root of the high word, then one Newton step
s + (x − s²)/(2s) with s² exact through a fused multiply-add. On 400 random (x, y),
each log-uniform in [1e-3, 1e3], against a 50-digit √(x² + y²): relative error median
0.17 u², 99th percentile 1.03 u², greatest 1.57 u². So |error| ≤ 1.6·u²·ρ ≤
1.6·u²·box, about a tenth of the 16·u²·box floor. `hypot(ρ − R, z)` adds one more
such step and exact double-double sums: about 3.2·u²·box in all, still inside the
floor. No second Newton step is needed. (Measured, not proved.)

## Which curve is "the conic" in each reader today

- The `f64` walk (value, jet, fourth-derivative bound) and the local pose: the stored
  û, with v computed at `f64` as n̂ × û on each read (through `point_at` /
  `derivative_at`). That is a rounding of the stored frame, not the frame itself.
- The probe's `Interval` δ (the `Interval` arm and the bracket window's ends): the
  `f64` `u_ref` / `v_ref` widened to intervals. That is NOT the polar-factor
  enclosure that PR 7131's first decision prescribes for an `Interval` read of a
  stored frame.
- The double-double read: the stored û with an exact n̂ × û.
- `conic_oracle::exact::truth`: the polar factor of the stored frame.

The lane's matched oracle (stored û and exact n̂ × û, 50 digits) agrees with the
double-double read. The two "misses" of the double-double-ended window against the
polar-factor oracle are right against the matched one: the readers and the oracle
disagree only at the size of the frame's rounding, which on a real row (torus
R 100 / r 0.01, ε 1e-12) moves a crossing by 2.1e-11 m, about 2 Kε.

The lane's reading: the oracle should read the curve the certified read takes, so
that a disagreement is a reader's error and not a definitional one. The ratified
texts disagree: PR 7131 has an `Interval` read take the polar factor; the README says
"a conic is the curve its stored numbers state". The open row
`work/onehome/a-stored-frame-reads-as-two-curves-a-rounding-of-the-size-apart.md`
names that conflict. The lane leans to the stored û with the exact n̂ × û (it is what
the double-double computes and needs no orthonormalisation), says the choice is not
this unit's, and says that either way the probe's `Interval` δ should read the same
curve as the double-double arm before this state lands.

## Facts the orchestrator adds (checked on the tree and on GitHub at 23:46Z)

- The row `work/onehome/a-stored-frame-reads-as-two-curves-a-rounding-of-the-size-apart.md`
  exists on main.
- What a stored frame means is with Ev now on another `[ev]` PR (9007, "what a
  stored frame means, and how a rigid motion is made"), unanswered. Its recommended
  first decision reads: "the frame means the rotation nearest its three axes, the
  orthogonal factor R of the polar decomposition M = R·S", and "at `Interval` a
  product is kept as computed, and the frame is the enclosure of R (as on main
  today)".
