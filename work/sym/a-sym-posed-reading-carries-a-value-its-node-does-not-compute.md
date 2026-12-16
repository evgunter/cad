---
id: a-sym-posed-reading-carries-a-value-its-node-does-not-compute
kind: issue
title: Sym's posed readings (difference_dot, harmonic_belly) carry a value their DAG node does not compute, so revalue drifts on every plane offset
status: closed
opened: 2026-11-23
priority: P1
cost: M
refs: [main-red-revalue-corpus-carrier-and-witness-on-surface-drift-since-7411]
branch: sym/valuation
closed: 2026-12-10
---


## The finding

(Filed by GREEN's U19 lane, 2026-11-23.) `Sym<T>`'s two posed readings
(`crates/geom-core/src/sym.rs`, `impl Real for Sym<T>`: `fn difference_dot`
and `fn harmonic_belly`) build their node from the plain formula
(`plain_difference_dot`, `plain_harmonic_belly`) and take their value
from `T`'s posed reading: at `Sym<f64>`, Ogita–Rump–Oishi `Dot2` and the
exact-numerator belly. The node is the same real function, but it is not
the computation of the value. `sym::revalue::revalue` re-values a node
"op by op as `Sym<f64>` performs it, so a DAG that IS the computation
re-values to the `f64` build's own bits" (its doc). These two nodes
re-value to the plain formula's rounding, which differs from the value
in the last bits wherever the posed reading recovers digits.

`geom::plane_offset` reads `T::difference_dot` since PR 7411
(`germ/plane-pose-far-frame`, `3547fe5`), so every plane offset a `Sym`
lane decides on drifts. The two rows this reds:

- **editor-core `revalue_corpus`**: ten rows fail their `drifted == 0`
  check (`holds` and `holds_until_parting`, "a decision's DAG re-valued
  at p0 is not the p0 build's own bits"): `revalue_a_chart_on_a_cap_tilted_at_zero`,
  `revalue_boss_union`, `revalue_boss_union_apart_to_its_parting`,
  `revalue_cut_cylinder`, `revalue_declared_tangency`, `revalue_die_chamfer`,
  `revalue_heat_sink_fins`, `revalue_measured_web`, `revalue_plate_param`,
  `revalue_plate_param_apart_to_its_parting`. The laundered predicates are
  `carrier_on_surface_{1,2}` and `witness_on_surface_{1,2}` everywhere,
  plus `tangent_*` on declared_tangency and `curve_face_pose_belly_graze`
  and its neighbours on cut_cylinder (the belly, PR 7553). Drift counts
  at default ε on `a433ff83d6`: 50, 244, 228, 289, 172, 322, 1120, 39,
  662, 466.
- **editor-core `m10_p_lift::at_sym_a_fixed_box_is_the_build`**: its
  "a margin of the held run moved with a parameter symbol" count is a
  re-valuation of the same nodes (662 at default ε), so it reads the
  drift as a bound symbol.

Bisected on hosted CI (GREEN U19, probe run 45312428995): every row
above green at `1883da3` (PR 7437) and red at `3547fe5` (PR 7411), at
the default ε; probe run 45308109008 has them red on `a433ff83d6` at
default, 1e-6 and 1e-12 alike. They are not held: the GREEN row
`main-red-revalue-corpus-carrier-and-witness-on-surface-drift-since-7411`
points here.

## Which side is right

The instrument is. A `Sym` value whose node computes something else is
the shape E12's guard exists to see (a value that did not come from the
DAG), even though here the value is the better rounding of the same real.
The f64 value is not wrong either: PR 7411's far-frame decisions need it.
So neither the expectation nor the posed reading should be relaxed.

## The fork (why `design: true`)

- **A node that is the computation**: a `SymOp` for the compensated
  difference-dot (and one for the belly), re-valued through
  `f64::difference_dot` / `f64::harmonic_belly`. `SymNode` holds three
  kids, and the difference-dot reads nine scalars, so this is a node
  shape question (a chain of `Vec3`-valued nodes, a side table, or a
  wider node).
- **A plain value at `Sym`**: drop the two overrides, so `Sym<f64>`'s
  value is the plain formula's rounding. The DAG is then the
  computation, but the `Sym` lane decides far-frame offsets on the
  digits PR 7411 removed from the `f64` lane, and the two lanes can
  answer one decision differently.
- **The instrument knows the pose**: `revalue` re-values a recognised
  plain-formula subtree through the posed reading. This is fragile,
  because it pattern-matches a DAG shape.

The class sweep: in `sym.rs`, the shape is a `Sym { value: <T's own
reading>, node: <another formula's node> }`. That sweep was not
complete: it hit the two above and could not see `quartic_sign_algebra`
(the same override) or the two pairs not spelled as a struct literal,
`sin_of_a_twelfth` (through `unary`) and division's `Inv` step; "The
design" below lists all four. It cannot see a scalar that launders a
value through `from_f64` either, which is what the instrument itself
reports.

## 2026-11-24: the same two rows, filed again from f2815a23 (GREEN U21)

GREEN's P0 `main-red-two-editor-core-slow-rows-no-row-holds-at-f2815a23`
listed `revalue_die_chamfer` (`drifted: 322`) and `revalue_measured_web`
(`drifted: 39`) as unheld. They are two of this row's ten, with the same
counts and the same laundered names, so the cause is the same. A hosted
bisect agrees (probe run 45369489326, default ε): both pass at
`9f15dcb96c` and `1883da3554`, and fail at `3547fe5764` (PR 7411) and at
every later point probed, through `341d62e9a6`. They stay red and
unheld, as this row decided.

## 2026-12-04: two `holds_until_parting` pins behind the drift assert (ONEROUND, PR 7272)

`revalue_plate_param_apart_to_its_parting` and `revalue_boss_union_apart_to_its_parting` assert `drifted == 0` (`crates/editor-core/tests/revalue_corpus.rs`, `holds_until_parting`) before their `(compared, checks)` pin, so on every tree since PR 7411 they red at the drift and no tree reads the pin. PR 7272 (`oneround/box-certify-ask`) adds one `session_box_reach` per certified edge and re-pins them at the reading behind the drift, measured on its merge of main `1f01465785` with the ask off and on in one binary:

| row | main's pin | main's reading (ask off) | PR 7272's reading and pin (ask on) |
|---|---|---|---|
| `plate_param` (compared, checks) | 3204, 7228 | 3251, 7572 | 3329, 7650 |
| `boss_union` (compared, checks) | 2372, 3856 | 2430, 4102 | 2481, 4144 |

Main's own pins are already off main's reading (7228 against 7572, 2372 against 2430): pins taken before the drift that no tree has read since. Whoever closes this row will find both pins stale by then; each is re-taken from the row's first green reading, and the box's share (+78/+78, +51/+42) is in each row's doc.

## 2026-12-06: filed a third time, and bisected again (BOXFINISH)

GREEN's `main-red-ten-revalue-rows-and-the-lifted-fixed-box-are-red-at-the-default-eps-since-before-7686`
(filed 12-05 by BOXFINISH's retry-rows lane, closed onto this row
12-06) is the same ten rows and
`m10_p_lift::at_sym_a_fixed_box_is_the_build`. A nine-build bisect on
CI's profile lands on PR 7411 again (green at `1883da3554`, red at
`3547fe5764`); its table is on that row. What it adds here:

