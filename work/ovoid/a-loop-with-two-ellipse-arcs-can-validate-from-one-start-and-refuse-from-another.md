---
id: a-loop-with-two-ellipse-arcs-can-validate-from-one-start-and-refuse-from-another
kind: issue
title: A loop with two ellipse arcs can validate from one starting vertex and refuse from another
status: open
opened: 2026-12-26
priority: P2
---

A loop's verdict should not depend on which of its vertices is listed first. With two
ellipse arcs that meet at a corner it can. The pair is read with the arcs in one order
or the other (`judge_pair`, `crates/profile/src/validate.rs`), and the planar reader can
decide it in one order and leave it in the band in the other.

**How often.** 60,000 loops were drawn at each of three ε, twice: with corners up to
0.95ε off both carriers, and with corners stored on them. Each has an ellipse arc, a leg
and a closing line, and was validated from its first vertex and from its second. The two
verdicts differ, `Ok` against a refusal, at `f64` in:

| ε | Corners off | Corners on |
|---|---|---|
| 1e-6 | 70 | 17 |
| 1e-9 | 41 | 14 |
| 1.37e-12 | 17 | 51 |

Every one has an ellipse arc for its leg. None is a loop that crosses itself past its
corner: each is sound, or its arcs touch at the corner. `Interval` agrees at 1e-6. At the
finer two it differs more often, up to 601.

**Three of them.** The first arc is about the origin with `semi_u` 1 along x. A is the
loop from `first`, B the same loop from `joint`.

| | ε 1e-6 | ε 1e-9 | ε 1e-9, corners on |
|---|---|---|---|
| `first` | (−0.3080517547349466, 0.6963631300300747) | (−0.9997824829249877, −0.017429348157687652) | (0.9995943010691621, 0.01753490996553989) |
| the arc's `semi_v`, sweep | 0.7319588346946422, 1.7092670308171651 | 0.8356870978310579, 1.1007405766391807 | 0.6156454350198693, 1.2161647277054441 |
| `joint` | (−0.8997428447797351, −0.31944078657227615) | (−0.4342431718071038, −0.7527833325120376) | (0.3203941949952418, 0.5831912597660248) |
| the leg's centre | (−0.28490879412512893, 0.08799466566379599) | (−0.6244639583297747, −1.2250300357826658) | (−2.7023876269206495, −13.935129606036627) |
| its principal | (−0.8335826357306413, −0.5523947767750498) | (0.37362826526621956, 0.9275785246512316) | (0.20383350538376133, 0.9790055679529961) |
| its semi-axes | 0.7375794387569983, 0.6498220577127368 | 0.5091177629399889, 0.7200515337538791 | 14.829661179720386, 9.639622050561037 |
| its sweep | −0.5394674135620732 | 0.9968878235220104 | −0.08928826805612061 |
| `end`, then a line to `first` | (−0.9968150549598362, 0.016672065909949685) | (−1.082085886248791, −0.7427097548002655) | (1.1498687442466955, 0.35014927663843487) |
| A | `Ok` | `MeetingUndecided` | `Ok` |
| B | `TangentialContact` | `Ok` | `MeetingUndecided` |

PR 10651 mended one such case, two ellipses that pass within the zero. These are measured
with that fix in. The cause of what is left was not traced.
