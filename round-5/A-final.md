**Designer A, next round. Build the form now on `analysis/design-fork/selection-form-A` (7a8871ebb). It leaves C5 as ratified, so there is nothing to ask Ev about C5.**

I withdraw my C5 change. The form is written in Rust over your harness, `gap.rs` is about 200 lines shorter than main's, and it uses plain f64 with no rounding charge.

**How it reads.** The two questions combine:
- **Transverse:** every cell of the sweep is more than 10 ε of *movement* from tangency (my length: a shift, or a turn levered at R). A critical value is never nearer a level than that, so the critical gap is clear too.
- **Tangent:** a critical value within ε of a level, as C5 says.
- **Neither:** refuse. That includes a pair near a tangency that none of its own critical values shows (a fold).

## 1. Attack on B's form
I had only B's report, not the code. The numbers below are from my rebuild of its rules, so check them against B's probe.

- **C (slope sensitivity): not a danger.** An underestimate only lowers the threshold. To give a wrong transverse it would have to be low by about 10 ε / (u·size), roughly 1,000 times at ε = 1e-12 and 100 m. (argued)
- **C is too large, which costs valid answers.** B adds its terms; the true length is their root of squares, taken together with the value test. With sums and separate tests, your harness at effort 40 failed on 4 of 4 seeds, refusing gaps of 10.1 to 20.4 ε. Adding rule c still failed 3 of 4.
- **Rule c (one critical point) is the risky one.** B's report writes the bracket as G − G′²/(2G″). If G″ is the value *at the point*, it gives **1,027 wrong transverses in 17,097 poses**. With G″ bounded over the cell it gives 0. B should say which it does.
- **Rule c isn't needed.** The bounded version removed 4 of 1,065 refusals past 10.1 ε.
- **Kinks** (core through the partner's axis): B refuses them. One extra bound, how far the offset leans whatever the foot's azimuth, clears most of them.
- **Far poses, and corners held as `T`:** B is right on both, and I took both. Corners held as `T` cost me 8 of 66 transverses at Interval; exact stations restored all of them.

## 2. What callers do near a fold
**Nothing useful, with either question.**
- **A "tangent" there buys nothing:** the march refuses it (`SsiError::PairTangent`), and `Section::Tangent` is itself a refusal. That is why I dropped my wider tangent.
- **A "transverse" only moves the refusal.** I sent 446 poses the sweep calls transverse through the real SSI doors, at 1e-6 and 1e-9. Of the 281 within 1,000 ε of tangency, the march completed 1, returned an empty section for 2 and refused 278, mostly on `CellBudget`. That holds for plain poses as well as folds.

So near-fold coverage should not decide the fork. The march's own limit near tangency is the bigger gap, and may deserve an issue.

## 3. Which to build
**Soundness**
- 37,782 hostile poses, 3,586 of them aimed at folds: 0 wrong transverse.
- 150 poses read tangent though their own gap is past ε. All 150 are within 2 units of input rounding of a pose that is tangent.

**Your harness**

| | result |
|---|---|
| 1e-6 and 1e-9 | all pass |
| 1e-12 | all pass except `no_tube_circle_pose_at_scale…`, on some seeds |
| near-tangent fuzz, effort 40, 3 seeds | all pass |

**That one row is too strict for any plain-f64 form.** It failed on 5 of 40 seeds, reading gaps of 1.06 to 1.16 ε as tangent and one of 9.91 ε as transverse, on tori hundreds of metres across. That is position rounding. It needs a rounding allowance at the band's edge.

**Topo**
- `square_search`: 8 of 8 seeds pass at 1e-12 and at 1e-9.
- 601 torus, section and offset tests: 3 fail, the `torus_ring_rows` already filed as red on main.

**Scalars** (81 poses)
- Nothing contradicts f64, and Dual matches exactly.
- Interval and Dual&lt;Interval&gt; keep every transverse and refuse 1 of 8 tangents.
- Sym boxes refuse more as they widen: at ±100 ε, 18 of 49 transverses.

**What it still refuses that is valid**
- **Folds:** the critical gap is clear but tangency is within 10 ε of movement.
- **Core within about 10 ε of the partner's axis:** two such cone poses, 12 and 16 ε clear, were refused in the effort-60 fuzz.
- Nothing more than 25 ε of movement from tangency was refused in the 34,196-pose broad search.

**Simplicity:** no rule c, no descent, no rounding charge, and two fewer decision rows.

## 4. C5
**No new sentence.** "Critical gap" stays true, and only the README's description of the sweep changed, which lands with the code. "Certified" is a little strong at f64, but I would not spend Ev's time on it alone.

## Before it lands
- `tori_coincide::…along_a_tube_circle_refuses_at_the_gap` is now `…reads_tangent`. It is a true tangency.
- I ran clippy on geom-brep, but not the full workspace tests, CI, or `Probe` on this final version. I did not compare its speed with main's.
- The length's sensitivity has a unit test: shift or turn each spine, and the length moves less than twice as far. That is a test, not a proof.

**Confidence:** line and circle *likely*, close to sure. Cone *likely*. The best remaining attack is a cone with the core near its axis.
