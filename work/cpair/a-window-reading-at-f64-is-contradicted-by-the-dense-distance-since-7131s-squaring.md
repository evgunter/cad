---
id: a-window-reading-at-f64-is-contradicted-by-the-dense-distance-since-7131s-squaring
kind: issue
title: curve_pair's window oracle: a reading at f64 is contradicted by the dense distance at eps 1e-12 on nightly seed 0x4071461b4c688a45, since PR 7131 squares frames at f64
status: closed
opened: 2026-11-22
closed: 2026-12-24
priority: P2
cost: M
refs: [a-touch-window-fuzz-seed-contradicts-the-dense-distance-at-1e-12, 7402, 7131]
---


Found by GREEN (U12) in nightly 44989234943 (main `4d3402ecb1`'s kernel), at ε 1e-12. It is green in the 11-21 nightly 44870651337 (main `f5ef8f2b`), on that run's own seed.

`geom-brep` `curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance` (`oracle.rs`, the assertion at about line 349) fails:

    ε 0.000000000001: 1 readings contradicted (reproduce with CAD_FUZZ_SEED=0x4071461b4c688a45 CAD_FUZZ_EFFORT=1): [
      "draw 7 f64: Recedes on (3.2272599256367685e-10, 3.228751041377335e-10) ring None: a Circle(Circle { frame: Frame {
        origin: (-293.9481167401991, 168.2692198219998, 1.1866774119181317e-7), axis: (1.9599143542866378e-10, -1.819360637945598e-10, 1.0),
        u_ref: (0.8761920509866891, -0.4819621248477306, -2.5941242967692446e-10) }, radius: 457.44658154992277 }) b (120.366928440912, 113.43223485221837)" ]

**This is a contradicted reading, not a refusal.** The reader answers `Recedes` at `f64` on a piece where the oracle's dense distance says otherwise. Until shown otherwise, a contradiction against the dense distance is a soundness question. It may still be the oracle's: its sampling at a piece 1.5e-13 long, 290 m out.

**The merge is PR 7131** (`9bc9d6517b`, `onehome/carrier-frames`). Each result below is the seed above replayed in a child at 1e-12 on hosted CI:
- green at `e4d679d37e` (run 45083192761);
- red at `9bc9d6517b` (run 45083200534);
- under 7131's mutant patch on `4d3402ecb1` (run 45083184695):
  - **F1F alone turns it green.** F1F stores an `f64` frame raw, as main did before 7131.
  - F1X alone and A alone leave it red.
  - All three together turn it green.

So the draw's circle now carries a frame squared at `f64` (7131's `RigidMotion::squared`), and the reader's `f64` reading of that pose is what the oracle contradicts. Which side is wrong is not measured. The sibling row `a-touch-window-fuzz-seed-contradicts-the-dense-distance-at-1e-12` is the `_at_a_touch` row of the same oracle, on another seed.

**Reproduce:**

    CAD_TOLERANCE_EPS=1e-12 CAD_FUZZ_SEED=0x4071461b4c688a45 CAD_FUZZ_EFFORT=1 \
      cargo nextest run -p geom-brep -E 'test(=curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance)'

The row is counted in ONEHOME's `pr-7131s-frame-cost-at-1e-12-is-larger-than-it-counted` (on PR 7402's branch until that merges) as one of the frame cost's two `f64`-squaring rows. Unlike the rest of that count, it is a finding and not a cost. It is not pinned; GREEN greens nothing until Ev rules on the count.
(GREEN, U12)

## A second seed, from `oneround/unsourced-unions` (PR 7294), 2026-11-23

The row's hosted run on PR 7294 (run 45098183324, the slow-set step for the tests the diff edits) reds the same way at ε 1e-12 on seed `0xfe838f340344caed` (`CAD_FUZZ_EFFORT=1`): `draw 10 f64: Recedes on (-6.599691873753483e-8, -6.592501423312038e-8) ring None`. The draw is a circle of radius 734 whose centre is 721 m out, with a frame tilted by about 3·10⁻¹² against a point pair. Replayed locally, it reds on the same draw with PR 7294's head and with `origin/main`'s `geom-brep` files (`d7963dd38f`). So it is this row's, not that diff's.

## Evidence (germ/co-surface-table, 2026-11-23)

`geom-brep`'s `curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance` is red on `origin/main` at default ε on seed `0x22eb45feecea31d9` (re-run on a main worktree, 2026-11-23, from PR 7431's review).

