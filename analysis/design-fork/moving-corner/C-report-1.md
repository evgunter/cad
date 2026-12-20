# Design report: what the embedding question certifies beside a corner that moves across a family

## Recommendation (likely)

Certify the family, and do it by making the departure read through E12's door. Do not change the drive, the budgets or what a family verdict promises. Wherever the departure reads a margin that its proof relies on being an identity of the construction, it reads that margin at the lane scalar `T` through E12's door, not on the interval the walk lowers `T` to. Such a margin is "this corner lies on a separator built through it" (the order-zero reading). The leaving rates at that corner are the next candidates. The door reads on the intersection of the interval with the expression's certified enclosure, and decides `Zero` by normal form. At `Sym<Interval>` the moving corner's offset off its own separator is then the zero polynomial at every member, and the notch families certify as leaves, the way each member already does.

Why: the refusal is E12's founding defect, which has reappeared at a door E12 does not reach yet. E12 describes an identity whose two sides are evaluated into two separate intervals from one parameter, with an enclosure of `[0, c·w]`, so that "a leaf goes definite only below ~ε/8 of width". That is the measurement here: leaves certify only once their width is about the band. Ev opened E12 to fix exactly this ("we need to make this parameter-aware so it's usable; that's the whole point of this machinery", ERROR-DESIGN E12, ratified on #1712, in Ev's own words). E12 also says the operation-by-operation interval "may settle a read, never leave one unsettled". The embedding walk leaves such reads unsettled on the interval alone.

## Premise check (report first)

1. **"No reading reads the box twice" is true of each value read by itself. It is false of the reading that stops.** (likely)
   - `topo::clearance` lowers every `T` to `Interval` at its door. Its module doc: "The door is generic over the lane scalar and the arithmetic is not. Every surface, curve and point the door reads is lifted through `Interval::from_certified`". The doc on `embedded` adds that `Sym` answers "through the crossing `Sym<Interval>` takes". So at `Sym<Interval>` the walk sees an interval-coefficient body, and the expression channel is dropped at the door.
   - `planes_through`' doc says each member's plane passes through its own edge, so the plane vanishes on the listed cells for every member. That holds by membership. But a corner presented at a listed vertex is read zero by value: "ψ's value at the corner as presented, over |∇ψ|, decided within ε" (`injective.rs`, "A corner at a listed vertex"; DESIGN `[topology.tiers]`, today's means of the order-zero reading).
   - Here `ψ = n(h)·(x − q(h))`, evaluated at `x = corner(h) = q(h)`. That is zero at every member. Its interval is `n·(q − q)`, about `2·|n_y|·Δh` wide (`Δh` is how far the corner moves over the leaf), and it decides within ε only once `Δh` is near the band. The corner is read twice, once as the anchor `q` and once as the presented point, and the member checks (1.00–1.04×) tested each operand, not their difference.
   - This fits every measured stop. The 65k budget is spent on pairs whose faces present and that no separator through the corner parts. Narrower leaves trade the budget for the typed depth floor (`Uncertified{…, Departure}`). Single-height leaves certify at width ≈ the band, whatever the turn, so the stop is the corner's position, not its turn.
   - **Unchecked:** I did not instrument `sign_on`. The probe that settles it: in `round-hole-measure/instrument3.patch`'s harness, at a single-height leaf of width 1e-6 at 0.46°, log which `sign_on` reading is unsettled. My claim predicts the order-zero corner value under a `planes_through` or `one_shared_vertex` plane, and not a rate.
2. **The brief's diagnosis, "the members' own spread", is the wrong frame.** The spread is real, but the proof never needed the corner's position. It needs the corner's position relative to a separator built through that same corner, and that relative position is identically zero. What is missing is a relation the lowering drops, not a reading that is too wide. So this case belongs to the question's arithmetic, not to the drive and not to the family's representation. (likely)
3. **The brief's "not split into leaves of any practical width" holds, but only because of 1.** Under the recommendation a leaf's width matters to the departure only through the rates, which the measurement found decided (the leans' signs over the leaf).

## Ratified text

- E6/E7 (a budget refusal is refused mass): unchanged.
- `[topology.tiers]` "A stored bracket enters as itself, and the verdict then holds for the whole family": unchanged. A verdict read through E12's door is still a verdict on every member. I started a provenance check on this sentence (`git log --all -S`), but it had not returned when I wrote this, so I am treating it as unverified. The answer does not change it either way.
- `[topology.tiers]`, today's means of the order-zero reading ("the value of the separator's implicit at the point the corner is presented from … decided zero at the band"): the principle stays. The means becomes "read at the lane scalar through E12's door". This is the kind of detail Ev's PR 9181 ruling treats as replaceable means. It is a wording change that lands with the code, not a second decision.
- The clearance module doc's "the arithmetic is not [generic]" is agent text, not ratified (no `[ev]` trail found). It changes for these reads.

## The options as final states

**A. E12 reaches the departure's anchored reads (recommended).**
- **What it makes true.** The departure carries, beside its interval values, the `T` values of what it is anchored on:
  - each shared vertex's and shared edge's stored point and direction, from the body at `T`;
  - each anchored plane's `n` and `q` (`planes_through`, `one_shared_vertex`, `wedges_apart`'s plane), built at `T`;
  - each presented corner's point.

  `sign_on`'s order-zero reading and the rates read at a listed vertex (the leans) go through E12's door. The interval stays the fast path: it settles most reads at `f64` and at narrow boxes, and the expression is asked only where the interval leaves a read unsettled. That is E12's structure, unchanged. Cells, presentation geometry, distances and the drive stay interval. The kernel already makes `T`-side reads inside this walk: point-in-face (`cell_region`) and the depths (`parted_in_depth`).
- **Consequences.**
  - The round-hole document's 10 refusing asks, the V-notch tip (± 0.0005) and the slot floor (± 0.001) should certify per leaf, provided their corner's offset reading cancels by normal form. That holds where the presented corner is spelled from the same stored vertex as `q`.
  - Where it is spelled differently (from a pcurve, or an iterated root), the plain form may not cancel. The fallbacks are then the expression's enclosure (first order in `h`, which narrows the offset to about the curvature of the motion) or the registered-identity door, whose allowlist would have to admit this site.
  - The graph separator's corner value is read off a root (`Psi::corner_value`). E12 gives no expression for an iterated value in a box of real width, so graph-only corners stay refused. That is honest: no identity is available there today. (unsure whether the plate notch needs the graph separator)
- **What it leaves possible that should not be.** A departure stop at a moving corner whose identity the tier cannot see. That refusal stays typed and named, as now.
- **Reversibility:** high. It is a reading's scalar, behind one door.

**B. The whole walk at `T` (the general form of A).** Every cell read is made at `Sym`, with cell coordinates as symbols. This is cleaner in principle: there is no line between "anchored" reads and the rest. But E12's DAG has no cell variables (its symbols are the document's parameters only, and its literals are point bits), so B needs a new symbol kind for cells. The walk's millions of reads would also pay `Sym`'s cost wherever the interval does not settle. Its other reads, the distances between parts that do not meet and signs read away from the shared part, are gaps that the lowering loses by a factor of about 1 (measured: 1.00–1.04×). A is B restricted to the reads whose margin is an identity, which is where the lowering costs more than a constant factor. A is my lean, but B is defensible if a later case shows an identity read over a cell rather than at a vertex. (likely)

