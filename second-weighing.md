## Review: spec "the blow-up read one order down" (second-order collapsed side)

**What I reviewed.** Branch tip `2756e41585a` ("spec in the row, before code"). It contains only the spec; no code exists yet, so this is a spec review against the tree as it stands. Nothing was built or run. All of the maths below is checked by hand, not executed.

**One thing to know first.** I ran `git checkout FETCH_HEAD` in the shared `/home/user/cad` checkout by mistake. It detached HEAD at `9a47103` (FETCH_HEAD had evidently been overwritten by another fetch). I restored `embedgate/orchestrator` at `d8cdd2331b` straight away; the tree was clean before and after and nothing was lost. Use the sha, not FETCH_HEAD, in that checkout.

**Verdicts**

| Item | Recommendation | Confidence |
|---|---|---|
| Reading 1 (`parted_at_collapse_two`) | Sound; licensed by DESIGN's order-two text. Fix the `m` wording for the negative side. | sure on the maths, likely on the licence |
| Reading 2 (`monotone_blown_two`) | Maths right; needs a high-side sign fix spelled out. No DESIGN sentence records the ρ concession, so it needs a short `[ev]` clause. | sure on the maths, likely on needing Ev |
| Mechanics (Taylor, jets) | Sound. The span gate is stricter than needed; `ders3` has no interval-containment row. | likely |
| Gate on `RulingsWithinBand` | Sound (refusal only), but wrong in two ways as written; derive it from the certificate instead. | likely |

Spec file: `work/embedgate/a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate.md` (cited as "spec:N"). DESIGN lines are `docs/DESIGN.md` at the tip.

### 1. Reading 1 (pair, depth through `order_two::depth_within`)

- **The bound is correct (sure).** The side is one stored point by bit identity, with no band (`crates/geom-brep/src/chart_singularity.rs:274-296`). So `f(0,r) = 0` exactly and `f_t(0,r) = h(r)·n`. Taylor with integral remainder along `t` at fixed `r` gives `f ≥ −(h·n)²/(2m_X)` over X and `f ≤ (h·n)²/(2m_Y)` over Y. Low and high sides both hold, because `(h·n)²` and `S_tt` are even in the sign of `t`.
- **Which `m` on each side (correctness, MINOR as text, MAJOR if coded literally).** spec:60 defines `m` as "the least of `S_tt·n` over the grown cell". That is right for X. On Y, where `S_tt·n < 0`, the least value is the largest magnitude, which would under-state the depth and be unsound. It must be the least magnitude, `−hi(S_tt·n)` over Y grown. The audit row (`min|S_tt·n|`) has it right, and `depth_within` asks for exactly that (`crates/topo/src/order_two.rs:30-31`). Follow `bends_onto_face`, which orients first and then passes `bend.lo()` (`crates/topo/src/injective.rs:12683-12703`). No proposed row kills a far-end-on-Y mutant.
- **`first` is an enclosure over the reach, not a point.** `depth_within`'s contract says "a point read there" (`order_two.rs:27-29`). Here the shared point is blown up, so `first` must be `h·n` hulled over the cell's whole reach on the side line. spec:65 says so; the function's doc will need the wider wording.
- **Licence (likely).** DESIGN 1120-1125 concedes the lower orders' crossing as one distance within ε. DESIGN 1138-1141 says the next order is read where the first's enclosure holds zero at a shared point, and that orders one and two are read. DESIGN 1143-1146 defines the depth as this exact formula. The contact is the body's tangency: the wall's two section edges leave the apex along one ray, the "horn" case at DESIGN 1160-1162.
- **"Not summed" is cited for something DESIGN does not say (likely).** DESIGN 1125-1127 is about the depth beside the shared vertex's own error. spec:65 uses it for `d_X` against `d_Y`. Two depths each within ε allow interpenetration up to 2ε. That is probably acceptable, but it should be stated in the spec's own words, not attributed to DESIGN.
- **The lateral confinement is not within ε (sure).** spec:67 says the conceded crossing is "also confined beside x". The bound it gives is first order in `|h·n|/m`, roughly `√(8d/m)·|S_t|`, so at `d ≈ ε` it is far larger than ε. DESIGN concedes depth, not lateral extent (also DESIGN 1101), so this is licensed. But Reading 1 is asked whenever first order fails at a cell, not only on residue-level walls. It can therefore certify at a shallow cell a real transversal crossing that is ≤ ε deep but wide. On this row's wall the numbers are 1e-34 and 1e-17, so it does not bite.
- **Style (unsure).** `bends_onto_face` asks the depth only where the rate's enclosure holds zero (`injective.rs:12689`). The spec has no such gate; that is not unsound, just a second convention. Also `n` is unit only to an ulp while `metres_per_unit = 1` is passed as an upper bound; a nit.

