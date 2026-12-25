---
id: a-fillet-whose-near-corner-overruns-is-built-at-the-carriers-far-crossing
kind: issue
title: A fillet whose near corner overruns its anchor is built at the carriers' far crossing
status: open
opened: 2026-12-24
priority: P3
cost: M
---



Found by PR 10802's review, and measured in its fix pass at the default ε.

## What happens

`path::arc_fillet::resolve` derives both crossings of a side's circle
with the other carrier, and answers with a refusal only where neither
builds. So where the near corner's trim overruns the side's anchor by a
little, and the far crossing is within half a turn ahead, the far one is
built, however far away it is:

```
At(0,0)  Toward(1,0)  ArcFillet { End(1, y), r }
Toward(0,1)  FarEndTo(2, 1.5)  LineTo(-2, 1.5)  LineTo(Start)
```

| `r` | `y` | outcome |
|---|---|---|
| 1 | 0 | the run ends at `(1, 0)`, valid |
| 1 | 1e-4 | the run ends at `(1.0002, 1.0e-4)`, valid |
| 1 | −1e-4 | the run ends at `(3.0006, −9999.99)`, and the profile is refused as not simple |
| 1 | −1e-6 | the run ends at `(3.000006, −999999.99)`, refused the same way |
| 0.999 | −1e-2 | the run ends at `(3.06, −99.9)`, refused the same way |
| 1.001 | −1e-2, −1e-4, −1e-6 | the far crossing again, refused the same way |

The author is told of a crossing between two pieces of a loop, one of
them kilometres long, and not that the fillet is a hair too large for the
target. `y > 0` at `r = 1.001` says the second.

It is not particular to `End`: `Sweep`, `ArcLen`, `Bulge`, `Via` and
`Center` hand the same resolution the same circle.

## What would close it

A rule for when the far crossing may answer for a near one that refused.
"Never, where the near corner is inside both windows and refused only on
the anchor fit" is one candidate. It would refuse some profiles that build
today, so it is weighed against the corpus first.

It meets `an-arc-side-sweeping-half-a-turn-or-more-to-its-corner-is-refused-as-behind`,
whose repair admits more far crossings.
