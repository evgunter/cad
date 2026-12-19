---
id: the-lily-lanterns-weld-still-refuses-at-the-interior-loop-guard-at-1e-6
kind: issue
title: Since PR 7395 retired lily wall 2, the tour's lantern weld builds at the default ε but still refuses CurvedPairUnsupported at the interior-loop guard at ε 1e-6
status: closed
opened: 2026-11-24
closed: 2026-12-17
priority: P1
cost: M
branch: sectcone/lantern-weld
pr: 9518
---


Filed by GREEN's U21 lane (2026-11-24), from GREEN's P0
`main-red-two-editor-core-slow-rows-no-row-holds-at-f2815a23`, whose
fourth item this is.

## Finding

`demos/tour` `eps_regression::tour_runs_green_at_eps_1e_6` is red on main.
It panics at `tests/eps_regression.rs` (`demo-tour <outdir>` exits 101 at
eps `1e-6`), and inside the run, at `src/lily.rs` (wall 2's
`pncad::topo::union(lant, arch, tol).expect(...)`):

`the lantern welds onto the arch: CurvedPairUnsupported { op: Some(Union), site: InteriorLoopGuard, operand: A, face: FaceKey(5v1), kind: Cone, other_face: FaceKey(3v1), other_kind: Torus }`

The nightly's k-lint (release-default) job shows it, 138240634517 on
`6a680cb845`. The default-ε and 1e-12 rows pass.

## Bisect (hosted CI, first parent, ε 1e-6)

Probe run 45382969404. The row passes at `1883da3554`, `94d1b121b9` and
`b4ffffec5b`. It fails from **`f5744c8c20` (PR 7395,
`the-cone-torus-pair-door`)** onward: `c853a860fb`, `aeb9879e68`,
`1cf86c9e96`, `62abb9cab0`, `401ffb83b5`, `25084f4fd6`, `17e78d9c90` and
`6a680cb845`.

## Reading

Before PR 7395, lily wall 2 pinned exactly this refusal at every ε.
PR 7395 retired the wall, kept live: "the interior-loop guard reads the
neck cone against the arch's torus wall through the section value's
cone × torus pose, marched, so the union builds". That holds at the
default ε and at 1e-12, but not at 1e-6, where the guard still meets the
pair unsupported. The PR's gate walks the tour at the default ε only.

What is owed is SECTCONE's judgement. Either the cone × torus pose should
also serve the guard at 1e-6, which is a kernel fix, or the wall stays
pinned at 1e-6 with its reason. In that case re-pin it the way the tour
retires a wall at one ε and not another. Not held; the row is red on main
at 1e-6 until then.


## At `Probe` it refuses at every row (GREEN, 2026-12-10)

The demo K sweep (`demo-tour k-probe`, `demos/tour/src/probe.rs`)
builds the lily's walls at the recording scalar `Probe`
(`lily::wall_probes::<Probe>`). There wall 2's weld refuses at 1e-6,
1e-9 and 1e-12 alike, with this row's refusal (`lily.rs`'s
`.expect("the lantern welds onto the arch")`, `CurvedPairUnsupported
{ op: Some(Union), site: InteriorLoopGuard, … kind: Cone, … other_kind:
Torus }`; scratch probe run 48501860841). At `f64` the same nightly's
tour reads "wall 2 — RETIRED: the lantern welds onto the arch"
(`k-lint (release-budget)`, 48479865826). So the Probe lane and the f64
lane decide the weld differently at the default ε, which `Probe` is
built not to do: this is the same weld refusing on a second axis, and
it may share a cause with the 1e-6 refusal above.

It has stopped the sweep at 1e-6 and 1e-9 since at least nightly
46817639255 (2026-12-02); at 1e-12 it was hidden behind the stem's
stop until the stem built. GREEN pinned `lily_walls` to stop on it at
every row (`pinned_stop` in `probe.rs`, citing this row); the pin goes
red the day the weld builds at `Probe`.

## Measured, and closed (SECTCONE's lantern-weld lane, 2026-12-17, PR 9518)

The two axes have two causes. Both were measured with a scratch example
calling `lily::wall_probes` (`ci-tour` profile), with the guard's
`PairVerdict` and the section table's carry printed. The pair is held in
the section table, and its pose is `ConeTorus` `Apart(Transverse)`, which
is the march's.

- **ε 1e-6 at `f64`.** The guard's verdict is `Err(Unmarched)`. The carry
  refused `March(Escalated { decision: ClosureReturn, margin -4.4857e-6,
  band 1e-6 / 1e-5 })`: the ℝ³ march's `ssi_closure_return`
  (`geom_brep::ssi::march`, "the closure pair") read one of its own
  samples 4.5 µm short of the step-over point, in the escalation band. At
  1e-9 and 1e-12 that margin decides, and the section carries 4
  components. Fixed in PR 9518: the march reads a margin in the band as
  a return, as it already reads `Zero`. The weld builds at 1e-6 with 4
  components.
- **`Probe`, every ε.** The verdict is `Err(NoLane("telemetry probe"))`.
  The recording scalar holds no `SsiLane`, because the march is written
  at `f64` alone. That is `sect/the-recording-scalar-has-no-ssi-lane`,
  which now carries this evidence. `probe.rs`'s `pinned_stop` keeps its
  text and cites that row.

At 1e-6 the lily's walls now run past wall 2 to wall 8. Its 1e-6 stop
(`ssiedge/the-chart-tube-never-narrows-a-window-below-its-pcurve-span`)
was named in its prose but missing from its pin, which now has that arm.


**Ratification.** The text PR 9518 changed, `TraceDecision::ending`'s
"the return … the last resort" bullet, is agent-written (`689d80a2f4`,
2026-10-01; `encl/unsized-fit-reads-a-rejected-zero-on-the-undecided-arm-as-the-last-resort`
says so too). The nearest ratified text is `docs/DESIGN.md`'s "At
`T = f64` predicates are total: margins within K·ε escalate" and
`crates/geom-brep/README.md`'s "Closure of a trace and loop topology are
named trileans". The change sits within both: `ssi_closure_return` is
still a named trilean that escalates in its band, and what the march
does with that escalation is the candidate generator's (C3, "the
stepper is trusted for nothing"), whose proposed closure the closure
tangent and the certificate then gate. The return's ending is now the
defect ending, since only a poisoned margin escalates the march.