### 2. Reading 2 (cell or meeting cells; `α + t₂β`, `ρ = t₀·sup|S_t|`)

- **The algebra is right (sure).** `S_r = t·g + t²·F` with `F ∈ ½·hull(S_ttr)` holds because `S_r(0,r) = 0` exactly. The determinant is linear in its second column, giving `α + t₂β`. With β decided sign σ, `σ·det ≥ lo(σα) + t₂·lo(σβ) > 0` for `t₂ > t₀`. Taking the leg at the larger `t` is what makes "both points at `t ≤ t₀`" follow.
- **Confinement holds (sure).** Any coincidence has both images within `t₀·M ≤ ρ` of `x`, since `|S − x| = t·|D|` with `D` in the hull of `S_t` over the grown cell. It also covers an off-side point landing on `x`.
- **`g` must be read at the side line only** (point `t`, interval `r`). `blown_jet`'s `S_tr` hull over the grown rectangle is `t·S_ttr` wide and would make `t₀` useless. The spec's definition (spec:48) is right; this is an implementation trap.
- **Low versus high side: MAJOR unless spelled out (likely).** In chart partials on a high side `S_t = −S_u` and `S_tr = −S_uv`, so α is even. But `S_ttr = +S_uuv`, so β is odd. `blown_jet` returns raw chart partials on the stated ground that every reading is even in that sign (`injective.rs:1824-1828`). That is false for Reading 2: reusing the convention flips the relative sign of α and β. A real fold then reads as `t₀ = 0` and certifies. spec:46 notes the parity rule, but nothing in §2 or the rows enforces it. The "fold is decided" row (spec:110) must run on a high side as well as a low one.
- **Licence: no DESIGN sentence records this concession (likely).**
  - DESIGN 1080-1087 admits the kind: a distance decided within ε, conceded beside what the cells share.
  - The paragraph the spec leans on (DESIGN 1120-1125) is about a side and a separator. Reading 2 has neither; it is the chart's own injectivity.
  - DESIGN has no text on a collapsed side in the tiers at all.
  - Geometrically ρ is a tighter concession than Reading 1's: a whole ball within ε of a vertex. I expect Ev to agree. But it is a new conceded thing in text that binds future work, so it wants one DESIGN sentence through an `[ev]` PR. Per CLAUDE.md, check with `git log -S` first whether 9654's order-zero wording already had Ev's eye.
- **"No rate multiplied by a length" (unsure).** `ρ = t₀·M` is a rate times a parameter extent. I read it as allowed, because `t₀` is a ratio of the readings' own operands and not a cell size or run, and it is reparametrisation-invariant. The spec should argue this, not just assert it at spec:48.

### 3. Mechanics

- **Taylor within one knot span: sound, stricter than needed (likely).** Both expansions need only `S` to be C¹ in `t` over the grown range, that is, no interior `t` knot of multiplicity ≥ degree. `S_t` and `S_tr` are then absolutely continuous in `t`, and the jumping `S_tt` / `S_ttr` are covered by the per-cell hulls that `ders` and `ders3` already take. The first-span-only rule only costs depth. But the rule (spec:50) and its row (spec:111, "a knot of full multiplicity") disagree: the row would not go red if the rule were relaxed to C¹. Pick one. Knots along `r` are fine as argued.
- **Interval jets (likely sound).** `ders` and `ders3` hull every knot cell the interval meets (`crates/geom/src/surfaces/nurbs.rs:1413-1529`), each cell's polynomial evaluated over the whole interval, which is a superset. A weight enclosure that holds zero poisons and fails closed, provided `is_certified` is checked on every operand; `depth_within` does this only for `first`.
- **`ders3` has no containment row (sure).** `crates/geom/tests/surfaces/m5_pr7_ders3.rs` tests it at `f64` only, against central differences. `rect_jet` has containment rows (`crates/geom/tests/surfaces/rect_enclosure.rs:192`, `:372`). A soundness certificate standing on `duuv` / `duvv` over rectangles should add one.
- **Width (unsure).** The rational jets go through the point itself (`nurbs.rs:380-395`), so their width moves with the patch's position. `rect_jet` avoids this by design (`nurbs.rs:1722-1724`). That is precision, not soundness.

### 4. The gate on the `RulingsWithinBand` refusals

It is sound trivially, since it only narrows a refusal. It is well motivated: without it a shallow pair refuses before the depth where order two certifies. As written it has three problems.

