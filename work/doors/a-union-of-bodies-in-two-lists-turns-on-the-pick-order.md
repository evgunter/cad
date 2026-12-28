---
id: a-union-of-bodies-in-two-lists-turns-on-the-pick-order
kind: issue
title: A union of two bodies that placed lists share gives a different product by which is picked first
status: closed
opened: 2026-12-24
closed: 2026-12-26
pr: 11193
priority: P1
cost: M
---

Found by the review of PR 10530 (its probe `k2_several_lists`, on `doors/lists-keep-their-entries-review`). Main has the same.

One list `[a, b]` is placed, and another, `[b, d]`, is placed far away. `a ∪ b` gives 11 cm³ and `b ∪ a` 21: the result takes the place of the first operand that the product shows (`lists::Plan`, `crates/viewer/src/lists.rs`), `a` is shown once and `b` twice.

A union has no first operand to a person, so its product should not turn on the order of the picks.

PR 10758 settles it where the product lists one of the two itself: that one gives its place, in either order. It does not settle the case above, where each is shown in copies only. There `a ∪ b` still loses the `b` of the far copy (17 to 11 cm³), and `b ∪ a`, whose lists include every list that shows `a`, loses nothing.

**Build this**: an operand whose lists take in the lists of all the others gives its place first.

**A case that it does not settle**, where either place loses something. The products `[shell(g), b]` and `[g − t, b]`, `g = [a, c]`, and `a ∪ b`. In `b`'s place the result is solid, and `a` goes from the shell, or with its first hole. In `a`'s place the union is hollowed, or has the hole, and `b` goes from where it stood whole.

**One more, with a list on both sides of a cut** (the review of PR 10758, probe `q1_shaping`): `l = [b, d]`, `c` loose, the product `[a − l, l, c]`. `b ∪ c` lands, with the result in `l` as well, and `c ∪ b` is refused, since `b` would leave `l`.

**Closes when** both orders give one product, with a row for each.

*Built (the implementer):* `Planning::written` (`crates/viewer/src/lists.rs`) plans the lists for the place of each operand that ranks best, and takes the first that can be written and that no other's lists take in, in the document's order. The picks say nothing. The rulings and what lost are in the log (2026-12-25).

- `[a, b]` and `[b, d]` far away: `b` gives its place in both orders, and no copy loses a body.
- `[shell(g), b]`, `g = [a, c]`: the product lists `b` itself, so `b` gives its place. In a placed copy of that list it lists neither itself, and the one made first does.
- `[a − l, l, c]`, `l = [b, d]`: both orders land in `b`'s place, since `b` cannot leave `l`.

## Closed (2026-12-26)

PR 11193: the result takes the place of one operand by a rule that does not ask
which was picked first (`crates/viewer/README.md`, "Where the result goes";
`Planning::written` in `crates/viewer/src/lists.rs`). Of two bodies in two placed
lists, neither of which has both, one still goes from its copy: the page says so.
