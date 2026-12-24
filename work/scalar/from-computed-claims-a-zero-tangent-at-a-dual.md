---
id: from-computed-claims-a-zero-tangent-at-a-dual
kind: issue
title: "Real::from_computed returns tangent zero at a dual: what a solved value is, and the units that take every other re-entry off it"
status: open
opened: 2026-11-19
priority: P1
cost: H
refs: [dl5-has-no-arm-for-a-selection-whose-result-is-the-payload, census-rows-whose-bracket-read-re-enters-the-scalar-are-filed-as-payload-or-selection]
design: true
---

Filed by the SCALAR orchestrator, 2026-11-19; restated 2026-11-20 on Ev's ruling on PR 7155.

## What

`Dual::from_computed` is `Self::constant(T::from_computed(x))`: tangent zero, the claim that the value does not move with the inputs. Of the 128 calls a dual can reach by type, Ev's ruling takes all but the solved values off `from_computed`, each as a unit with this row as its parent:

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

The admission for a line is `geom_core::solved::decide_admit_line`: the
line is built at `T` from its `f64` points inside the door, its probe is
decided there, and the first line whose probe reads zero leaves, with what
the probe bounded. The pcurve mint's measured rows and columns
(`geom_brep::MeasuredLine`) go through it by the fitted lane's
`admit_line`, so the feet stay `f64` until then and `computed_foot` is
gone. The door is bounded `Certifies`, with a compile-fail row at a dual,
and a dual has no fitted lane.
