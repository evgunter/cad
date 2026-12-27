---
id: an-ends-run-is-left-open-over-a-box-whose-members-all-close
kind: issue
title: An end's run is left open over a box whose members all decide it, and keeps the leaf open
status: closed
opened: 2026-12-26
priority: P2
cost: M
closed: 2026-12-27
branch: boxfinish/an-ends-run-is-one-question
---


**`curve_pair::meet` answers over a box at `Sym<Interval>` and leaves `EndRunRead::Run` open beside the
answer, where every member tried decides it.** The reading is `run_on_curve`'s
(`crates/geom-brep/src/curve_face/carrier_distance.rs`), asked by `joined_to_ends`
(`crates/geom-brep/src/curve_pair.rs`): whether the run from an end lies in the zero of the other curve
all along. `Sym<Interval>` is the scalar at which a leaf is certified, and a leaf that holds an open
reading is not, so such a box stays open.

**Counted 2026-12-26** (on main at e0cfd50b5d2, ε = 1e-9), over 2,500 drawn pairs: a short arc whole in
the zero of a long line or arc, one of the two sliding or turning.

| members, of five, that leave it open too | boxes |
|---|---|
| all | 153 |
| two or three | 15 |
| none | 8 |

The answers agreed with the members' in all 176. Where a member leaves it open too no box about it can
close by this reading. The eight are the finding.

**The eight, which a cure can win.** The short arc is of the unit circle about the origin. The long one is of
the radius `R`, over ±0.5 rad about its top, in the same plane, its centre at `(0, 1 - d - R, 0)`. Angles run
from `+y` towards `-x`.

| `R` | `d`, m | the short arc, rad | what the box moves | first of the pair |
|---|---|---|---|---|
| 0.5 | 2.1518806443769484e-10 | -1.080290e-05 to 1.375694e-05 | the long arc turns by ±5.154522477809607e-6 | short |
| 2 | -4.107501316251164e-11 | -3.113179e-05 to 1.409392e-05 | the long arc turns by ±8.624178474699935e-6 | long |
| 2 | 1.4392591006797813e-11 | -3.420150e-05 to -1.223333e-05 | the short arc slides along `x` by ±2.8018954663990565e-5 m and along `y` by ±1.1679687485686046e-11 m | short |
| 0.5 | 2.682336479172604e-10 | -1.574153e-05 to 1.474217e-05 | the long arc turns by ±1.3595244327991559e-5 | short |
| 2 | 5.092645766781027e-11 | -1.311066e-05 to 2.951624e-05 | the short arc slides along `x` by ±1.795552919332878e-5 m | long |
| 2 | -1.2132311687667092e-10 | 3.094238e-06 to 3.933410e-05 | the long arc turns by ±4.551581148346042e-6 | long |
| 0.5 | -2.2742421650575395e-10 | -8.600496e-06 to 2.035089e-05 | the long arc turns by ±7.306883718716331e-6 | short |
| 2 | 6.343087986829372e-11 | -2.455668e-05 to 1.691545e-05 | the long arc turns by ±1.2873504419050747e-5 | short |

**No document is known to gain** from the cure: a ball sunk in a block drives alike with and without it, and no
fast document reaches it. The review of the cure drew splines, ellipses and spirics too, 140,000 boxes at three ε,
and none answers otherwise than a member. An end in the band's gap left its own question
(`EndRunRead::Off`) open beside the answer, 294 of 60,000 boxes, and is the first reading inside the run's question now. The reverse is
`a-member-can-leave-an-ends-run-open-in-a-box-that-closes`.

**What it was.** Not the run's own reading, which answered. A bound that does not decide is halved, and the
bounds that were halved stayed open on the record beside the answer. So a smaller box won nothing where the
members halved too, and all 176 were of that kind. Dropping what was left open is half of it: a box halves
where a member does not, so the verdicts of the halves part it from its member with nothing open
(`EndRunRead::Throughout`, `recorded_run`). The run is one question now, and all 176 leave their members' record.

**Closes when** a box whose members all decide an end's run decides it as they do, or a smaller one does.
