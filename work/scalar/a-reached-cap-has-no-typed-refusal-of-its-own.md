---
id: a-reached-cap-has-no-typed-refusal-of-its-own
kind: issue
title: A cap reached has no typed refusal of its own: each cap types its own, some stand as Limit (the not-yet class), and the caps are fixed constants
status: open
opened: 2026-12-11
priority: P1
cost: H
design: true
---


## The finding

Every iteration or work cap in the kernel types its own refusal:
- the image function's knot-insertion cap: `IMAGE_ROUNDS`/`IMAGE_KNOTS`, `ImageRefusal::Miss`, in limb 2's words, on PR 7537's `carrier_image.rs`;
- the SSI sweeps' `CellBudget`;
- the box drive's `Budget`;
- the measurement door's budget (`[tolerance.measure]`, the only caller-stated one).

They stand under different classes:
- Some render the not-yet ending (`geom_core::ladder::Ending::NotYet` → `Refusal::Limit`; `geom_brep::recourse::not_yet`), which is for a way through the kernel has not written.
- Some read as something else entirely: `work/boxfinish/a-budget-refusal-drops-the-node-it-stopped-on.md`, `work/certread/a-gate-rejection-of-a-decided-enclosure-bisects-to-budget.md`.
- The image cap reads as a refusal of the edge.

Every cap but the measurement door's is a fixed constant.

## Decided (Ev, PR 8918, 2026-12-11)

- **A cap reached is a typed failure, never a panic.** "It will always be possible to have something complex enough that it exceeds iteration caps."
- **There is one consistent typed way to say a cap was reached.** "We should have a consistent way to indicate typed failures because of hitting a cap."
- **It is not "not yet".** "If 'not yet' is for things that aren't implemented, i don't want it here, if it's something that will always remain reachable in principle." A larger cap reaches it, so it is its own class, apart from the not-yet ending.
- **The caps become configurable.** "The caps should eventually be configurable."

## What is owed

- The design: one cap-reached refusal. It names the cap and its value and carries how far the work got. It gets a standing and an ending of its own, whose recourse is the cap. Caps are read from options rather than constants.
- A census of the kernel's caps, moved onto it.

The first user is SSIEDGE's follow-on to PR 8918: on a spline chart, an image whose refinement reaches its cap ends with this refusal and never refuses the edge.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  Ev decided on PR 8918 that there is one way to say it, and each new
  cap adds another.

## The design (2026-12-23)

PR 10010, approved by Ev on 2026-12-23. Weighed by two designers in three rounds, who agree. The rule is in
`docs/DESIGN.md` `[failure]`, with `[loud-failure]`, `[failure.taxonomy]`
row 6, `[tolerance.recourse]` and `[tolerance.measure]`. It changes one
thing in what this row asked for: a search that *stalls* is not a cap
reached, since a larger cap would not help it.

**The means, for whoever builds it:**

- One counter in `geom_core`, which grows out of `bisect::Budget` and
  `descent::Work`. When it runs dry it leaves a token in the refusal: the
  cap's name, its unit and the amount allowed. What was reached rides in
  the question's own refusal, as its own kind of reading.
- `Refusal::Capped`, the standing, is made only by a loop that has a
  floor or a stall rule, which speaks first. A loop that has neither keeps
  its kernel-limit ending, with the token as its payload. So a script
  retries on the standing and never on the token.
- The standing ranks first among a ladder's kept refusals.
- The factor is a whole number, at least 1, and an argument from the
  public call down to the question that makes the counter: a refusal that
  depends on it is part of what a function returns (`Tol`'s docs give the
  same rule for ε). It is no part of `Band` or `Tol`, enters no key, and
  does not touch a budget that a caller states itself.

**Units, each right by itself:**

1. The class, the factor and the offset fit, about 24 signatures. The fit
   has every part already: its stall is an arm of its own, and more work
   continues the same rounds. `validate::classify_offset_fit` files its
   `WallReached` as in band today, though no band decided it.
2. The suites run with every cap halved and doubled, comparing the bits of
   whatever answers at both. It says which sites unit 3 has to cover.
3. The sites where a spent bound starts another construction. Read in the
   code and not run; no input is known that shows one:
   - `carrier_image`'s second build, with breaks where the path lands on a
     side: take the breaks whenever it lands on one;
   - limb 2's `HullStop::Work`, which `ssi/refine.rs` answers with a refit
     and `ssi/ends.rs::branches` with the march: part of the construction,
     so its docs say so;
   - limb 3's cover, whose spent bound passes on to a narrower tube: the
     same;
   - `spline_implicit`'s `Declined::Budget`, which hands over to the whole
     reading, though more cells might have found the section in the band:
     the same, with a constant of its own, since it shares `SSI_MAX_CELLS`.
4. The bounds that mix a stall with a cap: `carrier_image::capped`,
   `ruling::spent_on`, the `Resolution` arms.
5. A floor for each piece walk that has none, after which it takes the new
   standing.
6. The other sites, by census (about 150 constants, of which about a third
   can end in a refusal), and then a gate: no counted loop outside the
   counter. When a question under a ladder first reaches a cap, look again
   at what unit 1 left ("Left for unit 6", below).
7. An evaluation reports the factor that its answers needed.
8. **Weigh one shared cap** in place of a cap for each question. Ev on
   PR 10010: "a shared pool is fine and may be better; it's totally
   legitimate for whether a face runs out of budget to depend on how much
   budget was used before it started (since, per 2, it doesn't affect
   geometry)". That was the only reason the PR gave against one.
   - *For it:* a hard face gets what the easy ones leave, so fewer
     refusals for the same total; and the total is what bounds the wait.
   - *What it has to meet:* which questions are refused is an output, so
     no thread schedule may reach it (`[determinism]`): faces walked in
     parallel take fixed shares, or settle in slot order. The caps count
     in unlike units (samples, cells, rounds), so they need a common one.
     One operation is the widest it can span as it stands, since an
     evaluation takes finished operations from its cache, and a wider
     pool would answer by what was cached. A budget that a caller states
     for a measurement stays its own.
   - *When:* after unit 2, whose runs show how far the questions stay
     from their caps. Until then unit 1 hands the allowance down as one
     opaque value, so that a pool changes what is in it and no signature.