## Evidence (germ/spiric-near-miss-off-q, 2026-11-23)

The same row is red on main `61a3d77a0b`'s sources on seed `0x856e9c81e4b404d1` at ε unset, 1e-6 and 1e-12: three `Recedes` readings contradicted at ε 1e-12's column, draw 18, a circle of radius 485.93 whose frame's axis is `1.3e-9` off `z`.

**A second seed, on an ellipse held at its centre (2026-11-23, `oneround/conic-pair-readers`).** `CAD_FUZZ_SEED=0x11467e023845fce7` at ε 1e-12 contradicts two `Recedes` readings on draw 48 (`Ellipse::new`, semi-axes 946.7 and 1137.6, centre about (654, 383, 2.6e-5), axis tilted 6e-8 off `z`), identically on that branch's base (PR 7510's head merged with main at `cbf90f201`) and on its head: not that unit's change.

**Another seed, on an ellipse held at its centre (2026-11-23, `oneround/conic-pair-readers`'s final head).** `CAD_FUZZ_SEED=0x5e2dc7549959d0a2` at ε 1e-12 contradicts one `Recedes` reading. It is draw 48: `Ellipse::new`, semi-axes 742.4 and 370.4, centre about (8.9, −739.1, −2.9e-8), axis tilted 4e-11 off `z`. It is red identically on that branch's base (PR 7510's head `0645d2b68` merged with main `258f0d80b`), so it is not that unit's change.

**Pinned red (GREEN U13, 2026-11-23, PR 7558).** Ev ruled on PR 7505 that PR 7131's frame cost stands. This row is a wrong answer, not that cost, and is pinned as one. `a_window_reading_the_dense_distance_contradicts_is_pinned_red` (`oracle.rs`) replays the sweep on `CONTRADICTED_SEED` with a fixed replay text and pins the whole failure text: the count and draw 7's reading. The oracle's bands are its own, so the seed stops at **every** ε row (default, 1e-6 and 1e-12, measured), not only at 1e-12. The pin goes red when the reading holds (mutant F1F) or a different one is contradicted.

**The fuzzer is red on main at random seeds often (GREEN U13, 2026-11-23).** PR 7558's gate (run 45195294885, default ε) drew seed `0xc960ef101b854219`, and the sweep failed the same way: draw 58, `f64` `Recedes` on a circle of radius 523, 405 m out, contradicted at the needle's band. That is three seeds seen red in one day: this one, `0x22eb45feecea31d9` above, and the nightly's `0x4071461b4c688a45`. The row is in the slow set, so every nightly leg and every PR that edits `oracle.rs` draws it. Since its bands do not read ε, a red seed is red at every leg.
- 2026-11-23 (GERM, PR 7553's fix pass): another seed. At `CAD_FUZZ_SEED=0xabba8ad2f01a1859`, ε 1e-12, `each_window_reading_holds_on_a_dense_distance` reads draw 34 at `f64` as `Recedes` on `(1.68e-8, 2.66e-8)` where the dense distance contradicts it. It does the same on main `9eb483e0c7`.
- 2026-11-23 (GERM, PR 7553): seed `0x1` reds the row too, at ε 1e-12. Draw 58 at `f64` is read `Recedes` against the dense distance, the same on main `64aeba04f9`.
- 2026-11-30 (ONEROUND, PR 7661's hosted run 46493441575, slow-set step): seed `0xb0b8f23e852c2ff1`, at ε 1e-12. Draw 17 is read `Recedes` at `f64` on `(-4.43e-8, -4.31e-8)`, an ellipse about 202 m out. Replayed locally on main `43a63ae34a`, it reds the same way. The diff's one edit in `curve_pair/pose.rs` (`span_reaches`) is a refactor onto `span_reach_bounds`, which has the same body.

## Another seed (2026-11-24)

The slow-set step of `test (kernel)` on PR 7721's head 178df821 (the `from_f64` split), run 45491038880, at ε 1e-12:

    ε 0.000000000001: 1 readings contradicted (reproduce with CAD_FUZZ_SEED=0xf1a52b3870a3ff2d CAD_FUZZ_EFFORT=1): [
      "draw 2 f64: Recedes on (-8.294407381257752e-8, -7.49411029936634e-8) ring None: a Circle(Circle { at: Frame {
        origin: (-34.31712592948188, -520.0918498430135, -6.57769710515127e-7), axis: (-4.416980757276639e-10, 1.2879276924040873e-9, -1.0),
        u_ref: (0.013641054092152391, 0.9999069564930805, 1.2817826317515264e-9) }, radius: 513.1685708671345 }) b (121.2632798098247, 7.154933522639548)" ]

That PR edits `curve_pair/pose/window.rs` (six band widths now enter through `BandWidth::at`, the same `f64` each), so the row ran on it. Replayed locally with that seed at ε 1e-12 on that head and on main `f21ca495`: both fail, with the same contradicted reading to the last digit, so the draw is main's and the PR moves nothing in it.

**Measured failure rate, left enabled (GREEN U27, 2026-12-03).** Over
the ten nightlies from 11-23 to 12-02 (45095384717 to 46817639255), the
random sweep ran on 25 legs that reported it and failed on 2: the 11-28
1e-6 leg (46111899439, seed `0x3ce4a83aae5e47ac`) and the 11-29 1e-12
leg (46228948040, seed `0xb2f5a516b6952492`), both at `oracle.rs:406`.
That is about 8%, under the 20% Ev set for leaving a fuzzer enabled
(2026-12-02, "fuzzers that fail < 20%ish of the time can be left
as-is"), so the sweep stays in the slow set unchanged and GREEN's row
`main-red-the-window-oracle-fuzzer-is-red-at-random-seeds-at-every-eps-since-7131`
is closed onto this one.


## The fuzz draw changed under this row's seeds (2026-12-05)

From ONEROUND's system-libm unit (PR 8258). `test_utils::fuzz::Rng::log_uniform`
reads `libm::pow(10, range(libm::log10(lo), libm::log10(hi)))` from that PR
on, where it read std's `powf`/`log10` (the system libm); about one draw in
ten changes in its last bit, so a recorded seed can draw another input than
it did. Each seed this row records was replayed with the row's test on main
at `f7619cccd` (before) and on PR 8258's fix head (after), at the default ε,
1e-6 and 1e-12 (a test that sets its own band reads it at every row), on
glibc 2.39; red/green before → after, and whether the output is the same:

- `each_window_reading_holds_on_a_dense_distance`, `CAD_FUZZ_SEED=0x4071461b4c688a45` (effort 1): default: red → red (same failure text), 1e-6: red → red (same failure text), 1e-12: red → red (same failure text).
- `each_window_reading_holds_on_a_dense_distance`, `CAD_FUZZ_SEED=0xfe838f340344caed` (effort 1): default: red → red (output differs), 1e-6: red → red (output differs), 1e-12: red → red (output differs).
- `each_window_reading_holds_on_a_dense_distance`, `CAD_FUZZ_SEED=0x22eb45feecea31d9` (effort 1): default: red → red, 1e-6: red → red, 1e-12: red → red.
- `each_window_reading_holds_on_a_dense_distance`, `CAD_FUZZ_SEED=0x856e9c81e4b404d1` (effort 1): default: red → red (output differs), 1e-6: red → red (output differs), 1e-12: red → red (output differs).
- `each_window_reading_holds_on_a_dense_distance`, `CAD_FUZZ_SEED=0x11467e023845fce7` (effort 1): default: red → red (output differs), 1e-6: red → red (output differs), 1e-12: red → red (output differs).
- `each_window_reading_holds_on_a_dense_distance`, `CAD_FUZZ_SEED=0x5e2dc7549959d0a2` (effort 1): default: red → red, 1e-6: red → red, 1e-12: red → red.
- `each_window_reading_holds_on_a_dense_distance`, `CAD_FUZZ_SEED=0xc960ef101b854219` (effort 1): default: red → red (same failure text), 1e-6: red → red (same failure text), 1e-12: red → red (same failure text).
- `each_window_reading_holds_on_a_dense_distance`, `CAD_FUZZ_SEED=0xabba8ad2f01a1859` (effort 1): default: red → red (output differs), 1e-6: red → red (output differs), 1e-12: red → red (output differs).
- `each_window_reading_holds_on_a_dense_distance`, `CAD_FUZZ_SEED=0xb0b8f23e852c2ff1` (effort 1): default: red → red (output differs), 1e-6: red → red (output differs), 1e-12: red → red (output differs).
- `each_window_reading_holds_on_a_dense_distance`, `CAD_FUZZ_SEED=0xf1a52b3870a3ff2d` (effort 1): default: red → red (same failure text), 1e-6: red → red (same failure text), 1e-12: red → red (same failure text).
- `each_window_reading_holds_on_a_dense_distance`, `CAD_FUZZ_SEED=0x3ce4a83aae5e47ac` (effort 1): default: red → red, 1e-6: red → red, 1e-12: red → red.
- `each_window_reading_holds_on_a_dense_distance`, `CAD_FUZZ_SEED=0xb2f5a516b6952492` (effort 1): default: red → red (same failure text), 1e-6: red → red (same failure text), 1e-12: red → red (same failure text).

Where a seed is red on both sides on a different input, the input as
main drew it, before the change, so the counterexample survives it (and
what the PR's head draws instead):

- `0xfe838f340344caed` at default, before: `draw 10 f64: Recedes on (-6.599691873753483e-8, -6.592501423312038e-8) ring None: a Circle(Circle { at: Frame { origin: Point3 { x: 20.366085639548217, y: 721.5460863599857, z: -8.976884614389529e-10 }, axis: Vec3 { x: 3.0741945269069587e-12, y: 1.5438059529848632e-12, z: 1.0 }, u_ref: Vec3 { x: 0.10148003801390731, y: -0.9948375756296582, z: 1.2238667940574316e-12 } }, radius: Size(734.0356708285077) }) b (130.7209487601594, 12.644197664141103)`
  after: `draw 10 f64: Recedes on (-6.599691873753483e-8, -6.592501423312038e-8) ring None: a Circle(Circle { at: Frame { origin: Point3 { x: 20.36608563954823, y: 721.5460863599857, z: -8.976884614389529e-10 }, axis: Vec3 { x: 3.0741945269069587e-12, y: 1.5438059529848632e-12, z: 1.0 }, u_ref: Vec3 { x: 0.10148003801390729, y: -0.9948375756296582, z: 1.2238667940574318e-12 } }, radius: Size(734.0356708285077) }) b (130.7209487601594, 12.644197664141101)`
- `0x856e9c81e4b404d1` at default, before: `draw 18 f64: Recedes on (-3.5996696161571416e-9, -3.593708791333677e-9) ring None: a Circle(Circle { at: Frame { origin: Point3 { x: 329.8571942745354, y: -238.66985405536863, z: -5.149149287453365e-7 }, axis: Vec3 { x: 1.3447031438798332e-9, y: 1.7796935909113367e-10, z: 1.0 }, u_ref: Vec3 { x: -0.8563530413292436, y: 0.5163908099551685, z: 1.059638885458218e-9 } }, radius: Size(485.9343835485745) }) b (89.89532244544982, 43.64333561575498)`
  after: `draw 18 f64: Recedes on (4.926460500258165e-8, 5.499258852987422e-8) ring None: a Circle(Circle { at: Frame { origin: Point3 { x: 329.8571942745354, y: -238.6698540553686, z: -5.149149287453365e-7 }, axis: Vec3 { x: 1.3447031438798332e-9, y: 1.7796935909113367e-10, z: 1.0 }, u_ref: Vec3 { x: -0.8563530413292436, y: 0.5163908099551685, z: 1.059638885458218e-9 } }, radius: Size(485.93438354857443) }) b (89.89532244544982, 43.64333561575498)`
- `0x11467e023845fce7` at default, before: `draw 48 f64: Recedes on (-1.0526037298886871e-8, -1.051929039873587e-8) ring None: a Ellipse(Ellipse { at: Frame { origin: Point3 { x: 654.127916973913, y: 383.367681889126, z: 2.5796039455545014e-5 }, axis: Vec3 { x: 2.843080481077086e-9, y: -5.991306644375768e-8, z: 0.9999999999999982 }, u_ref: Vec3 { x: -0.868328953887605, y: -0.4959887376145319, z: -2.7247477092103056e-8 } }, held: Centre, semi_u: Size(946.7312937145446), semi_v: Size(1137.5584540215098) }) b (190.98485943151033, 181.04005039675624)`
  after: `draw 48 f64: Recedes on (-1.052603729888687e-8, -1.0519290398735868e-8) ring None: a Ellipse(Ellipse { at: Frame { origin: Point3 { x: 654.127916973913, y: 383.367681889126, z: 2.5796039455545014e-5 }, axis: Vec3 { x: 2.843080481077086e-9, y: -5.991306644375768e-8, z: 0.9999999999999982 }, u_ref: Vec3 { x: -0.868328953887605, y: -0.4959887376145319, z: -2.7247477092103056e-8 } }, held: Centre, semi_u: Size(946.7312937145446), semi_v: Size(1137.5584540215098) }) b (190.98485943151033, 181.04005039675624)`
- `0xabba8ad2f01a1859` at default, before: `draw 34 f64: Recedes on (1.677585821052264e-8, 2.6621070871732315e-8) ring None: a Ellipse(Ellipse { at: Frame { origin: Point3 { x: 602.4292560893632, y: -486.4329152900221, z: -1.7831775913015305e-5 }, axis: Vec3 { x: 1.2207874188301708e-8, y: -1.8226067260805963e-8, z: 0.9999999999999998 }, u_ref: Vec3 { x: -0.785174878093021, y: 0.6192740999037578, z: 2.0872247525295697e-8 } }, held: Centre, semi_u: Size(854.3294441882035), semi_v: Size(471.18029679853066) }) b (83.50501528380322, 74.24878217946392)`
  after: `draw 34 f64: Recedes on (1.677585821052264e-8, 2.6621070871732315e-8) ring None: a Ellipse(Ellipse { at: Frame { origin: Point3 { x: 602.4292560893632, y: -486.4329152900221, z: -1.783177591301531e-5 }, axis: Vec3 { x: 1.220787418830171e-8, y: -1.8226067260805966e-8, z: 0.9999999999999998 }, u_ref: Vec3 { x: -0.785174878093021, y: 0.6192740999037578, z: 2.0872247525295697e-8 } }, held: Centre, semi_u: Size(854.3294441882035), semi_v: Size(471.18029679853066) }) b (83.50501528380322, 74.24878217946392)`
- `0xb0b8f23e852c2ff1` at default, before: `draw 17 f64: Recedes on (-4.428749733424251e-8, -4.3102197854495696e-8) ring None: a Ellipse(Ellipse { at: Frame { origin: Point3 { x: 202.05269192809396, y: -13.243226428202531, z: -1.4859569135050482e-10 }, axis: Vec3 { x: 4.723773518056451e-13, y: -1.3181218593464998e-12, z: 1.0 }, u_ref: Vec3 { x: -0.9978607217761606, y: 0.065375683066105, z: 5.575399221426342e-13 } }, held: Centre, semi_u: Size(267.8699079314072), semi_v: Size(527.8471721592031) }) b (65.38386017676014, 65.34121082433343)`
  after: `draw 17 f64: Recedes on (-4.428749733424251e-8, -4.3102197854495696e-8) ring None: a Ellipse(Ellipse { at: Frame { origin: Point3 { x: 202.05269192809396, y: -13.243226428202531, z: -1.4859569135050482e-10 }, axis: Vec3 { x: 4.723773518056451e-13, y: -1.3181218593464996e-12, z: 1.0 }, u_ref: Vec3 { x: -0.9978607217761606, y: 0.065375683066105, z: 5.575399221426342e-13 } }, held: Centre, semi_u: Size(267.8699079314072), semi_v: Size(527.8471721592031) }) b (65.38386017676014, 65.34121082433343)`

## 2026-12-12: a second seed, red on main (BOXFINISH pose-rate)

`curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance`
drew `CAD_FUZZ_SEED=0xb02c0d8217228265` on PR 8458's gate (run
49026263049). At the 1e-12 band, draw 52 reads `Recedes` at `f64` on
(−6.46e-8, −5.15e-8) of a circle of radius 583 centred about 460 m out,
where the dense distance does not recede. The same seed reproduces on
`origin/main` `6de718b296` with the same one contradiction, so it is
this row's shape and not the PR's.

## 2026-12-13: five more seeds, red on main (CONIC `conic/level-jet`)

`each_window_reading_holds_on_a_dense_distance` was run alone 30 times
locally: 4 runs were red, all at the 1e-12 band, each one `Recedes`
contradiction. The seeds were `0xf1f8403aa2285e24`, `0xdbc92f7c20736b91`,
`0xebd6575527dfaa0f` and `0x5d79680e0a97d144`, plus `0x7e5364b5dc0113cc`
from a fifth run (draw 55, a circle of radius 660 against `b`
(109.9, 109.9)). Each reproduces on `origin/main` 3220734c9 with the same
contradiction text, so about one seed in eight is red on main. `b`'s
aspect is at most 13 across them (four of the six contradictions read
`b` round), so they are not the thin-level exposure of
`work/conic/the-windows-level-jet-is-read-exact-where-its-rounding-grows-with-the-aspect.md`.

- 2026-12-11 (ONEROUND U1, PR 9010's slow set): seed `0x33c22a3d5023314b` at ε 1e-12 finds three `Recedes` readings the dense distance contradicts (draw 44, an ellipse of semi-axes 843 and 2408 held at its centre about 750 m out), identical on `origin/main` at `2c357c9f08` and on PR 9010's head.

## 2026-12-17: the rate on main, and seven more seeds red at every eps (GREEN lane C)

On main `5e043ae29`, the sweep run alone at fresh random seeds is red at 15 of 200 with `CAD_TOLERANCE_EPS=1e-12` and 9 of 100 at the default ε, about 8%, every red an `f64` `Recedes` at the needle band. CONIC's seven seeds from PR 9157's review (`0x7e480d85753c24d8`, `0x8fbd8293ee15d987`, `0x07a98f9a09176d41`, `0xf4b64c49cc3b7770`, `0x391f23e391179275`, `0x3dacc4b93ae01457`, `0xfe80e90576b45ebf`) and the 12-15 nightly's `0xd4ec372cfe800e10` are each red at the default ε and at 1e-12 with the same count of contradictions: the band is the sweep's own, so the eps row does not matter. GREEN leaves the sweep enabled under Ev's 20% rule (`work/green/main-red-the-window-oracle-fuzzer-reads-recedes-contradicted-at-seven-of-32-seeds-at-eps-1e-12.md`, closed).

## 2026-12-22: another seed (BOXFINISH, PR 9750)

`CAD_FUZZ_SEED=0x3ef22034c2bdf167 CAD_FUZZ_EFFORT=1` on PR 9750's slow
set (run 50990227310): draw 34, an `f64` `Recedes` on a circle of radius
797.6 m, at the needle band. The same seed gives the same draw on main
`3787c9bca9`, so it is this row's shape and not that PR's.

Another PR 9750 slow set (run 51098971175) drew
`CAD_FUZZ_SEED=0x9226327b9414a0dc CAD_FUZZ_EFFORT=1`: draw 42, an `f64`
`Recedes` on (-3.0449e-10, -3.0433e-10) of a circle centred about 333 m out.
The same seed gives the same draw and interval on main `126147c7d6`.

- 2026-12-23 (`sectarms/carrier-doubles-back`, a local run at ε 1e-6): seed `0xe802dbf0ebeb27e7` at effort 1 fails `each_window_reading_holds_on_a_dense_distance` at draw 10, `Recedes`. The branch does not touch `curve_pair`.

**Another seed (2026-12-23, `boxfinish/an-undecided-ring-is-no-ring`).** `CAD_FUZZ_SEED=0x616d25da63f53ee3` (`CAD_FUZZ_EFFORT=1`) contradicts one `f64` `Recedes` reading in ε 1e-12's column, draw 50: a circle of radius 573.455 about (−52.74, 570.62, 4.1e-8), its axis 7e-11 off `z`, on (−5.5778e-9, −4.8287e-9). Red twice on that seed, with `pose/window` and `polish.rs` the same as `origin/main`'s (`4ec07272f0`), so it is not that unit's change.

## 2026-12-23: an arc no ring bounds hands on no `Recedes` (BOXFINISH, PR 9931)

Every contradiction this row records is a `Recedes` with `ring None`. PR
9931 orders that arc's readings anew: a receding piece is `Off` where its
near end is, and otherwise the span's walk reads it, so the bare claim is
never made. Measured on that PR: the sweep at 160 fresh seeds is green at
every one (about 8% were red on main), and so are ten of the seeds above.
The pin on `0x4071461b4c688a45` is a plain row now
(`the_seed_that_contradicted_a_receding_reading_holds`).

What is left for this row's owner: the bounds that say a piece recedes
(`pose::window`, `recedes`) are what they were, so on those draws they may
still say so where the dense distance does not. A ringed arc still hands
the claim on, and the sweep has not been seen to contradict one there.

## Closed (2026-12-24, tracker clean-up): merged into `a-touch-window-fuzz-seed-contradicts-the-dense-distance-at-1e-12`

Every contradiction recorded here is a `Recedes` on an arc no ring bounds, and since PR 9931 such an arc hands on no `Recedes`: that PR's sweep was green at 160 fresh seeds, and this row's pinned seed is a plain row (`the_seed_that_contradicted_a_receding_reading_holds`). What is left, the bounds behind `recedes`, is the other row's question.
