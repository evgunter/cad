---
id: a-sketch-pair-far-from-the-origin-reads-a-meeting-past-a-fine-band
kind: issue
title: A sketch pair far from the origin reads a meeting that is past a band of 1e-12
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Found by the seg differential (`crates/profile/tests/common/plane_differential.rs`), `seg` being `profile::seg`'s pair reader.

**Measured** at `f64`, band 1e-12 to 1e-11. Two lines, end by start, whose gap
is 7 to 59 ε, at coordinates of 1e5 m and up: `seg` reads them apart, the
instance reads a meeting. `seg` is right (72 such pairs measured). Of 12,000
drawn pairs per distance: none at 1e4 m, 2 at 1e5 m, 394 at 1e6 m.

```
Line (74147.68234709273, -67097.84797260365) to (74209.13151735159, -67062.44380614613)
Line (74209.13151735159, -67062.44380614611) to (74258.50475173513, -67113.35293356508)
```

**At ε 1e-9 it does not show**: none of 12,000 pairs at each of 0, 1e2, 1e3,
1e4, 1e5 and 1e6 m. So it does not hold up
`profile-validation-reads-its-pairs-through-the-plane-instance`.

**No session reaches it.** A session's box ends at 1 km, and the least ε that a
run admits there is 1.37e-12 (`.config/least-eps`). At 1e4 m, ten times past the
box, none of the 12,000 shows it. So it is P2.

**Likely cause, read and not traced**: `InOnePlane::in_sketch` keeps the
sketch's own coordinates, where `on_record` places the chart at the first
span's start. So what the arms round is of the coordinates' size.

**Closes when** the pair above reads apart at 1e-12, and the differential lists
no `MeetsPastAFineBand`.
