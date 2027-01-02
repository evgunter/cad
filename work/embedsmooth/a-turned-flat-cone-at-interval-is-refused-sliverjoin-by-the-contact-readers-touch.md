---
id: a-turned-flat-cone-at-interval-is-refused-sliverjoin-by-the-contact-readers-touch
kind: issue
title: A flat cone 25ε to 90ε thick, revolved at Interval in a turned sketch plane, is refused SliverJoin at its profile because the contact reader's touch reads its rim vertex Indeterminate; f64 and the as-built pose build
status: open
opened: 2026-12-20
priority: P2
cost: M
---

## Finding (embed/flat-cone-routed, 2026-12-20)

The fixture is the triangle `(0,0) (1,0) (0,k·ε)`, ε = 1e-9, in a sketch
plane turned by `sweep::test_support::turn_about`, revolved a full turn
about `y` (`crates/sweep/tests/self_intersection_proves_injectivity.rs`,
`a_flat_cone_on_its_base_holds_in_every_pose` and
`a_flat_cone_thinner_than_the_contact_reader_reads_is_refused_at_interval_turned`).
At `k = 25`, at `Interval`, turned, `revolve` refuses before any
certificate:

```text
the flat cone revolves: SliverJoin { loop_index: 0, vertex_index: 1, escalation: WedgeEscalation { rung: Span, diag: Indeterminate { margin: MarginDiag(Enclosure { lo: 0.0, hi: 2.2023207043083854e-6, tag: None, zero: ZeroWord(0) }), terminal_sliver: false, band: Band { zero: 1e-9, escalate: 1e-8 }, predicate: Some("contact_touch") }, refused: None, station: None } }
```

Measured over `k` (four turns: `0.3` about `z`, `0.7` about `x`, `0.9`
about `(1, 2, 3)`, `−1.3` about `(3, −1, 2)`):

- `f64`, every `k` from 25 up, every pose: builds (and holds).
- `Interval` as built, every `k`: builds.
- `Interval` turned: refused at `k` 25, 30 and 40 in all four turns; at
  50 in three; at 75 to 90 in one (`0.9` about `(1, 2, 3)`); builds in
  all four from `k = 95`.

Passing build: this branch on main at 95894d6e36. Failing: after merging
main at 3eeaf52038; the commits between that touch
`crates/geom-brep/src/contact.rs` are the contact reader's (among them
c94ca1247a and 52bce75931). Not bisected per commit. Hosted job
156329390710 (slow set, PR 9652).

The refusal looks avoidable, not a real touch: the cone parts from its
base at a sine of about `k·ε` (`2.5e-8` at `k = 25`), past the band's
escalation (`1e-8`), and the same body is decided at `f64` in every pose
and at `Interval` as built. The `Indeterminate` enclosure, `[0, 2.2e-6]`,
is about a hundred times the true sine, so the width is the turned
`Interval` reading's, not the geometry's. Not traced to the line that
widens it.

## 2027-01-02, at the least ε (IMPORTGATE)

On main `00023a7daf5` and alike on `f4e1aa9ab2c`, the main before PR 12424, `a_flat_cone_on_its_base_holds_in_every_pose`, at `k = 100`, is
red: a cone is refused `SliverJoin` at `Interval`, its touch over `[0, 5.5e-6]`. So
`k = 95`, measured at 1e-9, is not enough at this ε.
