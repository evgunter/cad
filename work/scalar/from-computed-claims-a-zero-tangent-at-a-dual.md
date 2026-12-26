---
id: from-computed-claims-a-zero-tangent-at-a-dual
kind: issue
title: Real::from_computed returned tangent zero at a dual: what a solved value is, and the units that take every other re-entry off it
status: closed
opened: 2026-11-19
priority: P1
cost: H
refs: [dl5-has-no-arm-for-a-selection-whose-result-is-the-payload, census-rows-whose-bracket-read-re-enters-the-scalar-are-filed-as-payload-or-selection]
closed: 2026-12-25
pr: 11126
---

Filed by the SCALAR orchestrator, 2026-11-19; restated 2026-11-20 on Ev's ruling on PR 7155.

## What

`Dual::from_computed` was `Self::constant(T::from_computed(x))`: tangent zero, the claim that the value does not move with the inputs. Of the 128 calls a dual could reach by type, Ev's ruling took all but the solved values off `from_computed`, each as a unit with this row as its parent:

- `certification-interiors-are-closed-to-a-dual-by-a-marker-bound`
- `a-bound-to-decide-against-never-becomes-a-t`
- `a-place-is-an-f64-argument-answered-on-the-value-channel`
- `f64-built-data-is-built-at-t`
- `from-f64-is-split-by-where-the-number-comes-from`
- `the-stackups-tangents-are-checked-against-finite-differences`
- `a-solved-value-the-body-stores-is-admitted-by-its-check`

## The solved value (Ev, PR 7176, 2026-11-20)

Ruled: `crates/geom-core/README.md`, DL5.2's paragraphs after the table. A closed form stays in `T`; otherwise one door admits an `f64` candidate by the check at `T`, bounded `Certifies`, the one caller of `from_computed`, and only for a value the body stores. Round 15 traced each value forward and found three or four storing functions (`spline_face::settle`, `composite::crossings`, `replace_face::carrier_foot`, and by one reading `SplineWall::paths`); the five that only evaluate at the value are places and belong to `a-place-is-an-f64-argument-answered-on-the-value-channel`. `replace_face::corner_of_root` is `f64`-only by its lane.

Units added on that ruling:

- `a-solved-value-the-body-stores-is-admitted-by-its-check` (the door, and the gate that `from_computed` has one caller)
- `a-stored-solved-parameter-is-an-enclosure-of-each-members-root` (Ev's B: not now, likely needed for booleans over wide boxes)

## Also found, not yet filed anywhere else

- `SplineWall` finds its feet on an `f64` copy of its chart, which goes round `project`'s `CertifiedBounds` fence.
- `ExtentBall::of_overlap` has no callers.
- Two brackets decide outside `decide` (the census unit `census-rows-whose-bracket-read-re-enters-the-scalar-are-filed-as-payload-or-selection` re-sorts them).

## Ev, PR 9223 (2026-12-14): no fake zeros

On `[ev]` PR 9223, Ev on the zero tangent a dual reads through `from_computed`: "either that parameter is some quantized thing where the derivative really is 0, in which case presumably it'd be fine to map it, or it should not have fake zeros in the first place".
- The quantized case is a selection (DL5.3), which a dual takes on its value.
- Every other case is this row's end state: `from_computed` called only by the solved-value door, which cannot run at a dual, and by the place step, at scalars with no tangent.
- On main at the time, 85 calls were still owed, across 15 rows, and `scripts/gates/from-computed-sites.sh` marks each one.
- **Owed by this row once the last owed call goes:** the dual's `from_computed` has no caller. Take it off the dual by type, or failing that make it refuse loudly, so no new caller can bring a zero tangent back.

**2026-12-20 (`boxfinish/place-node`).** The place step no longer calls
`from_computed`: it calls `Real::from_place`, whose dual impl also
claims a zero tangent (a place moves with nothing), so the end state
above is `from_computed` called only by the solved-value door.

## `mint::computed_foot`, moved here (2026-12-14)

`crates/topo/src/pcurves/mint.rs` `computed_foot` was marked owed by `an-admitted-fit-is-a-pcurve-arm-of-its-own`. That unit makes a fit an arm of `Pcurve`. The foot builds a candidate iso line, which is no fit, so that unit does not discharge it. The marker now names this row.

## `mint::computed_foot`, read again (2026-12-24, `scalar/the-easy-owed-re-entries`)

It stays. The foot is Newton's `f64` answer, and what checks it is the probe
of the whole candidate iso line built on two of them, so it is a solved
value whose check is of the line and not of the number. The solved-value
door admits one number by its own check (`solved::decide_admit`) or a net by
its certificate (`solved::admit_net`), and neither has a form for a line
that a probe admits. A dual has no fitted lane, so `derive_chart_foot`
answers `None` there and no zero tangent is stored. What it needs is an
admission for a candidate line, with the probe as its check.

## `mint::computed_foot`, admitted (2026-12-24, `scalar/the-last-numbers-with-no-tangent`)

A line through measured feet is a proposal, as a fitted image is, and it
enters by the same door: `PcurveCache::admit_line` (geom-brep) builds it
at `T` inside `geom_core::solved::admit_net`, whose check is the row's own
certificate over the whole span, with the three-point probe in front. The
pcurve mint's measured rows and columns (`geom_brep::MeasuredLine`) stay
`f64` until then, and come out as `ChartImage::Certified`. A line whose
certificate refuses passes to the next, and in the end to the general
image. `computed_foot` is gone. The door is bounded `Certifies`, and a
dual has no fitted lane.

## What is left, by mark

`scripts/gates/from-computed-sites.sh` counts the sites and names the marks.
A dual reaches none of those still owed, by the compiler: the workspace builds
with `from_computed` answering at `Real::Value`. PR 11127 took away the one it
reached, `Cell::chosen`. The six left keep their own rows:

| Marker (work item) | Sites | Does a dual reach it |
|---|---|---|
| `f64-data-left-lifted-when-the-built-at-t-unit-closed` | `spline_trim`'s `Patch::surface` (two) and `bezier_cells` (three) | no: the scalar is its own `Real::Value` |
| `a-measured-chart-window-is-widened-at-t-by-an-f64-bound` | `RowAllowance::measured` (one) | no: bounded `Certifies` |

## `from_computed` off the dual by type, drafted (2026-12-24)

A scratch draft, not kept, required `T: Real<Value = T>` at every generic
production call, which a dual does not meet, and type-checked the
workspace's libraries. **38 source lines failed, and each one carries an
`owed` marker.** No door and no `found` step fails: each is already closed
to a dual by its own bound. So the marks hide no call that a dual can
reach, and once those lines go `from_computed` can leave the dual by type.

Two kinds of line stand beside those 38, unmarked, and each needs its own
answer before the method can go:

- **`Sym`'s own impl** (`crates/geom-core/src/sym.rs`,
  `Sym::from_computed`): it is generic over `T: Real` and asks
  `T::from_computed`, so it reaches the dual through `Sym<Dual>`. The gate
  files it as a scalar's own impl. If the method moves to a trait that
  only a scalar with no tangent has, `Sym<T>` has it where `T` does.
