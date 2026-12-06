---
id: a-clearances-rebuild-is-fixed-by-its-point-only-while-expressions-agree
kind: issue
title: A clearance served over a prior is held to the rebuild's point, not its bodies: an expression edited to another of the same enclosure and nominal rebuilds other bodies under the same keys
status: closed
opened: 2026-11-23
priority: P1
cost: M
branch: boxfinish/clearance-rebuild-keys
pr: 8427
closed: 2026-12-06
---


Left by the member-read-key unit (PR 7512). By reading; no document
was built that shows it.

A clearance's verifier reads the `f64` rebuild beside a certifying run
(`eval::wire::Witnessing`): the document evaluated at the box's
midpoint. A prior clearance verdict that cites a pair is served only
where the rebuild's point is this run's (`eval_node`, the guard over
`clearance_point`). That fixes the rebuild's bodies as long as the
document's expressions are the ones the prior read, because the
rebuild is a function of the document and the point.

The lane's keys hash VALUES (each slot's enclosure and its nominal),
not expressions. So an edit that replaces a slot's expression by
another with the same enclosure over the box and the same nominal
leaves every lane key, and the point, where they were, while the
rebuild at the midpoint evaluates the new expression. For a box
`p ∈ [1, 3]` with nominal `p = 1`: `p` and `4 − 3/p` both enclose
`[1, 3]` and are 1 at the nominal, and are 2 and 2.5 at the midpoint.
A prior verdict over the first is then served over the second, citing
a pair found on bodies the second document does not rebuild.

PR 7512's first cut hashed the rebuild's key of each seat's operation
into the clearance's key, which closes this; the review had it taken
out because no row was red without it, and this construction was not
built into one (it needs the two enclosures to agree to the bit, which
outward rounding may not give).

It is the `f64` cousin of
`a-nodes-content-key-at-the-symbolic-scalar-hashes-the-number-and-not-the-expression`.

**Owed:** the construction as a row (red, or the reason the enclosures
never agree to the bit), and then the rebuild's seat keys beside the
point in the memo's guard.

## Closed

PR 8427, 2026-12-06. The construction is a row, red on main at an
ordinary width: a copy slid by a defined length, redefined to another
expression of the same enclosure and nominal, was served 0.65 m for
0.525 m; the row's own example (`t` against `4 − 3/t` on `[1, 3]`)
serves 2.4 m for 2.9 m.

A clearance verdict that read the `f64` rebuild now carries one
private record of what it read (`clearance::RebuildHold`: the point,
the two sides, the rebuild's content key at each), written in
`wire_clearance` whenever the sweep called its verifier, for a pair
or for a refusal raised off the rebuild. The memo serves a prior
verdict only where this run's rebuild reads the same
(`Witnessing::read`, the one spelling the recorder and the guard
share). A side with no keyed result is `Unkeyed` and always decided
again. At the symbolic scalar the key already holds the expression,
so there the record is a second hold.

The record follows "this verdict read the rebuild", not "this verdict
cites a pair": two refusals (`BoxDependent`, `WitnessUnverified`) are
raised off the rebuild and cite none. A differing answer for a served
refusal was sought and not found; its row counts the recompute.

Not shown: the `Unkeyed` arm has no row (a rebuild failing at a
side's node while the interval run builds it was not constructed).
