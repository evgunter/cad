D = DEMONSTRATED, I = BY-INSPECTION.

## 1. Correspondence

**BILATERAL**

| # | Finding | A | B | Class |
|---|---|---|---|---|
| 1 | `tied` guard unpinned | MINOR D | MINOR D | test-gap |
| 2 | Cut-rim piece reversal unpinned | MINOR D | MINOR D | test-gap |
| 3 | Slit use order pinned only by slow row | MINOR D | MINOR D | test-gap |
| 4 | Stale "refuses a rim of two" comment | MINOR I | MINOR I | doc |
| 5 | `Sectors` doc outdated | MINOR I | style I | doc |
| 6 | Guard at `:10659` unpinned | NOTE D | NOTE D | test-gap |
| 7 | Fixture sets `tied: true`, unlike the lift | NOTE I | within MINOR 5, I | test-gap |
| 8 | Orphaned doc heads `Walk` (#10014) | style I | NOTE I | doc |
| 9 | `spelled` closure duplicated | style I | style I | style |
| 10 | `(usize, bool)` unnamed | style I | style I | style |

**UNILATERAL to A**

| # | Finding | A | Class |
|---|---|---|---|
| 11 | Structural-refusal test doesn't guard its subject | MINOR D | test-gap |
| 12 | Two re-pins undisclosed | MINOR I | claim |
| 13 | "Four wedges" case dropped, undisclosed | MINOR I (its verdict was run) | claim |
| 14 | `:4970` slit-as-`Structural` text stale | MINOR I | doc |
| 15 | Multi-visit refusal has no follow-up row | NOTE I | doc |
| 16 | Slit within ε of rim reads `Crosses` | NOTE D | code |
| 17 | `step`'s two-way arm unreachable | NOTE D | code |
| 18 | `classes` uses first common edge's class | NOTE I | code |
| 19 | Use direction, `plus != turned` spelled twice | style I | style |
| 20 | `Sides` a third record | style I | style |
| 21 | `seam`/`two_way` overlap | style I | style |
| 22 | 0/1/many match copied | style I | style |
| 23 | `find(on_no_loop)` relies on distant filter | style I | style |
| 24 | Shared-slit wall certified off carrier alone | style I | style |
| 25 | `ptr::eq` recovers partner | style I | style |
| 26 | `Facts::of` five-tuple | style I | style |
| 27 | `on_no_loop` reads `slits` | style I | style |
| 28 | `Boundary::outer` holds rings (#10014) | style I | style |

**UNILATERAL to B**

| # | Finding | B | Class |
|---|---|---|---|
| 29 | Ignoring `turned` in the lift survives | MINOR D | test-gap |
| 30 | "Still cross" controls overstated | MINOR I | claim |
| 31 | "Every other reader gets none" not literal | MINOR I | claim |
| 32 | "One edge behind a side" unpinned | NOTE D | test-gap |
| 33 | Multi-visit slit refusal unnecessary | NOTE I | code |
| 34 | Tracker rows cite absent probes | NOTE I | doc |
| 35 | Edge-ownership rule has two homes | style I | style |
| 36 | Prose outweighs code | style I | style |

Judgement call: 15 and 33 concern the same refusal but differ (untracked versus unnecessary). Merged, they'd be one bilateral NOTE.

## 2. Counts

- Bilateral 10, unilateral to A 18, unilateral to B 8 (36 total).
- Severity divergences 3: #5 (MINOR/style), #7 (NOTE/within MINOR), #8 (style/NOTE).

## 3. Tally candidates

**None.** Neither report raises a MAJOR, so (a) fails for every row. On (e), both reports are complete, though each stopped a long test run. Rule 4 fairness was outside my reading; it can't change the result.

## 4. Contradictions

- **Direct (#11).** A: `a_structural_refusal_at_an_end_stands` "stays green when the three-edge arm (10703–10706) lets a later `Local` overwrite a `Structural`… it likely never guarded what its doc names" (run). B: it "still guards its subject, by inspection."
- **Possible (#16).** A: "A tied slit 0.5ε or 1e-16 inside the rim's line reads `Crosses`. It is valid in exact terms… so arguable." B: "no wrong certificate and no false crossing", having run slits "0.5ε and 2ε off a corner". The configurations may differ.
- **Possible, same caveat.** A: "2ε refuses `Sliver`". B: "The 2ε-off end refuses `Uncertified`."
- **Wording, `tied`'s scope.** A: the lift sets it "only for cut rims and slits". B: it "covers cuts, spans, meetings and slits".