- **Ten test lines** behind a bound a dual meets:
  `crates/editor-core/src/mate/value.rs` 3119, 3120, 3121, 3137 and 3166
  (`T: SolveScalar`), `crates/geom-core/src/predicate/allowance_rows.rs`
  105 (`T: Decide`, and run at `Dual<f64>`), and
  `crates/geom-core/src/spline/plan_inputs.rs` 1043 (`T: SpanLocate`, and
  run at two duals), 1217, 1224 and 1230 (`Sym<T>` over `T: Real`). A row
  that runs at a dual needs another entry, such as `from_f64` for a
  fixture's own number. The others need the bound.

What the draft did not see: a call spelled at a concrete scalar, the
`viewer` crate and the demos (neither spells `from_computed`), and
`from_place` and `from_f64`, which it left alone.

## Off the dual by type (`scalar/from-computed-leaves-the-dual`)

`Real::from_computed` answers at `Real::Value`, the scalar without its tangent.
Where a scalar is its own `Value` that is the scalar itself, so a call there
reads as before. At a dual it is the base number: a caller open to a dual that
takes the answer for a `T` does not compile (a `compile_fail` on the method).

Two other forms were weighed. A `where Self: Real<Value = Self>` on the method
would be repeated at every generic caller that has the method through a wider
bound, `Sym`'s own impl among them, where the return type needs no bound. A
trait that only a scalar with no tangent has would be named at every caller,
beside the `Value = T` that each already writes to say the same.

What the type does not hold, the gate still does: at a scalar with no tangent a
caller can take the number for data, so each call carries its mark. `from_place`
claims a zero tangent by rule (a place moves with nothing) and is not in this.
**`from_f64` still lets a computed number into a dual with a zero tangent**, and
no type stops it: `scripts/gates/from-f64-allowlist.sh` marks each site, and
those owed are on `from-f64-sites-the-split-left-on-the-bare-door` and
`an-edges-parameter-ends-enter-a-carrier-piece-as-constants`.

## Closed by PR 11126 (2026-12-25)

`Real::from_computed` answers at `Real::Value`, so no call can hand a dual a
zero tangent by it. The six marks still owed keep their own rows (the table
above), and no dual reaches one. Of what "Also found" lists,
`ExtentBall::of_overlap` is gone, `SplineWall`'s feet closed with PR 8148, and
the two brackets are on
`census-rows-whose-bracket-read-re-enters-the-scalar-are-filed-as-payload-or-selection`.
The way in through `from_f64` is on the two rows named in the section before.