- **The fixed box and `plate_param` are one cause, measured:** the fixed
  box's moved-margin count equals `plate_param`'s drifted count at every
  build probed (702 at PR 7411, 662 from PR 7509, 678 at `128db74224`).
- **The counts have grown since this row was filed** (`boss_union` 228
  to 250, `cut_cylinder` 260 to 310, `die_chamfer` 322 to 446, chart 50
  to 52), and `within_band_plane_offset` has joined the laundered sets
  (at PR 7923 or PR 8040): every new reader of a plane offset at `Sym`
  adds to it. None of those moves was bisected, since the failing
  assertion is the one this row holds; a count left over after the fix
  is a red of its own.
- **A class (the cost of leaving a row red with nothing on it):** three
  lanes of three programs have now met these rows red with no row they
  could find, and two paid for a bisect. The nightly cannot show them
  (GREEN: `the-nightlys-default-eps-full-suite-is-killed-at-its-budget-and-reports-nothing`).
  Until the node shape is decided, the failure text of the `drifted`
  assertion naming this row would end the re-filing; that is a line in
  `revalue_corpus.rs` and `m10_p_lift.rs`, on SYM's and GREEN's ground.

Signed: (BOXFINISH orchestrator)

## The design (weighed 2026-12-09)

Two designers weighed the fork over three rounds and agree on the final
state below. The PR that puts it to Ev carries their reports.

**What the defect is evidence of.** `impl Real for Sym<T>` and
`sym::point::evaluate` are two tables of one fact, how each op is
valued, kept in step by hand. The red rows are the two disagreeing. The
class is wider than the two methods above:

