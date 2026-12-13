---
id: a-real-door-interval-overrides-and-a-dual-leaves-at-the-default-is-found-by-no-guard
kind: issue
title: A Real door that Interval overrides and Dual leaves at the default is found by no guard
status: open
opened: 2026-12-13
priority: P2
---


## Finding

DUAL-DESIGN DL1 holds a `Dual<T>`'s value channel to the plain-`T` run bit for bit. A `Real` door that `Interval` overrides (`crates/geom-core/src/interval.rs`, `impl Real for Interval`) and that `Dual` leaves at the trait default (`crates/geom-core/src/dual.rs`, `impl Real for Dual`) breaks that silently at `Dual<Interval>`, and nothing catches it: no gate, lint or row. PR 9137 found `square_frame` by a probe. Its sweep then found `chosen_point` and `meet_readings` by a one-off script (`a-dual-over-an-enclosure-chooses-and-meets-on-its-value-channel-apart-from-its-base`).

The dual's overrides also spell one shape four times by hand, with no shared helper: the value through `T`'s door, the tangent by the plain formula's chain rule. The four are `difference_dot`, `harmonic_belly`, `quartic_sign_algebra` and `square_frame`.

## The script, to re-run

It takes the set difference of the method names declared in the three impl blocks, matched by brace depth:

```python
import re
def methods(path, start):
    s = open(path).read(); j = s.index('{', s.index(start)); k, d = j, 0
    while True:
        d += {'{': 1, '}': -1}.get(s[k], 0)
        if d == 0: break
        k += 1
    return set(re.findall(r'\n    fn (\w+)', s[j:k]))
trait = methods('crates/geom-core/src/real.rs', 'pub trait Real')
iv = methods('crates/geom-core/src/interval.rs', 'impl Real for Interval')
du = methods('crates/geom-core/src/dual.rs', 'impl<T: KinkJacobian, D: Tangent<T>> Real for Dual<T, D>')
print(sorted((iv - du) & trait))
```

On PR 9137's head it prints `chosen_point`, `enclose_rotation`, `enclose_unit`, `meet_readings`, `same_value`, `scale_pow2` and `stated_point`; each is dispositioned in that PR's body.

What it cannot see: a door that the dual overrides but answers apart from `T`; non-`Real` traits; and generic code that branches on a door's answer.

**Where else to look:** `Sym<T>`'s overrides against `Interval`'s (`crates/geom-core/src/sym.rs`, `impl Real for Sym`). `Sym` keeps its own value-channel promise (`Real::meet_readings`' doc), and it takes `square_frame`, `enclose_rotation`, `enclose_unit` and `stated_point` at their defaults.
