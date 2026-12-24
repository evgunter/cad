# REFS — plan

## Slate and order

1. The indexed-read row, `an-indexed-read-of-rank-two-has-no-family`: a
   representation question, likely one designer pair first. Re-pointing
   an index from Python is PYDOOR's
   `python-slot-words-stop-short-of-a-step-index`.
2. The rest by band and cost.

## Review posture

The repo-wide review tiers (`memories/orchestration-model.md`) apply.
The log names each unit's tier and its reason at dispatch.

## Exit criteria

None beyond the slate.

## From WIRETAIL (merged 2026-11-20)

WIRE's P3 and P4 tail: the selection vocabulary's missing atoms, label and kind-mirror hygiene, and at-rest gating repeated per consumer.

Opened 2026-10-17 by WIRE's priority-seam cut. Nothing dispatched.

### The slate

**23 budget points** in the rows below. Only P0 and P1 rows count
against the ceiling of 30 (`work/README.md`, Track size).

| pri | item | cost |
|---|---|---|
| P1 | `selector-has-no-sharp-edge-atom-so-a-kind-pair-takes-tangent-seams` | M +design |
| P3 | `adjacent-kinds-cannot-tell-a-crease-from-a-co-surface-seam` | M |
| P3 | `a-name-pattern-cannot-say-descends-from-this-node` | M |
| P3 | `id-lowerings-to-u64-tokens-drop-the-ordinal` | M +design |
| P3 | `attr-label-has-no-reader` | M |
| P3 | `a-body-value-consumed-by-k-nodes-is-gated-at-rest-k-times` | M |
| P4 | `on-tool-vertex-may-be-a-segment-n1-already-makes-redundant` | M +design |
| P4 | `split-half-side-words-are-spelled-at-three-sites` | E |
| P4 | `the-seated-tools-label-nouns-are-not-pinned-to-the-nodes-they-mint` | E |

`a-verdicts-other-nodes-are-said-by-tag-once-deleted` (P3) opened on
2026-12-12: the viewer's delete splices by continuation, so its case is
reachable.
Deferred: `S40` (the witness stubs; its body cites the ratification,
and its prose half is done).

### Order

The refusal-recourse rows moved to WIREREFUSE on 2026-10-28 (`work/doctail/plan.md`).

The two GS-Q2 rows are one designer weighing (a crease atom changes
SELECT-DESIGN, so a fork goes to Ev). The E rows are one unit.

### Review posture

The repo-wide review tiers (`memories/orchestration-model.md`) apply.
The log names each unit's tier and its reason at dispatch.

**From EMIT's close (2026-10-19).** The label rows above came from
`work/emit/` by `git mv` (+7 points). So did the parked
`a-verdicts-other-nodes-are-said-by-tag-once-deleted`, a selection
verdict's diagnosis that says deleted nodes by tag; it waits on its own
`blocked_on`.

## From NAMECHECK (merged 2026-11-20)

N0's checks: the denotation verifier, the coverage fuzzer, the `RoleSeg` form map, the storage-order perturbation, and the clauses that point at N0.

Opened 2026-10-20 by WIRE's cut. Nothing dispatched.

### The slate

**25 budget points** in the rows below. Only P0 and P1 rows count
against the ceiling of 30 (`work/README.md`, Track size).

| pri | item | cost |
|---|---|---|
| P2 | `a-denotation-verifier-checks-every-name-against-the-finished-body` | H |
| P2 | `a-coverage-fuzzer-finds-legal-bodies-that-refuse-naming` | H |
| P2 | `every-role-seg-variant-maps-to-one-n0-form` | M |
| P2 | `topo-has-no-arena-permuting-helper-for-a-storage-order-name-check` | M |
| P4 | `n0-the-duplicated-naming-clauses-point-at-n0` | M |

### Order

1. **The form map first.** It is small, and the verifier reads it: each `Made` variant's doc lists the structural fields the verifier confirms.
2. **The storage-order helper next.** It is independent of the map and can run in parallel.
3. **The fuzzer.** Every `Naming(*)` refusal it finds on a legal body is a WIRE naming-defect row. File it there; do not fix it here.
4. **The pointer rewrite last,** once the checks it points at exist. It is a re-wording of ratified clauses with no change of substance, so it lands with its own change under CLAUDE.md's re-wording rule.

### Review posture

The repo-wide review tiers (`memories/orchestration-model.md`) apply.
The log names each unit's tier and its reason at dispatch. A unit whose
check could pass vacuously takes a FULL review.

**Class note from WIRE's 2026-10-20 sitting:** a check that cannot go red is the commonest failure here. PR 5460's VACUOUS lists, and its admission lists that red in both directions, are the precedent. Every new check is shown red by a mutant before it merges.
