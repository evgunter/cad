# PR 10222: blinded correspondence coding

Sources: `protocol.md` rules 5-7, `A.md`, `B.md`; nothing else was opened. No finding was re-verified; the coding rests on what the reports say.

DEMO = DEMONSTRATED (the report says it was run). INSP = BY-INSPECTION. "-" = not raised.
Verdicts: A APPROVE-WITH-FIXES; B NOT-MERGEABLE-AS-IS.

## 1. Findings

### Substantive

| # | Finding | A severity | B severity | A how | B how | Coding |
|---|---|---|---|---|---|---|
| 1 | Each face is conceded its own ε against ψ, so the pair can cross by about 2ε; the PR's own share-0.999 row certifies a 1.998ε crossing (the edge heights add to it) | MINOR 2 | **MAJOR 1** | DEMO | DEMO | BILATERAL |
| 2 | `SELF_INTERSECTION_END_DEPTH`'s doc says "the other face's side"; it is ψ's other side | MINOR (in 2) | - | INSP | - | UNILATERAL A |
| 3 | `smooth` asks the whole surface's knots, not the cell's, so a far crease refuses a sound pair; not filed | MINOR 3 | MINOR 2 (and style Q6) | DEMO | DEMO | BILATERAL |
| 4 | Unpinned guard: depth from the least bend, not the greatest (`quadric.rs:271`) | MINOR 1 | MINOR 3 | DEMO | DEMO | BILATERAL |
| 5 | Unpinned guard: the rate's turn along the edge (`:235-236`) | MINOR 1 | MINOR 3 | DEMO | DEMO | BILATERAL |
| 6 | Unpinned guard: linear term of the edge's height (`:234`) | MINOR 1 | MINOR 3 | DEMO | DEMO | BILATERAL |
| 7 | Unpinned guard: curvature's division by gradient and chart speed (`:264`) | MINOR 1 | - | DEMO | - | UNILATERAL A |
| 8 | Unpinned guard: `smooth` on the along-edge knots (`:151`) | MINOR 1 | - | DEMO | - | UNILATERAL A |
| 9 | Unpinned guard: across axis; every row presents `XLo` (`:254`) | MINOR 1 | - | DEMO | - | UNILATERAL A |
| 10 | Unpinned guard: turn of ∇ψ in the second derivative (`:208`) | - | MINOR 3 | - | DEMO | UNILATERAL B |
| 11 | Unpinned guard: ψ's cross term in `value` | - | MINOR 3 | - | DEMO | UNILATERAL B |
| 12 | Unpinned guard: the `ended` gate in `second_order_edge` (`injective.rs:3091`) | - | MINOR 3 | - | DEMO | UNILATERAL B |
| 13 | `spline_jet`'s doc over-promises: on a line or point lying on a knot, only the upper span's across-across partial is read | MINOR 4 | - | DEMO | - | UNILATERAL A |
| 14 | So the point-first reading may take the far span's bend for an edge on a C¹ knot line under `XHi`/`YHi`: a possible wrong `Never`, reachability unsure | MINOR (in 4) | - | INSP | - | UNILATERAL A |
| 15 | Stale "no analytic carrier" prose: `EndRead::Parted`, `:22943`, `:23373`, `CertificateArm::SecondOrder`, the sibling row | MINOR 5 | - | INSP | - | UNILATERAL A |
| 16 | `common`'s "which point is found decides nothing" is untrue: it decides refusing at once or on budget | MINOR (in 5) | - | INSP | - | UNILATERAL A |
| 17 | `spline_jet` has no row of its own in geom-brep | NOTE | - | INSP | - | UNILATERAL A |
| 18 | Pairs refused at once before may now split to the budget (B names the `Corner` case; A states the cost generally) | NOTE | MINOR 5 | INSP | INSP | BILATERAL |
| 19 | Each half of the relative curvature must clear the band alone, so a relative sagitta of one to two bands is `Never` though a carrier would certify it; the body does not say so | - (A states the opposite, section 3) | MINOR 4 | - | DEMO for the refusal (the PR's row); arithmetic for the carrier | UNILATERAL B |
| 20 | Three `topo` lib tests fail on B's box, on the base too, against the body's all-green count | - | NOTE 6 | - | DEMO | UNILATERAL B |
| 21 | `JetFrame::about`'s world-axis fallback is undocumented (safe) | - | NOTE 7 | - | INSP | UNILATERAL B |

### Style

| # | Finding | A severity | B severity | A how | B how | Coding |
|---|---|---|---|---|---|---|
| 22 | `Quadric` parallels `Psi` and `off` parallels `curving`; `Psi::Quadric` was planned | style ★Q1 | style Q1 ("matters most") | INSP | INSP | BILATERAL |
| 23 | `smooth` is a second spelling of `first_order_continuous_in` | style Q1 | style Q1 | INSP | INSP | BILATERAL |
| 24 | `Never` is reused for distinct outcomes ("not read"; "not built", "creased") | style Q7 | style Q7 | INSP | INSP | BILATERAL |
| 25 | The strict sign rests on `curves_off`'s internals; `else Negative` could name a zero-straddling bend | style ★Q2 | - | INSP | - | UNILATERAL A |
| 26 | `form` re-derives fundamental forms beside `shape_operator.rs` | style Q1 | - | INSP | - | UNILATERAL A |
| 27 | `depth_within`'s "already found to hold zero" contract is not met by this caller | style Q2 | - | INSP | - | UNILATERAL A |
| 28 | The Interval pin matches a Debug string | style Q3 | - | INSP | - | UNILATERAL A |
| 29 | Split counts and timings are measured and not pinned | style Q6 | - | INSP | - | UNILATERAL A |
| 30 | `between_splines`' tuple-packed parameters and type-ascription shim | style Q7 | - | INSP | - | UNILATERAL A |
| 31 | The half-closed row is retitled but its id still says it certifies | style Q8 | - | INSP | - | UNILATERAL A |
| 32 | The Taylor argument is written out in three places | - | style Q2 | - | INSP | UNILATERAL B |
| 33 | The depth row's doc gives `s²/2` per face, never the pair's gap `s²` | - | style Q3 | - | INSP | UNILATERAL B |
| 34 | `injective.rs` is 80,178 lines and `between_splines` still sits in it | - | style Q8 | - | INSP | UNILATERAL B |

Coding choices:
- The surviving mutants are split by guard (4-12), because the two sets overlap only in part. A's style ★Q3 restates them and is joined.
- A's doubled edge heights are joined to 1. B also measured the height's effect (2.88ε) but does not count it as a breach.
- B's style Q6 (crease refusal not scheduled) is joined to 3, where A also says no row is filed.
- 18 is the loosest join. Read strictly as B's `Corner` case, it would be unilateral to B, with A's cost note a separate finding unilateral to A.

## 2. Counts

| | Total | Bilateral | Unilateral A | Unilateral B |
|---|---|---|---|---|
| Substantive | 21 | 6 | 9 | 6 |
| Style | 13 | 3 | 7 | 3 |
| **All** | **34** | **9** | **16** | **9** |
| MAJORs | 1 | 1 (MAJOR in B only) | 0 | 0 |

With the nine unpinned guards joined as one test-gap finding: total 26, bilateral 7, unilateral A 13, unilateral B 6; MAJORs unchanged.

## 3. Divergences and contradictions

Severity divergences:
- **1**: A MINOR, B MAJOR. Same row and same 1.998ε measurement. A leaves per-piece or per-pair as a ruling ("unsure"); B reads DESIGN as per pair and calls the claim falsified. This drives the verdict split.
- **18**: A NOTE, B MINOR.

Contradictions:
- **Whether another separator would settle the refused pair (19).** A: the mean and bisector are optimal, so the point reading "refuses nothing a different ψ would settle", apart from its MINOR 3 and 4. B: a carrier would certify pairs with a relative sagitta of one to two bands. These cannot both hold as written.
- **`spline_jet` at knots (13).** A: 1,820 misses, all `duu`/`dvv`, on lines or points lying on a knot. B: "held", 0 misses in 51,840 comparisons, with interior knots. B does not say it sampled lines or points on a knot, so this may be coverage. A's own claim-3 note also says every sample was enclosed, ends on knots included, which sits badly with its MINOR 4.
- **Wrong certificate (1).** A's verdict says "No wrong certificate found"; B says the arm certifies a pair crossing beyond the conceded depth. They differ on the contract, not on the measurement.
- **Crease disclosure (3).** A: "undisclosed as whole-surface". B's style Q6: "disclosed and not scheduled". Partial: B may mean the crease refusal in general.

## 4. Tally candidates

**None.** The only MAJOR (1) is bilateral, so it fails rule 6(a); no unilateral finding was raised as MAJOR.
Fair-pair status (rule 6(e)) cannot be judged from these files, and does not affect this result.