- **A fast typed refusal becomes a budget run (likely; Q6).** `rulings_one` returns false when the dot of two headings is not decided positive (`injective.rs:2019-2021`). Applied to `S_tt⊥`, a wall whose bend vanishes or is undecidable at the side reads as "not one heading". It then is not refused and splits to the work bound. Today that wall refuses in 0.4 s; after the change it takes the 630 s path. Sections with zero end curvature (natural-spline ends) pinned at a joint are a plausible instance. spec:93 discloses the case as "outside this row" but says it behaves "as today", which is not so, and schedules nothing.
- **The gate does not match Reading 2 (likely).** `unturned_at_collapse` guards the monotone reading, whose order-two operand is `S_ttr` against `h`, not the heading of `S_tt⊥`. Take a planar lune between two tangent arcs of different curvature: the bends share one heading, yet `β ≠ 0` and Reading 2 would certify it at depth. The proposed gate refuses it at a shallow cell first. The `S_tt⊥`-heading test matches Reading 1 only.
- **The lever is not the second-order parting (likely).** Rulings part at second order by `½·|Δκ|·run²`, a sagitta; `Margin::sagitta` exists and `curves_off` uses it (`injective.rs:2639-2649`). `sin θ` between bend headings times `run` is a length, but not the length of anything the variant's words name.
- **Cleaner form (likely).** Make each refusal the negation of its own certificate read at the side points the cell holds, with zero-size cells: the bend or β sign and the depth or ρ, on point jets.
  - This is DESIGN 1138-1141 verbatim, and `unled_at_collapse` already has this shape at order one.
  - It is exact: every descendant holding those points has hulls containing the point values, and `t₀` and `M` only grow with the cell. So "no depth certifies" is a fact, not a linearisation.
  - It cannot disagree with the certificate, and it covers the zero-bend wall as a typed refusal.
  - The band lever then remains only for a last-order quantity that is tiny but decided.
  - It also removes the hand-kept parallel between `rulings_one`'s criterion and the certificates' (Q1).

### 5. What's missing

- **Convergence is asserted, not shown (unsure; the main feasibility risk).** spec:69 says the bends separate "once their hulls narrow". For Reading 1 the hull's `t`-variation and the `r`-gap between non-meeting cells both scale with cell size, so narrowing alone does not decide it. On this wall the bend heading happens to be independent of `t`, so it likely works. Measure the certifying depth on the pin before hardening the spec, and check it against the per-pair depth cap being re-ruled in 9721.
- **Is Reading 1 needed for this row? (unsure; designer §3).** Reading 2 over the hull rectangle of a non-meeting pair implies the pair meets only within ρ of `x`. On this wall `S_ttr` is nearly constant, so that probably certifies alone, with the tighter concession. Reading 1 earns its place only where bends turn a lot along `r`. Worth one measurement.
- **Pairs overlapping in `r` but apart in `t`, near `v` (unsure).** Neither order's plane parts them, and `one_heading_at_collapse` returns false for overlapping reaches (`injective.rs:1937-1939`). I did not trace whether `near.vertices` ever admits such a pair.
- **Tier 3's tie is not mentioned (likely worth a sentence).** DESIGN says "that the two curvatures are apart is tier 3's fact where it holds one (… a tied vertex)" and is not decided again over a cell (DESIGN ~1176-1180). The apex is where two edges leave on one ray; `tied_apart` / `tied_parted` read that for two faces (`injective.rs:2803`, `:2970`). The spec should say why the self pair reads bends afresh.
- **Rows to add.** High-side fold; Y-side least magnitude; a `ders3` interval containment row; a zero-bend wall with whatever outcome is chosen; a gate row that goes red when the gate and the certificate disagree (the lune).
- **Premises that will rot (Q4).**
  - `one_heading_at_collapse`'s doc, "the order past it is not built" (`injective.rs:1904-1906`).
  - `unturned_at_collapse`'s "stands in for the same unbuilt second-order reading".
  - `work/embedgate/early-band-refusals-the-design-does-not-record.md:21`.
  - `clearance.rs:1185`'s variant words.
  - New sites also need entries in `crates/topo/tests/recourse_roster.rs` and the audit doc.

**Style-lane questions exercised:** Q1, Q3, Q4, Q5, Q6, Q7. Not exercised: Q2 (no code or comments yet) and Q8 (I did not read the 72k-line `injective.rs` end to end).

**Memory.** I read nothing from user memory, and there is nothing new worth saving beyond the FETCH_HEAD hazard above.