- `quartic_sign_algebra` has the same override (value `T`'s, nodes
  `plain_quartic_sign_algebra`'s), read in `geom-brep`'s `quartic.rs`;
- `sin_of_a_twelfth` has value `1/2`, but its node `Sin(τ/12)`
  re-values to `0.49999999999999994` at `f64`;
- `Sym`'s division builds its reciprocal step as
  `rhs.unary(rhs.value, SymOp::Inv, 0)`, a node meaning `1/b` that
  carries `b`. Nothing reads it yet, because `evaluate` recognises
  `Mul(_, Inv(_))` and divides.

The sweep above ("exactly the two") could not see the last two, because
they are not a hand-built `Sym { value, node }`.

**The final state.**

- **One valuation function** values an op from its payload and its
  children's values, at any scalar. `Sym`'s constructors call it to
  make the number, and re-valuation calls it to reproduce the number. A
  hand-built `Sym { value, node }` survives only in the constructors
  that value no expression (a parameter, an opaque value,
  `meet_readings`, `chosen_point`, `free_identity`).
- **A reading node** stands for each posed reading. Its payload names
  the reading. Its one child is the plain formula's node, which is the
  real the algebra reads, so every identity proved today is proved the
  same way. Its operands are held in the node table as grouping
  entries, not as children, so no expression walk meets a non-scalar.
  A reading node re-values through the same `Real` method.
- **Division** is its own op, valued `a / b`, and read by the normal
  form as `a·b⁻¹`. The mis-valued `Inv` step and `evaluate`'s shape
  match go.
- **A pair entry** covers the ops that produce two outputs (`sin_cos`,
  the quartic pair).
- **Until this lands,** the `drifted` assertion's failure text names
  this row (`sym/bracket-pin`).

**Rejected by both designers:**

- `Sym` carrying the plain formula's value: that is against E12's
  value channel.
- The instrument recognising a plain subtree: a plain `(q − o)·n`
  elsewhere hash-conses to the same node id, so one id holds two
  computations.
- A tolerance in the comparison: at a far frame the plain rounding
  exceeds the offset.
- Re-valuing reading nodes to "no value": that blinds the instrument
  downstream of every plane offset.

**How much the one function covers** (decided below: every op). The designers swapped
positions twice on this and end leaning the same way, both unsure of
the weighting. Two final states:

- every op is valued through the function (recommended), so a value
  its node does not compute cannot be written;
- only the ops that are more than one IEEE operation go through it,
  with a unit row that re-values every `Real` method at `Sym<f64>` on
  samples chosen so that the plain and posed bits differ.

**For the implementer:**

- list which walks read every child slot (the closure, the manifest,
  the contradiction instrument, the memo, the form);
- check `register_equal` callers that register by node id, since posed
  nodes and quotients get new ids;
- sweep the form and rewrite code for structural matches on
  `Mul(_, Inv(_))`;
- check whether any corpus document reaches `sin_of_a_twelfth` or
  `quartic_sign_algebra` at `Sym`;
- folding `LessSin` into a reading node over `x − sin x` is optional
  and separate.

## Decided (Ev, 2026-12-10, PR 8855)

Ev approved the design after asking for it to be spelled out from the
recipe's side. In Ev's words: "the unification of the evaluation is
more than good enough"; earlier, that the mismatch "should've been
unrepresentable in the first place".

The final state, which is `crates/geom-core/README.md` EX2:

- A `Sym`'s number is its node evaluated at `T` under the run's inputs.
- Inputs are leaves: a literal, π, a parameter, an opaque value, the
  free variable.
- Every other number is made by one valuation function from the op and
  its operands' numbers. Re-valuation calls the same function.
- `Sym`'s fields are private to that module. The named exceptions are
  `meet_readings` and `free_identity`, each with its reason.
- The posed readings (`difference_dot`, `harmonic_belly`,
  `quartic_sign_algebra`, `sin_of_a_twelfth`) become reading nodes,
  with their operands as grouping entries.
- Division becomes a quotient op valued `a / b`.
- A pair entry covers `sin_cos` and the quartic.

The small splits, settled by the orchestrator on the second designer's
defaults:

- `meet_readings` stays a named exception, since a node of its own would
  differ between the `f64` and `Interval` runs.
- `free_identity` stays a named exception, and its two-expressions-in-one-scalar
  shape is filed:
  `work/sym/free-identity-is-two-expressions-in-one-scalar.md`.
- A parameter bound twice is its own row:
  `work/sym/a-parameter-symbol-can-be-bound-at-two-values-in-one-run.md`.

Ev is not yet sure about `Sym` carrying an id into a session-held DAG.
That doubt is filed as a ruling, not resolved here:
`work/sym/should-a-sym-carry-an-id-into-a-session-dag.md`.

## Implemented (sym/valuation, 2026-12-10)

**The module.** `Sym<T>` lives in `crates/geom-core/src/sym/scalar.rs`
with its two fields private to that module: outside it a pair is written
only through the doors below. Two of those doors take a caller's map:
`lifted` takes a sealed `Lift`, but the crate-visible `lift::Tangentless`
makes one of any closure, so a module of this crate can still map a
number through it; that is the change-of-scalar exception, named. Its
surface:

- readers: `value`, `node` (pub);
- inputs: `opaque`, `param` (pub; `param_over` in `sym.rs` calls
  `param`), `free` (the free variable);
- the one valuation: `number(op, payload, operands)` (and the private
  `pair` entry, `sin_cos` and the quartic's `Δ`/`D`), called by every
  door below and by `point::evaluate`, which `revalue` and the point
  reading share;
- doors that number through it: `of(op, payload, [operands; N])` (every
  op with children, `Lit` and `Pi`), `literal(x)` (interning
  `SymNode::literal`, the one spelling of a literal's node),
  `posed_difference_dot`, `posed_harmonic_belly`, `posed_quartic`,
  `posed_sin_of_a_twelfth` (each builds its plain formula and flattens
  its operands itself; the private `reading` is under them), and
  `sin_cos_pair`;
- the named exceptions, each numbered by something other than `number`
  and each named in EX2: `meeting` (`meet_readings`), `identity_over_free`
  (private; `Decide for Sym<T>`, `free_identity`, lives in `scalar.rs`),
  `lifted` (a sealed `Lift`, for `SymOf::map`) and `tangentless`
  (`without_tangent`), and `hull` (numbered by
  `SpanLocate::enclosure_hull` of its operands' enclosures; re-valuation
  declines it).

The operand layout of a reading is spelled once: `dot_operands`/`dot_of`
and `belly_operands`/`belly_of` beside each other in `scalar.rs`, and the
group chain's "three, or two and the next" by `held`, which `group`
writes and `operands` reads by.

`SymOp::Inv` is gone; `Quotient` (valued `a / b`, form `a·b⁻¹`, the
denominator settled under rule H as `Inv`'s kid was), `Reading` (payload
`Posed`, child the plain node, second slot the operand group) and `Group`
(arity 0) are new. `tau` stays `2·π`: an enclosure's product by a point
power of two is exact (`DInterval::pow2_product`), so its number is
`T::tau()` bit for bit at every scalar and it needs no reading.
`chosen_point` and `zero`/`one` now mint literals numbered
`T::from_f64(x)`, which are the same bits as before at every scalar.

**Walks.** Everything that walks children reads `SymNode::kids()`, the
arity slice, so a reading shows only its plain child and a group shows
nothing: `Session::{reaches, reaches_op, closure}` (cycle test, the
opaque/free reach, `leaf_need`), `deferred::dag_size`, `report`'s render,
`form_in`'s expansion. `closure` and `dag_size` count a reading's own
node beside its plain child (the group entries not); `dag_size`'s doc
says so. `form_in` gives a reading its child's form (the
same `Arc`, published to the drive, `unknown` propagated) before
`combine`, so the per-node reductions do not run twice. Raw slots are
read only by the id hash, `Opaque`'s scope, `Select`'s arms,
`scalar::operands` (the group chain, for `evaluate`), `combine`'s
`Hull` atom (keyed by its two child ids), and `form_in`'s and
`register_equal`'s read of a reading's child (`kids[0]`). Groups are interned
like any node, so the drive memo holds them for another leaf.

**`register_equal`.** It aliases by node id, a reading keyed through to
its plain child: a registration made on a reading is its plain
formula's, and one made on the plain formula reaches a reading over it,
because the reading's form is read from its child in the same (registry)
walk. Row: `sym::reading_rows::a_registration_keys_a_reading_through_to_its_plain_formula`.

**`Mul(_, Inv(_))` sweep** (`SymOp::Inv|Inv\b|node_of(n.` over
`crates/geom-core/src/sym*`): `point::evaluate`'s match (removed),
`evaluate`'s `Inv` arm (removed), `combine`'s `Inv` arm (now `Quotient`),
the enum, tag, arity and `Div` (rewritten). Doc mentions of an `Inv`
node in `quotient.rs`, `manifest.rs` and `tests/sym_rule_f_rows.rs`
(`rg '\bInv\b' crates/`) are re-worded to the reciprocal; none remain.
Blind spot: a shape match over forms (`recip`, `den`) rather than nodes;
those are the `a·b⁻¹` reading itself. `SymOp` is private to `sym`, so no
crate outside can match it.

**Guard rows.** `sym::revalue::tests::a_posed_reading_re_values_to_its_own_bits`
(each reading at `Sym<f64>` re-values to its own bits, at samples where
the plain formula's bits differ, asserted) and six reading rows in
`point::tests::every_arm_of_the_op_table_reads_its_op_at_the_point`
(the belly's samples carry a phase with unequal halves). On the algebra
side, `sym::reading_rows`: `a_posed_reading_is_its_plain_formula_to_the_algebra`
(each reading minus its plain formula proven zero) and
`a_walk_meets_no_group_under_a_reading` (a reading's closure is its
plain formula's plus itself). The quotient's rule-H denominator
settlement has no row: every reader of a quotient's form settles it
again, so no input is known to answer differently without it (review r1
n5, r2 M7); `combine` says so where the line is.

**Corpus reach.** On a probe branch that aborted wherever a `Sym` run
called `sin_of_a_twelfth` or `quartic_sign_algebra` (run 48615405524,
never merged), all sixteen `revalue_corpus` rows ran without an abort: no
document that row replays reaches either at `Sym<f64>`. Their callers are
`linalg::Angle`'s twelfth-turn arm and `geom-brep`'s
`depressed_quartic_roots` (line against torus, the half-angle quartic);
the guard rows above cover them.

**Verification** (hosted `probe.yml`, editor-core,
`test(/revalue_corpus::/) | test(at_sym_a_fixed_box_is_the_build)`,
slow set, at `8a75cf4b2d`): default ε run 48622264572, 1e-6 run
48622809397, 1e-12 run 48623390061, all green; `drifted` is 0 on every
row at every ε. The two `*_apart_to_its_parting` rows were re-pinned:
their `(compared, checks)` pins dated from 11-22, a day before the drift
reds hid them, and main reads the new counts too (`plate_param`
(3204, 7228) → (3251, 7448), `boss_union` (2372, 3856) → (2557, 4030);
run 48618596073 at `7f164d8698` with the drift check off reads the same
`compared`, `moved`, `checks` and parting as this branch). The
`moved` floors and the partings hold at all three rows.

**Receipts.** The non-slow suites of `geom`, `geom-brep`, `sweep`, `topo`
and `editor-core` are green at the default ε (run 48612905450), and so is
`geom-core`'s (locally, nextest `ci` profile). `editor-core`'s whole slow
set at the default ε (run 48616203179) has five reds, none this change's:
the two parting pins above, `sym_9_the_drive_writes_the_ladders_receipt`
(`SymCounts` identical to main's at `7f164d8698`, run 48625051151; added to
GREEN's row), `recourse_roster` (GREEN's class row, since PR 8254) and
`fix_loop_polygon_expr` (filed:
`work/green/main-red-the-polygon-close-roster-finds-a-site-in-persist-check.md`).
No symbolic, numeric or frozen column moved. The other crates' slow sets
and the 1e-6/1e-12 rows beyond this row's are the nightly's.

## Fix pass (reviews r1, r2; 2026-12-10)

New gates, each shown red on a hosted probe of a mutant branch (never
merged): `a_posed_reading_is_its_plain_formula_to_the_algebra` under
every reading frozen (48662673480) and every reading but the twelfth
frozen (48662684210); `a_walk_meets_no_group_under_a_reading` under
`Reading` at arity 2 (48662695153); `a_registration_keys_a_reading_through_to_its_plain_formula`
under the keying removed (48662703657); the point op-table row under
the belly's phase halves swapped (48662714228). Head `f6648eebc0`:
`revalue_corpus` rows and the fixed box green at the default ε
(48663765776), 1e-6 (48663776251) and 1e-12 (48663785352); geom-core
whole suite with `sym-revalue-testing` green at `1e72fbc4b6`, one
doc-link commit before it (48662853781).

## 2026-12-11: PR 7272's pins on this row's re-pin (ONEROUND)

PR 7272 merged main after this row's valuation unit landed; `drifted`
reads 0 on both rows, so its two pins are taken off this row's re-pin
with the session box's ask off and on in one binary: `plate_param`
(3251, 7448) → (3329, 7526), `boss_union` (2557, 4030) → (2608, 4072).
The 2026-12-04 section's table above is superseded by these.
