---
id: the-other-root-of-a-shallow-chord-has-no-kind
kind: issue
title: A crossing beside a found joint is given with no kind where the chord between the two is shallow
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Found by the seg differential (`crates/profile/tests/common/plane_differential.rs`,
`KindLeftOpen`), `seg` being `profile::seg`'s pair reader.

A line that starts on an arc, or an arc on another, and crosses it a second
time a short way on. The ends find the first. The pose offers the other root
with no angle read (`Root::Unread`, off `Owed::Other` in
`crates/geom-brep/src/curve_pair/pose.rs`), and the walk's window
(`curve_pair::walk::crosses`) does not prove a crossing where the two leave the
band slowly. So the meeting is given, at the right place, as
`MeetingKind::Undecided`. `seg` reads a crossing there, and is right: the chord
between the two is out of the band.

**Measured** at `f64`, band 1e-9 to 1e-8: 86 of 80,000 drawn pairs (the reach
fuzz's `draw` and `rivals`). One, its chord 1.3e-4 m long and 1.5e-8 m deep, so
just out of the band:

```
Line (0.5405855837258216, 1.8240455596505145) to (0.5452533105559227, 1.8401264524145675)
Arc centre (0.39646337867911885, 1.8659486946148056) radius 0.15009024853742386
    from -0.28294643346775317 through 0.001839183545445926
```

**What it costs.** Nothing that is wrong: the meeting stands inside both
segments, so `profile-validation-reads-its-pairs-through-the-plane-instance`
refuses it whichever it is. That unit has to give `Undecided` an answer of its
own, where today's refusal names a crossing.

**Likely mend.** A first harmonic whose extremes read past the band on both
sides of zero crosses at each root, whoever found the first. `Owed::Both` says
so already (`Root::Crossing`), and `Owed::Other` could where the extremes are
read.

**Closes when** the pair above reads a `Crossing`, and the differential has no
`KindLeftOpen`.
