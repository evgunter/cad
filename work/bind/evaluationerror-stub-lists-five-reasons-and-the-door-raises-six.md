---
id: evaluationerror-stub-lists-five-reasons-and-the-door-raises-six
kind: issue
title: pncad.pyi's exception classes say less than the doors raise: EvaluationError.reason, TessellateError.variant, ValidationError's attributes, QuantityOpMismatch.op
status: open
opened: 2026-09-15
priority: P3
cost: M
---



Found by CENSUS-TAG-REACH (2026-09-15), which gave the evaluation
door's reason vocabulary a machine census and left this hand-written
copy of it unchanged.

## The two lists

`crates/pncad-py/pncad.pyi`, `class EvaluationError`, opens:

> `reason` is `unknown_node`, `wrong_kind`, `empty_boolean`,
> `node_failed`, or `poisoned`.

That reads as the whole vocabulary — five words, closed by "or". The
door raises **six**: `crate::errors::EvalReason` also carries
`NodeNotEvaluated`, whose word `node_not_evaluated` is what
`Evaluation.value` answers for a node a canceled run never reached.
The stub documents that raise in a different place
(`Evaluation.value`'s own docstring says so, and
`crates/pncad-py/tests/test_cancellation.py` asserts
`reason == "node_not_evaluated"` at three sites), so the word is not
undocumented — the CLASS's list of it is short.

## Why it is a row and not a one-line edit in that unit

The list is a hand-written census of a population that now has a
machine one (`crate::tags::eval_reason_tag` over `EvalReason`, pinned
by `TAG_INVENTORY`). Editing the sentence fixes today's count and
leaves the next `EvalReason` arm to be copied across by hand again.
What the row is worth is the general question: **which stub
docstrings restate a vocabulary the Rust side now enumerates, and can
the restatement be derived or checked rather than typed?**
`crates/pncad-py/src/surface_census.rs` is the instrument that already
reads the stub, so there is somewhere for such a check to live.

CENSUS-TAG-REACH's spec forbade it from touching `pncad.pyi`'s
surface, which is why the sentence is still five words long.

## The Rust-side half of that general question (CENSUS-PY-GETTERS, 2026-09-15)

The question this row asks of `pncad.pyi`'s docstrings —
which restate a vocabulary the Rust side now enumerates — has a
measured answer on the Rust side, merged below
(`tag-vocabularies-restated-in-py-doc-comments`): eight
getters under `src/py/` whose own doc comments restate their map's
words. Those doc comments are Python docstrings too, since pyo3 puts
them on the getter.

One stub instance beside this row's, found by that unit and not
measured further: `pncad.pyi`'s `Subgroup.variant` docstring
hand-lists all seven subgroup words, which
`crate::tags::subgroup_tag` now holds and `TAG_INVENTORY` pins.

Territory: `crates/pncad-py/*` is LIB's fence and this program's
`keep_out` announces its pncad-py rows there.

Moved from CENSUS to BIND on 2026-11-20, by `git mv`, when CENSUS merged into BIND: CENSUS held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one BIND carries.

## Merged from `validation-error-reason-is-raised-and-the-stub-declares-only-door` (2026-12-24)

`ValidationError` is raised in two shapes, and the stub knows one. The validator doors set `door`, `failure_count` and `findings`. The measurement doors set `reason` and, on a budget refusal, `volume_lo`, `volume_hi` and `surface_area`. `pncad.pyi` declares the first three, unconditionally. `raise_typed` sets one discriminant only, so no attribute is present on every raise. Either declare all seven and make every raise carry them, `None` where absent, as the rest of the surface does (`test_a_body_tier_3_admits_can_still_have_no_number` asserts the absence today), or say the split in the stub.

## Merged from `validationerror-stub-declares-one-of-the-class-two-shapes` (2026-12-24)

The same class seen from the other side: the runtime docstring (`crates/pncad-py/src/py/mod.rs`) names all seven attributes and the stub three, so a type-checked read of `err.reason` fails. Nothing checks that an attribute a raise sets is declared in the stub.

## Merged from `meshing-guide-and-stub-lag-the-tessellate-refusals` (2026-12-24)

The guide half is fixed: `docs/guide/meshing.md` says there are other refusals. The stub is not: `TessellateError`'s docstring reads as the whole list with 11 tags, and `tessellate_error_tag` mints 21. Missing are `pinch_wedge`, `boundary_bounds_no_region`, `chorded_loops_do_not_bound_face`, `outer_loop_encloses_no_area`, `tolerance_band_unformable`, `trim_loop_orientation`, `folded_triangle`, `chord_lens_uncut`, `tie_chains_apart` and `sphere_trim_shape`.

## Merged from `tag-vocabularies-restated-in-py-doc-comments` (2026-12-24)

Getters under `crates/pncad-py/src/py/` restate their map's words in the doc comment, which is Python's `help()`: `RefusedRef.variant`, `Attribution.relation`, `MintRefusal.variant` (`assembly.rs`), `MateFault.field`, `ClassAdmission.why` (`mate.rs`), and three on `CheckEvidence` (`checks.rs`). Check the stub first: where it does not list the words, the doc comment is a caller's only source and stays, with the map named beside it. `ClassAdmission.why` says which arm carries which sentence, which its map does not.

## Merged from `dimension-error-op-carries-twelve-words-minted-at-call-sites` (2026-12-24)

`QuantityOpMismatch.op` holds two vocabularies: operator symbols (`+`, `-`, `*`, `/`, `<=>`), and door names (`Distribution.band`, `Distribution.uniform`, `Distribution.truncated_normal`, `AnalyzedBox.box_mass`, `RangeSeed`, `FreeVar.length` and its siblings) from `agreed` and `dimension_mismatch` (`py/analysis.rs`). The stub's docstring says only "an operator applied to two quantities". Say both, or give the door its own attribute.

## Where it stands (2026-12-24, tracker clean-up)

`EvaluationError.reason` still lists five words, and `eval_reason_tag` also mints `node_not_evaluated` and the family word of `NodeStanding::Members`. The rows merged above are the same defect at the other classes. The useful end state is a check in `surface_census.rs`, which already reads the stub, that each class's listed words are its map's.

## `ValidationError` carries seven more attributes than the merged sections name (2026-12-25)

A measurement that refuses sets these beside `reason`, by `measurement_err` (`crates/pncad-py/src/py/value.rs:509`): always `measure_refusal`; on `undecided` also `volume` and `stop`; on `undetermined` also `volume`, `change`, `eps`, and one of `tolerance` (a bound) or `range` (`Settle.contains`). `MassMeasurement.met` sets `measure_refusal` and `stop`. The stub's `ValidationError` declares none of them, so `except ValidationError as e: e.measure_refusal` is an error to a type checker, and reading `e.tolerance` on a `contains` refusal is an `AttributeError`. The runtime docstring (`src/py/mod.rs`) names all but `stop`.
