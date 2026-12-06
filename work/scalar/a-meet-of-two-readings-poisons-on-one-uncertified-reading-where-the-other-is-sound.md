---
id: a-meet-of-two-readings-poisons-on-one-uncertified-reading-where-the-other-is-sound
kind: issue
title: A meet of two readings poisons on one uncertified reading, where the other alone is a sound enclosure
status: open
opened: 2026-12-05
priority: P2
cost: M
design: true
---


## What

`<Interval as Real>::meet_readings` (`crates/geom-core/src/interval.rs`) answers NaI when **either** reading is not certified (decoration below `Def`), even where the other reading is certified and so is, alone, a sound enclosure of the real:

```rust
if !first.is_certified() || !second.is_certified() {
    return Self(DInterval::nai());
}
```

The `Sym<T>` override (`crates/geom-core/src/sym.rs`, `impl Real for Sym<T>`) meets the value channel through `T`'s, so `Sym<Interval>` inherits the rule.

What the sound rules are:
- **Ignoring** an uncertified reading is sound. Answering the certified one alone can never exclude the real.
- **Intersecting** with an uncertified reading is not sound. A `Trv` enclosure need not cover the members where its expression is undefined: `sqrt(x)²` over `x ∈ [−1, 1]` reads `[0, 1]`, which misses the members at negative `x`.

So the poison is sound but loses a reading it could keep. The choice between "poison" and "keep the certified one" is the design question.

## Where it bites

- **`geom_brep::quartic::quadratic_roots`** (PR 7724). Main's spelling of the roots divides by a divisor that contains zero where `b` straddles zero, so that reading is uncertified exactly there. Met first with the clamped spelling, the meet poisons the very roots the clamped spelling bounds. The PR had to keep the clamped spelling alone instead of meeting the two.
- **The trait doc** (`Real::meet_readings`, `crates/geom-core/src/real.rs`) said nothing about uncertified input until PR 7724 added the sentence that states today's rule.

## The other meet door

`Certification::meet` (`crates/geom-core/src/interval/certification.rs`) is the other door that intersects two enclosures. As of PR 7724's merge with main (`f56fb4e1ea`):
- It also refuses on an uncertified `other`, and on an uncertified `self` through `narrowed_to`.
- It differs from `meet_readings` on a disjoint meet: no debug assertion there.

Two doors that intersect enclosures of one real should share one rule for uncertified input and one for a disjoint meet, or each say why not.

## The read door will meet this

`[ev]` PR 7852's sentence for a read over a box ("…where the expression gives none, on the value's") wants exactly the other rule: fall back to the reading that has an answer, rather than poison. The read door's unit will meet this question; settle it once for both.

**Done when** the rule for an uncertified reading is decided (poison, or keep the certified reading), and both `meet_readings` and `Certification::meet` follow it, with a row each. If the rule changes, `quadratic_roots` can meet main's spelling with the clamped one.

Filed from the review of PR 7724 (NOTE 12).