## Unit 1 (built 2026-12-23)

The class, the factor and the offset fit are in. The names later units
build on: `geom_core::work` (`Cap`, `WorkAllowance`, `Counter`, `RanOut`)
and `geom_core::descent` (`Descent`, `Capped`), and the standing
`Refusal::Capped`. A question that takes the factor asks
`WorkAllowance::of` for its cap; one that no call hands an allowance yet
states `Allowed::fixed`, which is how the hull subdivision, the cover, the
section refinement and the quadrature stand.

Decided on the way, for the units after it:

- **A cap met on an idle round is not a reached cap.** The stall rule lets
  one idle round pass, so a cap there is neither finding: nothing shows
  that refining still narrowed the bound. The fit refuses it as
  `IdleAtWall`, the kernel's limit, with the cap as a payload. More work
  can answer such a fit all the same: a ruled patch that twists by 0.2, a
  megametre from the origin, is `IdleAtWall` at 1 and fits at 2
  (`d = -0.05`, a tolerance of 1.07e-9).
- **A fit with no finite bound yet can still be narrowing.** A round's
  progress (`geom_core::descent::Reach`) is the share of the question with
  no bound yet, and then the bound. So the fit has two refusals for a cap
  met with cells still open: `OpenAtWall`, a reached cap, where the last
  round closed some of the chart, and `BoundNotFinite`, the kernel's limit
  with the cap as a payload, where it did not. The share is of the question
  itself, by a measure that cutting it finer leaves unmoved: the chart's
  area, not a count of cells, which one marking moves with nothing newly
  bounded.
- **What that costs:** where no cell has closed when the work runs out, the
  loop cannot tell a fit that more work answers from one that none does,
  so it claims no cap and a script that retries on `Capped` alone stops.
  The quarter cylinder at a tolerance of 1e-3: `d = 1e-8` is a reached cap
  at a factor of 1 and fits at 2; `d = 1e-9` is refused as the limit at 1
  and 2 and fits at 4; `d = 1e-12` has every cell open up to a factor
  of 32.
- **A `Capped` comes out of a `Descent` and a token whose cap the factor
  reaches**, and is never a literal. `Descent::ended` asks the stall
  first. That the `Descent` is the loop's own is a rule for whoever writes the loop: a
  `Descent` of one round made on the spot would claim one too. A loop with
  no stall rule gets one first (unit 5).
- **A refusal crosses no factor, and an answer crosses any.** A prior
  serves no refusal, nor a part's row that holds one, a drive's store is of
  the factor that it was filled at, and a build of record that refused anything, a cap reached or not,
  is the record of runs at its own factor alone.
- **A refusal that holds another answers for its cap.** Which refusals of a
  node hold one is one list, `NodeErrorKind::holds`, which `capped`, the
  chain of carried refusals and the viewer read.
- **A fitted face is measured at rest, not fitted again**, so its check
  takes no factor. That is the fit alone: the injectivity question and the
  clearance walk are asked at rest too, each with a pair budget of its own
  that a later unit takes up.
- `bisect::Budget` stays (unit 6): its loops have no stall rule to speak
  before it.

Measured, for whoever sizes the caps:

- A shell whose walls are fitted costs far more after the fits than in
  them. The twisted loft of `sweep`'s rows, shelled at 0.05 m in a release
  build: about 3 s for a wall's fit to reach its cap, and one to four
  minutes for the shell where the fits certify, in the sections between
  them.
- A shell refused at the fit's cap and built at a larger factor: `sweep`'s
  twisted loft turned by 0.6, shelled at 0.05 m at ε 1e-9, on main as merged
  on 2026-12-24. At 1 it is a reached cap after 2 s, and at 2 it builds in
  400 s of a release build, so no test runs it. Others whose walls fit at 2
  stop at a section of the fitted walls instead, as some that fit at 1 do
  (turned by 0.5, or by 0.3 at ε 1.3e-10):
  `work/shell/a-shelled-loft-stops-at-a-section-of-its-fitted-walls.md`.

Left for unit 6, none of it reached while the offset fit is the only
question that is capped, since no ladder asks it:

- **These file a reached cap with another class**, and each has to say which
  is right once one can arrive. With an abort: `boolean/join.rs`,
  `boolean/shell_witness.rs` and `solid_contain.rs`, in their match on
  `Ranked`, and `link.rs` in the second of its two. With a limit:
  `chord_join.rs`, and `link.rs` in the first. With an unsettled question:
  `ray_walk.rs` (twice), `stands.rs` and `boolean/stretch_reading.rs`.
- **`topo`'s `clearance.rs` has a cap of its own**, `NEAREST_STEPS`, added
  after unit 1 was built and not on the counter.
- **That list is from a search for `Ranked::Capped` and `Refusal::Capped`**,
  so a `_` arm or a `matches!` that names neither is not on it.
- **A ladder can keep a reached cap and answer at a later rung.** Its answer
  is the same at any factor, but the evidence kept on the way is not, so a
  log that prints it differs by factor.
- **At the largest factor there is no larger one**, and the recourse still
  asks for one (`Capped::lever`). A token with no factor would claim no cap
  there, which makes `IdleAtWall`'s and `SeedOverCap`'s words untrue in
  turn, for a factor of four thousand million.
