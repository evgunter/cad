---
id: a-boxs-crossing-fuzz-holds-the-sym-box-to-a-truth-its-own-rounding-moved
kind: issue
title: census::pierce_fuzz::over_boxes::a_boxs_crossing_answer_is_every_members calls a right answer wrong: its members' ends are rounded before the exact crossing is read
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## Finding

Red on main 5b59335ed9 at `CAD_FUZZ_SEED=0xd4c25ed0b1aea894`, effort 1, the
default ε: "1 wrong", `Sym<Interval> Pierce` where the drawn members read
depths of −4.8e-7. **The kernel's answer is right and the row's truth is not.**

The edge grazes the cap `z = 1`, its ends `off = 1.67e-11` over and under it
and `reach = 0.248` to either side. `Grazing::ends`
(`crates/topo/src/census/pierce_box_fuzz.rs`) builds a member's ends at `f64`,
so `1 ± off` is rounded, by about `1e-16` in `1.7e-11`, and the crossing moves
by up to that share of the reach. `exact_crossing` is then exact on the
rounded ends:

| the crossing's depth inside the side `x = 1` | least | greatest |
|---|---|---|
| ends rounded to `f64`, as the row reads them | −4.817e-7 | −4.813e-7 |
| the same members over the reals | +3.448e-7 | +3.454e-7 |

`Sym<Interval>` holds the ends' expressions and so the real members, which all
cross inside. `Interval` encloses both and refuses.

**The cure:** read a member's crossing with no rounding before it (it is
`x + slide + reach·turn`), or let `past` hold `reach·ulp(1)/off`.

Not `a-boxs-crossing-fuzz-builds-prisms-thinner-than-the-runs-band.md`, which is
the same row's fixture failing to build at ε 1e-6.