**C. The drive owns it.** Change E6/E7 so that a departure stop counts as `Indeterminate`, and the drive splits further. It needs about 1e7–1e8 leaves, as measured. It treats a lost identity as a width problem, which E12 already rejected for the funnel. It loses. (sure)

**D. An early typed refusal**, for example "a corner moving by more than the band", raised before the budget burns. This is honest and cheap: about 10–30 s saved per ask. As a final state it refuses whole families every member of which is clear and provably so, which contradicts E12's purpose. It would be worth having only as a fail-fast while A lands, and it is not the answer. (sure)

**E. The family verdict promises less** (per member, sampled, or at the nominal). That is unsound: "the verdict then holds for the whole family". It loses. (sure)

**F. Re-represent the family so the corner is fixed** (a chart per member, anchored at the moving vertex). That is A's correlation obtained by rebuilding geometry. It duplicates in representation what the expression DAG already carries, so the same fact would be represented twice. It loses to A. (likely)

## Worked example: ask 11's refusing pair

- The cap `1v1` (plane `z = 1`, a chart fixed across members) has a cell holding the corner `q(h) = (0.5, h, 1)`, with `h ∈ [−0.031, −0.008]`. The wall `4v1` passes through `(0.5, h)` and `(1, 0)`, and its direction is `d(h) = (0.5, −h, 0)`.
- A separator through the shared edge `14v1` has the implicit `ψ(x) = n(h)·(x − q(h))`, where `n` is built from `d(h)` and the faces' normals.
- **The order-zero reading, which is the one that stops today:**
  - At `Interval`: `ψ(q) = n·([0.5, 0.5], [−0.031, −0.008], 1) − n·(same)`, about `±0.016`. That is far outside ε, so the reading is unsettled at every depth: the depth floor, or the budget.
  - At `Sym`: `ψ(q(h))` has the normal form `n(h)·(q(h) − q(h))`, which is `0`. It is decided `Zero` at every member.
- **The rates:** `n(h)·d_cap(h)` and `n(h)·d_wall(h)`. Each is a function of `h` alone, and the measurement found them decided over the leaf (the leans read `−s/√(s² + 0.25)` and are signed at every member). So the piece pair parts per leaf. The cell rectangle enters only as an extent bound, which does not matter for planes.

## For the orchestrator

- **Assumed, not traced:** which separator a single member certifies with (`planes_through` or `one_shared_vertex`/`wedges_apart`). If the graph separator, A does not reach it (see A's consequences).
- **Assumed, not traced:** that the presented corner and `q` are spelled from one stored vertex at `T`. This is what decides whether the plain form cancels.
- **The probe in premise 1 should run before the `[ev]` PR.** If it shows the stop is a rate rather than the order-zero value, my mechanism is wrong. The direction (E12's door, not the drive) would probably still hold, but less surely.
- **A residual I did not weigh:** the first section's straddling cells (`along`'s span, where the presentation differs per member). The last measurement found that they do not bind, but they may bind once the order-zero reading clears. A member-uniform presentation (read a cell by the nearest corner's sector whenever no other feature is near, whether or not the vertex is decided in the cell) is the matching fix.
- No defects filed off the question.

designer C

---

Addendum to designer C's report. The provenance check I had left open is resolved. The `[topology.tiers]` sentences "An exact value `x` enters as `[x, x]`. A stored bracket enters as itself, and the verdict then holds for the whole family" are Ev's own wording from PR 6821, committed in 87db1f5bc3 on 2026-11-12 ("DESIGN [topology.tiers]: an exact value x enters as [x, x] (Ev's wording, PR 6821)"). My recommendation (option A, reading the anchored margins through E12's door) keeps that sentence unchanged: a verdict read through the expression still holds for every member. The ratified principle and the recommendation agree. — designer C
