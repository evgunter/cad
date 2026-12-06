# M22 — the first-order (affine) reading: what it decides, what it costs, whether it is sound

Tree: `boxfinish/probe-switch-off` (main with PR 7712, box arm off), prototype `geom_core::sym::m16`
(`affine`, `m22_read`, `invalid_read`, `member_intervals`), commits ae7c3c4b5c to 8f9c3596a8, each pushed
before its run. Populations: the tour's first drive (1,023 leaves), `editor-core`'s 312 drives, `m19_tilted_cut`.
**Measured** unless marked. This file is the notes as they were sent, in order, under one head; the head
carries what a reader needs before the tables and every later correction to an earlier note.

## 0. Read first

- **What "affine" denotes.** Per ask, the margin's expression graph evaluated as `c + Σ k_i ε_i + r·[−1, 1]`,
  one ε per moving bracket, centred on the box midpoint. Each non-linear operation is linearised about its
  operand's centre with a per-operation first-order remainder; it is not a Chebyshev fit and not a gradient of
  the whole margin. A root reaching zero and an `atan2` touching its cut enter as their interval image. A
  straddling `Select` / `Min` / `Max` / `Hull` reads the mean of its arms with the half-difference in the
  remainder. Opaque nodes enter as their value enclosure. The class is the band test on value ∩ reading.
  "Form" is the form reading (M16), "centred" is M17's.
- **The switches.** Every answering run had the M17 switch set: A1 = `BOXFINISH_M17=1 BOXFINISH_M16_VALUES=1
  BOXFINISH_M22_ON=1` (affine answers undecided asks); A3 = A1 + `BOXFINISH_M22B_ON=1` (also invalid margins).
  `BOXFINISH_M22_ON` and `BOXFINISH_M22B_ON` are inert without `BOXFINISH_M17`. `=2` falls back to the form.
  `BOXFINISH_M22_FIRST` asks before the ladder; `BOXFINISH_M22_HULLCHECK` is the interval member check.
- **A requirement the prototype does not meet: the value travels with the node.** Its opaque-node values come
  from a per-thread side table filled as nodes are minted in the leaf, so a run that takes nodes from the drive
  memo reads fewer of them, and `two_drives_are_the_same_on_one_thread_or_many_and_with_the_table_or_without`
  fails under it. 859 corpus `period_near_mark` asks decline for the same reason (an opaque node with no value).
- **Corrections to earlier notes; the sections below are as sent, so read these with them:**
  - The corpus's 24 sign disagreements and 144 empty intersections (§2) were the probe's memo, stale across
    boxes in one test that replays leaves outside the driver. Memo keyed to the box; re-take clean (§10):
    34,091 undecided asks, affine decides 26,936, 0 disagreements, 0 empties.
  - The tilted cut's real change is between offsets 0.399574 and 0.399576, not at 0.4 as first inferred (§5).
  - The reading's cost a leaf on the cut is +55 to +63 % (§8), not comparable with a 3 to 7 % figure taken on
    other boxes; on the tour A1 is +41 to +43 %, A3 +4 %.
  - Leaf times in §4 carry the observe pass's overhead; §8's are the lean ones.
- **Result in one paragraph.** The reading decides 81 % of the tour's undecided asks, 79 % of the corpus's, 89 %
  of the cut's, at 0.5 to 0.7 ms an ask (form 3 to 41 ms), and gives a valid deciding margin on all 35,044 of
  the tour's invalid asks and 9,942 of the corpus's 10,226. Switched on, no verdict turns: every newly
  certified leaf's members equal the witness (5,244 of 5,244 on the corpus) and every newly named flip was
  rebuilt at f64 and is real. No sampled member's reading leaves the enclosure on any ask, Hulls included.
  It does not move a leaf on the tour's first drive (its splits are real crossings). With PR 7724's two
  box-side repairs reverted under A3, nothing changes (§11).
- **Not run, and why.** The "everything" arm (affine, else form) on the tour and corpus: 43 s a leaf, stopped
  by hand. M22e: taken by the second lane. PR 7848's port: not done (M22c was the second lane's; §3 is this
  lane's own four-way run, which crossed). 2428efa51d reverted as a third arm of §11: it does not revert
  cleanly. The cut and corpus on the reverted arm without the reading.
- Tabulators: `probe/m22/`.

## 1. M22a.1: tour and tilted cut, observe

*(as sent 2026-12-05 20:01 UTC)*

M22a.1, tour and tilted cut (probe lane); the corpus pass is running (about 25 more minutes) and follows. Prototype pushed: `boxfinish/probe-switch-off` at ae7c3c4b5c (`m16::affine`). Observe only: nothing answers. Measured unless marked.

WHAT "AFFINE" IS HERE: per ask, the margin's expression graph evaluated as `c + Σ k_i ε_i + r·[−1, 1]`, one ε per moving bracket, centre the box midpoint, coefficients rounded outward into r. Products exact up to the cross term. Each non-linear elementary operation is linearised about its operand's centre with slope the midpoint of its derivative's enclosure over the operand's range, the error bounded by (derivative range − slope) × (operand range − centre): a per-operation first-order remainder, not a Chebyshev fit and not a gradient of the whole margin. A root whose operand reaches zero, and an atan2 whose operand box touches its cut's side, enter as their interval image with no symbol. A straddling `Select` / `Min` / `Max` / `Hull` reads (A + B)/2 with the affine half-difference's range in the remainder. Opaque nodes enter as their value-channel enclosure. Every node also carries its natural interval enclosure met with its affine range, and a derivative is enclosed over that. The ask's class is the band test on value ∩ reading, as the other two columns. "Form" is the form reading at its fullest step (frozen nodes opened, depth 32), "centred" is M17's.

TOUR, FIRST DRIVE: 37,229 undecided asks (invalid margins are not among them)

| predicate | asks | form: decided / straddles / declines | centred | affine | µs: form / centred / affine |
|---|---|---|---|---|---|
| curve_carrier_clear | 12,538 | 248 / 7,776 / 4,514 | 0 / 0 / 12,538 | 12,538 / 0 / 0 | 57,361 / 703 / 1,183 |
| azimuth_near_cut_side | 5,453 | 912 / 3,876 / 665 | 420 / 868 / 4,165 | 5,453 / 0 / 0 | 52,850 / 119 / 140 |
| period_near_mark | 5,448 | 306 / 4,110 / 1,032 | 0 / 2,560 / 2,888 | 2,260 / 3,188 / 0 | 37,450 / 16 / 16 |
| curve_carrier_gap | 4,816 | 0 / 2,560 / 2,256 | 0 / 0 / 4,816 | 4,816 / 0 / 0 | 4,411 / 123 / 204 |
| curve_pair_span_end_side | 3,048 | 0 / 2,400 / 648 | 0 / 2,400 / 648 | 0 / 3,048 / 0 | 851 / 6 / 7 |
| side_at_infinity_winding | 2,954 | 42 / 230 / 2,682 | 0 / 0 / 2,954 | 2,954 / 0 / 0 | 52,229 / 758 / 1,850 |
| curve_face_pose_disc | 1,512 | 456 / 1,056 / 0 | 744 / 0 / 768 | 1,512 / 0 / 0 | 66,968 / 1,300 / 1,436 |
| assert_bound | 812 | 0 / 812 / 0 | 0 / 812 / 0 | 0 / 812 / 0 | 138 / 75 / 71 |
| bool_ruled_region_frame | 648 | 0 / 0 / 648 | 0 / 0 / 648 | 648 / 0 / 0 | 51,181 / 39 / 43 |
| ALL | 37,229 | 1,964 / 22,820 / 12,445 | 1,164 / 6,640 / 29,425 | 30,181 / 7,048 / 0 | 40,937 / 388 / 656 |

- Affine decides 30,181 (81 %); form 1,964 (5 %); centred 1,164 (3 %). Everything the form or the centred reading decides, affine decides, with the same sign (0 disagreements). It never declines. What it leaves straddling is `assert_bound` (812, the real crossings of M17/M18), `curve_pair_span_end_side` (3,048) and 3,188 of `period_near_mark`.
- The winding: all 2,954 non-invalid `side_at_infinity_winding` asks decide (e.g. value enclosure [−7.7, 2.5]·1e-? reads [6.44, 7.06] in the same units, members 6.68 to 6.80). The 8,258 INVALID winding asks are not in this table; they are M22b's.
- Cost: 0.66 ms an ask on average (1.85 ms on the winding), the centred reading 0.39 ms, the form 41 ms. Graph work is memoised per leaf in both graph readings.

TILTED CUT, four widths, reading off: 708 undecided asks
- form 575 / 83 / 50; centred 512 / 105 / 91; affine 627 / 81 / 0. Affine decides 55 the form does not; the form decides 3 affine does not (`side_at_infinity_edge` 1, `side_at_infinity_edge_span` 2). `bool_join_nearest` 111 of 111 (form 99), `side_at_infinity_vertex` 8 of 11 (form 0). µs: 3,430 / 611 / 600.

SOUNDNESS CHECK I RAN: the margin evaluated at f64 at 13 members of the box (five on the diagonal, eight corners) must lie inside the affine enclosure: 0 outside, on every ask where members exist. UNCHECKED BY IT: 13,152 tour asks whose graph passes a `Hull` node (most of `period_near_mark`, `curve_carrier_gap`, `curve_pair_span_end_side`, part of `curve_carrier_clear` and `azimuth_near_cut_side`), where no member value exists to compare; there the enclosure is sound by construction only, and the end-to-end check is M22a.2's member rebuilds.

NOT MEASURED YET: the corpus; M16b's own form column at step 7 beside these (this table's form is the fullest one, which is also why it costs 41 ms); the affine reading on the invalid asks.

## 2. M22a.1: the corpus, observe

*(as sent 2026-12-05 20:14 UTC)*

M22a.1, the corpus (probe lane), completing the note of 19:55. `editor-core`'s 312 drives, observe only, same three columns. Measured.

A PROBE DEFECT FOUND AND EXCLUDED FIRST: the two graph readings (centred and affine) memoise per leaf and clear the memo when the driver labels a leaf. One test, `contradiction_corpus::the_slabs_drives_contradict_nothing_leaf_by_leaf`, replays leaves itself, outside the driver, so its 649 asks read a memo left by another box: 24 sign disagreements with the form and 144 empty intersections with the value channel, all in that test and nowhere else. They are my memo's, not the readings': those asks are left out below, the memo is being keyed to the box before anything answers, and the corpus pass will be re-taken with the fix alongside M22a.2. Outside that test: 0 sign disagreements among the three readings, 0 empty intersections, 0 members outside the affine enclosure.

CORPUS: 33,443 undecided asks (invalid margins not among them)
- ALL: form 7,148 decided / 15,377 straddle / 10,918 decline; centred 7,274 / 8,417 / 17,752; affine 26,427 / 6,106 / 910. µs an ask: form 33,600, centred 421, affine 512.
- Affine decides 19,353 the form does not; the form decides 74 affine does not (`segment_gap` 13, `side_at_infinity_denom` 14, `chord_side` 16, `ring_outer_locus_gap` 16, `side_at_infinity_edge` 8, `collinear_overlap` 4, `side_at_infinity_edge_span` 3). Either decides: 26,501.

| predicate | asks | form d/s/decl | centred d/s/decl | affine d/s/decl |
|---|---|---|---|---|
| azimuth_near_cut_side | 9,190 | 2,879 / 3,048 / 3,263 | 3,779 / 1,980 / 3,431 | 9,190 / 0 / 0 |
| curve_carrier_clear | 4,927 | 0 / 1,568 / 3,359 | 0 / 0 / 4,927 | 4,919 / 8 / 0 |
| curve_face_pose_disc | 3,711 | 72 / 3,079 / 560 | 192 / 272 / 3,247 | 3,135 / 576 / 0 |
| curve_carrier_gap | 3,216 | 0 / 1,488 / 1,728 | 0 / 0 / 3,216 | 3,212 / 4 / 0 |
| period_near_mark | 3,133 | 90 / 1,640 / 1,403 | 0 / 1,562 / 1,571 | 892 / 1,382 / 859 |
| bool_ring_run_winding | 1,818 | 1,723 / 91 / 4 | 1,420 / 398 / 0 | 1,727 / 91 / 0 |
| extrusion_normal_component | 1,606 | 0 / 1,606 / 0 | same | same |
| side_at_infinity_order | 1,329 | all decided by all three | | |
| segment_gap | 1,065 | 399 / 666 / 0 | 395 / 670 / 0 | 419 / 646 / 0 |
| side_at_infinity_winding | 754 | 101 / 437 / 216 | 0 / 0 / 754 | 666 / 39 / 49 |
| side_at_infinity_edge | 682 | 295 / 342 / 45 | 93 / 532 / 57 | 458 / 224 / 0 |
| path_junction_turn | 554 | 0 / 554 / 0 | same | same |
| assert_bound | 269 | 0 / 269 / 0 | same | same |

(smaller rows in the tabulator's output; `m22.py corpus-obs`.)
- What no reading decides is, as on the tour, the turned decisions of real flips (`segment_gap` 646, `path_junction_turn` 554, `extrusion_normal_component` 1,606, `assert_bound` 269) and the least-band ties.
- Affine's 910 declines by cause: 859 `period_near_mark` through an OPAQUE node with no value recorded (the probe notes values at one-, two- and three-child constructors only, so an opaque leaf node has none: a gap of the prototype, being closed), 49 `side_at_infinity_winding` on a quotient whose divisor's range holds zero (a domain that really fails over the box), 2 `ssi_hull_sup` on a free variable.

SO, THE NUMBER THE POSITIONS TURN ON, all three populations: the first-order reading decides 81 % of the tour's undecided asks (form 5 %), 79 % of the corpus's (form 21 %), 89 % of the tilted cut's (form 81 %), at 0.5 to 0.7 ms an ask against the form's 3 to 41 ms, agrees in sign wherever two readings both decide, and declines almost nowhere. It does not subsume the form entirely (77 asks across corpus and cut go the other way).

NEXT, in the order you set: M22c (the side reader four ways). While its fixtures are ported I am rebuilding with the memo fix, opaque values recorded, and the M22b hook (form and affine read at the INVALID asks, declines by cause), so M22a.2 / M22b can run after M22c without another build.

## 3. M22c: the side reader four ways (this lane's run)

*(as sent 2026-12-05 20:53 UTC)*

M22c, the side reader four ways (probe lane). Tree `boxfinish/probe-switch-off` at the tip pushed before the run (the M22 commits; answer-only ON in every arm). Measured unless marked.

WHAT I RAN, AND WHAT IT IS NOT: the M14 harness on this tree (`topo`'s `m14_probe` rows and `sweep`'s `m14_slab_probe`), not PR 7848's fixtures: the door slab; `lined_brick` (edges carry stated lines); `brick_at` (none); the tilted bricks at tilts (0.3, 0.2) and (−0.45, 0.6); top at 1 ± w, w = 0.05 / 0.1 / 0.25 / 0.45, `Sym<Interval>`; each aim's reading (`each_aim_report`) and the reader's (`aimed_rays_report`). Arms: (1) today; (2) form reading answering (`M16_ON=7`); (3) the affine reading answering undecided asks; (3b) affine answering INVALID margins too (M22b's switch); (4) one ray for every member = my hand collapse (`BOXFINISH_M14_FIX`: aim and direction replaced by their enclosures' midpoints in `aimed_ray`), NOT PR 7848's `places`: I did not port that branch. Then the tilted cut through the driver under the same arms.

WIDEST HALF-WIDTH AT WHICH EACH AIM READS ITS SIDE ("–" = none of the four)

| body, aim | today | form | affine | affine + invalid | fixed ray |
|---|---|---|---|---|---|
| slab / lined brick, moving cap | 0.25 | 0.45 | 0.45 | 0.45 | 0.45 |
| slab / lined brick, fixed cap | 0.45 | 0.45 | 0.45 | 0.45 | 0.45 |
| slab / lined brick, 4 walls | 0.05 | 0.05 | 0.05 | 0.1 | 0.1 |
| brick (no lines), top | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| brick, bottom | 0.1 | 0.1 | 0.45 | 0.45 | 0.1 |
| brick, 4 walls | – | – | 0.05 | 0.1 | 0.05 |
| tilt (0.3, 0.2), top | – | 0.05 | 0.05 | 0.45 | 0.1 |
| tilt (0.3, 0.2), bottom | 0.05 | 0.05 | 0.25 | 0.25 | 0.05 |
| tilt (0.3, 0.2), walls | –, –, –, – | –, –, –, – | 0.05, –, –, 0.05 | 0.1, 0.05, 0.05, 0.05 | 0.1, –, –, 0.1 |
| tilt (−0.45, 0.6), top | – | – | – | 0.45 | 0.1 |
| tilt (−0.45, 0.6), bottom | 0.05 | 0.05 | 0.1 | 0.25 | 0.05 |
| tilt (−0.45, 0.6), walls | –, –, –, – | –, –, –, – | 0.05, 0.05, –, – | 0.05, 0.1, 0.1, 0.05 | 0.1, 0.1, 0.05, – |

THE READER (any aim answers): slab and lined brick 0.45 in every arm. Brick: 0.1 / 0.1 / 0.45 / 0.45 / 0.1. Tilt (0.3, 0.2): 0.05 / 0.05 / 0.25 / 0.45 / 0.1. Tilt (−0.45, 0.6): 0.05 / 0.05 / 0.1 / 0.45 / 0.1.
- So on these bodies: the form reading moves one aim (the slab's moving cap); the affine reading on undecided asks moves the reader on three of five bodies; with invalid margins read too it reads every body at 0.45 through at least one aim; the fixed ray reaches 0.1 on the walls and tilted caps and no further.
- What stops each arm at its next width: today `side_at_infinity_edge` (walls) and the winding; affine: the winding (its invalid asks); affine + invalid: `side_at_infinity_edge` again; fixed ray: the winding, `side_at_infinity_advance`, and a graze on two tilted walls.

WRONG SIDES: none. No aim reads `In` over a box at any width in any arm; and 2,000 f64 members per arm (100 per body per width) all read `Out`.

THE WINDING UNDER THE FIRST-ORDER READING (arm 3's asks, these rows): the 18 winding asks with a valid value margin all decide (10 Positive, 8 Negative). Of 44 with an INVALID value margin, 37 decide (21 / 16), 2 straddle, 5 decline because an `atan2` operand box really holds its cut. It is not exact, as the designer expected: a quantity that is ±π·reach at every member reads e.g. [4.26, 4.71] or [−4.57, −4.27] (value channel [−0.40, 8.92], [−4.75, 4.13]): a remainder of about 5 % of the size, which leaves the sign decided here. The two that straddle read [−5.64, 5.67].

THE TILTED CUT THROUGH THE DRIVER (answer-only on; certified volume, leaves certified; half-widths 0.05 / 0.1 / 0.25 / 0.45)
- today: 1 (8 leaves) / 1 (16) / 1 (51) / 0.6719 (43), budget 0.3281.
- form: 1 (2) / 1 (4) / 1 (15) / 0.8945 (37), budget 0.1055.
- affine: 1 (2) / 1 (4) / 1 (13) / 0.9440 (28), budget 0.0007, and 9 leaves refused as a NAMED flip, 0.0553: `enters_material` (6) and `bool_join_nearest` (3) turned, on offsets from 0.39987 up. Certified is the whole of [−0.45, 0.39957]. Inferred, not rebuilt: that is the document's real flip at offset 0.4 (the leaves pile onto 0.4000 and M19's driven range stopped at 0.4); today and the form run out of budget before reaching it.
- affine + invalid: identical to affine. Fixed ray: identical to today, leaf for leaf.
- Member replays of every certified leaf, all arms: all equal (today 590, form 290, affine 235, fixed 590). Parted: 0 in every arm.

NOT MEASURED: PR 7848's own bodies and its `places` ray (not ported; say if the hand collapse is not an acceptable stand-in and I will merge acf27e14a onto a throwaway branch, about 1 h); the list of faces a fixed line stops crossing as the box widens (the harness prints the set-aside reason, not a per-face crossing list; the fixed arm's stops above are the nearest thing); a member rebuild beyond offset 0.4 on the cut to confirm the flip is real.

NEXT: M22a.2 with validity reads on and M22b (declines by cause, the two-parameter plate), on the binaries already built: tour first drive, cut, corpus under affine-answers and affine-plus-invalid, each against value ∩ form. About 2 h.

## 4. M22a.2 interim: the reading switched on

*(as sent 2026-12-05 21:39 UTC)*

M22a.2 interim (probe lane): the affine reading switched ON as an answer; answer-only OFF, so these compare with M19 to M21's columns. Arms: A1 = affine answers undecided asks; A3 = A1 plus INVALID margins answered by the affine reading. Still running: the corpus under A3, the "everything" arm (affine, else form, on undecided and invalid), and M22b's observe pass with the declines by cause. Measured.

NO VERDICT TURNS so far. On boxes replayed in both runs, the only changes are bisect → certified and bisect → named flip (the same two kinds the form reading gives); none goes certified → refused or flip → certified. Member rebuilds at f64 (corners, three interior): every certified leaf equal, none differs.

TOUR, first drive (1,023 leaves)
- today 211 / 301 / 511, certified 0.9526, 387 s. A1: the same leaf for leaf, 648 s. A3: the same leaf for leaf, 485 s. (Every split of that drive is `assert_bound`'s real crossing, which no reading decides; the 30,181 asks affine decides do not move a leaf there.) Drive 4 (one leaf): Budget under A1 and A3, as today; only the form certifies it (its 89 `period_near_mark` ties read Zero by the form).
- Leaf times in this mode carry the observe pass's cost (the centred reading is still computed and a line formatted per ask); they are upper bounds for the reading's cost, not it.

TILTED CUT, half-widths 0.05 / 0.1 / 0.2 / 0.4 (certified volume; leaves certified)
- today: 1 (16) / 1 (32) / 0.8281 (53) / 0 (budget 64). Value ∩ form (M19): flip-parted 1 / 1 / 0.8125 / 0.4062; certified 0 / 0 / 0.1875 / 0.5273.
- A1 (affine): parted too, as the form is: flip (no turned decision) 1 / 1 / 0.9375 / 0.8125; certified 0 / 0 / 0.0625 / 0.1870; 31 parted leaves. The parting is the unlogged winding door's, so a better reading of the OTHER asks does not remove it.
- A3 (affine, invalid margins read): NO PARTED LEAF, with answer-only off. Certified 1 (2 leaves, width 0.05) / 1 (4) / 1 (10) / 0.9995 (42); budget 0.0004; and 3 leaves, 0.0001, refused as a NAMED flip on offsets 0.39988 to 0.39998 (`bool_join_nearest` turned). Members 290 of 290 equal. So reading the invalid winding from the expression removes the parting at its source (the winding decides, no aim is set aside), which answer-only removes at the record.
- Those three named flips sit just under the document's corner event at offset 0.4. I have NOT yet confirmed they are real (a rebuild at f64 at those offsets is added to the probe and will run when the chain ends); until then treat them as the one open question on soundness. If the rebuild equals the witness there, that is a turned verdict and a stop.

CORPUS, A1 (279 drives present in every run; 33 drives are excluded: the racing-label test, and tests that fail under the switch before their drives end)
- today: certified 218.9625 (661 leaves), flip 14.8149 (411), budget 38.0785, leaf time 440 s. Value ∩ form: certified 218.9625 (571), flip 14.8149 (329), budget 38.0785, 669 s. A1: certified 220.9644 (567), flip 14.8149 (325), budget 36.0766, 670 s.
- So affine alone gains 2.0019 of certified volume where the form gains none, with the same flip volume; 82 boxes change class against today (47 bisect → certified, 35 bisect → named flip). Members 3,437 of 3,437 equal, 667 of them on 131 newly certified boxes.
- Tests: the usual 30 failures plus 5. One of the five is a determinism row, `two_drives_are_the_same_on_one_thread_or_many_and_with_the_table_or_without`: under A1 two drives of one document differ. Inferred, not traced: the prototype's answers depend on its side table of node values, which is filled only for nodes minted in the leaf, so a drive that takes nodes from the drive memo reads fewer opaque values than one that does not. That is the prototype's defect (a real implementation would carry the value with the node), but it means A1's corpus figures are a lower bound on what the reading decides, and it is the kind of schedule dependence a shipped reading must not have.

## 5. The cut's named flips rebuilt at f64

*(as sent 2026-12-05 22:08 UTC)*

(probe lane) The open soundness question from M22a.2's interim is closed, the right way. The tilted cut rebuilt at f64 at named offsets against the witness's vector (half-width 0.4): EQUAL at 0.39, 0.395, 0.399, 0.3995, 0.39957, 0.3995728, 0.399574; DIFFERENT at 0.399576, 0.39958, 0.3996, 0.3997, 0.3999, 0.39998, 0.4, 0.4001, 0.41, 0.45. So the document really changes between offsets 0.399574 and 0.399576 (not at 0.4 as I had inferred), and stays changed.
- The affine arms' last certified leaf ends at 0.39957275: the certified set stops 1e-6 to 3e-6 short of the real change, in both the driver arm with answer-only (M22c) and A3. Every certificate there is true.
- Their named flips (0.39988 to 0.39998, and above 0.4 in M22c's wider box) lie inside the changed region: real flips, correctly named. No verdict turned.
- Today and the form reading never get there: both stop at Budget from about 0.155 and 0.355 up (answer-only arm) or cover [0.39, 0.4] with Budget leaves.
Also from the finished arms: the "everything" arm (affine, else the form at step 7, on undecided and invalid asks) is UNUSABLE on the tour as prototyped: 99 leaves in 20 minutes (43 s of leaf time each against 0.4 s), so I stopped it; on the tilted cut it gives the same result as A3. The corpus under A3 and the two-parameter plate are in hand (the plate now certifies part of its box and its test passes); they go in M22b's report with the declines by cause once the observe pass, running now, ends (about 20 min).

## 6. M22b and the rest of M22a.2

*(as sent 2026-12-05 22:46 UTC)*

M22b and the rest of M22a.2 (probe lane). Tree `boxfinish/probe-switch-off` (M22 commits pushed before each run). Answer-only OFF. Measured unless marked.

M22b.1 INVALID MARGINS READ FROM THE EXPRESSION (observe; tour first drive, all 1,023 leaves): 35,044 asks whose value-channel margin is invalid

| predicate | asks | form: valid / decides | affine: valid / decides |
|---|---|---|---|
| curve_carrier_clear | 13,392 | 6,880 / 3,352 | 13,392 / 13,392 |
| curve_pair_span_end_chord | 8,928 | 0 / 0 | 8,928 / 8,928 |
| side_at_infinity_winding | 8,260 | 37 / 0 | 8,260 / 8,260 |
| curve_carrier_gap | 4,464 | 0 / 0 | 4,464 / 4,464 |
| ALL | 35,044 | 6,917 / 3,352 | 35,044 / 35,044 |

- THE FIRST-ORDER READING GIVES A VALID, DECIDING MARGIN ON EVERY ONE of the tour's invalid asks. No sign disagreement where the form also decides (3,352).
- The form's declines by cause (28,127): DEPTH 17,856 (`curve_pair_span_end_chord` 8,928, `curve_carrier_gap` 4,464, `curve_carrier_clear` 4,464); the form's own domain check failing on a QUOTIENT whose denominator's enclosure holds zero 9,568 (the winding 7,520, `curve_carrier_clear` 2,048); an `atan2` over its cut 703 (the winding). Valid but straddling: 3,565. None is cut by an opaque value, a hull or a frozen node on this drive.
- Under the first-order reading none declines, so on the tour no invalid margin is a domain that really fails over the box: all 35,044 are the value channel's dependency loss (a root or divisor whose VALUE enclosure reaches zero while its expression over the box does not).
- Cost: affine 0.93 ms an invalid ask; the form 185 ms (the pass took 50 minutes for that reason).
- Not checked by members: the invalid asks have no f64 member column in this pass; their end-to-end check is the member rebuilds below.

M22b.2 SWITCHED ON (A3 = affine answers undecided AND invalid asks; A1 = undecided only)
- Tour, first drive: 211 / 301 / 511 under A1 and A3, every leaf as today; certified 0.9526. Leaf time: today 387 to 420 s; A1 648 s; A3 485 s (both carry the observe overhead). Nothing moves because every split there is `assert_bound`'s crossing.
- Tilted cut (0.05 / 0.1 / 0.2 / 0.4): A3 certifies 1 / 1 / 1 / 0.9995 with NO parted leaf and answer-only off (A1 and the form part: 0 / 0 / 0.0625 / 0.1870 certified under A1); members 290 of 290; the certified set ends 1e-6 short of the real change at offset 0.399575 (sent separately).
- Corpus, 279 drives present in all runs: today certified 218.9625 (661 leaves) / flip 14.8149 / budget 38.0785, 440 s. Form: 218.9625 (571) / 14.8149 / 38.0785, 669 s. A1: 220.9644 (567) / 14.8149 / 36.0766, 670 s. A3: 221.2144 (887) / 14.9399 / 35.7016, 556 s.
- A3 against today, boxes replayed in both: 89 change class, 54 bisect → certified and 35 bisect → named flip; none the other way. Members under A3: 5,244 of 5,244 equal, 2,504 of them on 496 newly certified boxes. NO VERDICT TURNS; no unequal member.
- The flip volume grows 0.125 in one drive (`the_unresolved_budget_is_refused_mass_plus_tail`): a region today leaves at Budget is refused as a named flip (one turned decision), its certified 0.75 unchanged. Not rebuilt at f64; by the cut's precedent I expect it real, but it is unverified.
- Tests under A3: 32 fail. Three of the standing 30 now PASS (`the_two_parameter_drive_certifies_after_bisection_and_accounts_for_all_of_it`, `a_band_parameter_certifies_normally_and_prices_nothing`, `the_certification_width_is_no_longer_bounded_by_epsilon`); five new failures are pins, goldens and the determinism row (`two_drives_are_the_same_on_one_thread_or_many_and_with_the_table_or_without`, `the_margin_thin_accounting_is_goldened_bit_exact`, `m10_10_the_plate_needs_no_door`, `m10_9_the_rim_registrant_discharges_the_plates_endpoint_identity`, `the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot`). The determinism failure is the prototype's side table of values (see the interim note), and it stands as a defect of the prototype.
- "Everything" (affine, else the form, on undecided and invalid): the cut as A3; the tour not completed (43 s a leaf), stopped by hand. Dropped: its corpus pass.

THE TWO-PARAMETER PLATE (`m10_3`'s `the_two_parameter_drive_certifies_after_bisection_and_accounts_for_all_of_it`, box arm off)
- Re-taken today: THE INVALID MARGIN STANDS. 31 replays, certified 0; 30 replays refuse `VolumeUncomputable`: 21 on `props_chart_junction_closed` with an invalid margin (M12's 21), 9 on `props_meridian_on_surface` with a valid wide one ([0, 32.3]). The form reading does not change it (value ∩ form: the same 31 / 0).
- What makes it invalid: an `atan2` whose operand box is of rounding size and holds the origin, [−7.3e-17, 3.7e-17] (`m16::invalid_trace`: the deepest node that is no value while its children are, 33 of 33 asks): the junction's turn is taken between two directions whose difference is zero at every member.
- The expression's reading there: valid and deciding, by both. `props_chart_junction_closed` 33 of 33 read Zero by the form and by the affine reading; `props_chart_loop_whole` 12 of 12 Zero; `props_chart_loop_turns` 10 of 10 Positive. (The plate also has 60 invalid `side_at_infinity_denom` asks the FORM decides and the affine reading declines: its value-channel operands are infinite, `sqrt` of [0, ∞]; and 27 invalid windings of which affine decides 3 and declines 20 on an `atan2` truly over its cut.)
- With invalid margins read (A3): the plate certifies 0.125 of its box (2 leaves, members 14 of 14 equal), no junction refusal remains, and its test passes. What stops the rest: `positive_volume_exact` (15 replays), `props_meridian_on_surface` (9), `carrier_line_circle` (5).

NOT MEASURED: the corpus's invalid asks by cause (the observe pass ran on the tour and the plate only; at 185 ms a form read a corpus pass would not finish); A1/A3 timing free of the observe overhead; an f64 rebuild of the one new flip region.

REMAINING: M22d (the removal test on a copy of wall-roots) and M22e (a three-parameter box), about 2 h each, in that order unless you prefer otherwise; then the M22 report file. It is 22:50 here; I am continuing.

## 7. The slab flip rebuilt; lean timing, first round

*(as sent 2026-12-05 23:57 UTC)*

(probe lane) Two short items from your 22:46 note; the second is half in (round two of the timing is still running).

1. THE ONE UNVERIFIED FLIP IS REAL. `the_unresolved_budget_is_refused_mass_plus_tail` (a slab of depth 1 with σ = 0.5, box ±1.5 on the depth): members rebuilt at f64 against the witness's vector. Offsets −1.45, −1.3, −1.2, −1.13, −1.1, −1.01 (depth below zero): DIFFERENT, all six. Offsets −0.99, −0.9, −0.76, −0.5, 0, 1: EQUAL. The leaf A3 refuses as a named flip is [−1.5, −1.125] (`extrusion_normal_component` Positive → Negative), wholly inside the changed side; today leaves it at Budget. So "no verdict turned" has no unverified item left: every newly named flip in A1 / A3 (the cut's at 0.39988 to 0.39998, this one) is a real change, and every newly certified leaf's members equal the witness.

2. A1 / A3 LEAF TIME WITH THE OBSERVE OVERHEAD OFF (a lean path: no centred reading, no line per ask, no plain-form pre-build; the reading is still asked AFTER the ladder has climbed and failed, as the form's switch is). Tour, first drive, 1,023 leaves, same session, first round:
- today 385 s. A1 (affine answers undecided asks) 550 s, +43 %. A3 (also the invalid margins) 400 s, +4 %. Verdicts 211 / 301 / 511 in all three.
- With the reading asked BEFORE the point reading and the ladder (`BOXFINISH_M22_FIRST`): A1 557 s, A3 458 s. Not a gain as prototyped: the reading is then computed for every ask the value channel leaves, 1.9 million on this drive, of which the ladder answers 1.83 million as the zero form at about 60 µs each; the symbolic decisions fall 1,832,193 → 1,613,271, so the affine reading takes 219 thousand of them away from the ladder, but pays for the rest.
- Why A3 is cheaper than A1 (inferred from the counts, not traced): with invalid margins read, the side reader's casts answer at the first aim instead of setting aims aside, so fewer asks are made at all (numeric decisions 2.53 M under A1, 2.22 M under A3, against 2.54 M today).
Round two and the tilted cut's ms per leaf (answer-only on, for comparison with the second lane's 3 to 7 %) follow in a few minutes.

Also built, to run next: an interval member check that passes THROUGH Hull nodes (each of the 13 members read as an interval through the graph, a Hull reading the hull of its arms there) and that covers the INVALID asks as well, to close the 13,152-ask blind spot and the invalid asks' missing member column.

## 8. Lean timing, complete

*(as sent 2026-12-06 00:13 UTC)*

(probe lane) Lean timing, complete (observe overhead off; the reading asked after the ladder unless "first"). Measured, same session.

TOUR, first drive, 1,023 leaves, two rounds (leaf seconds); verdicts 211 / 301 / 511 in every run:
- today 385, 411. A1 (affine answers undecided asks) 550, 581: +41 to +43 %. A3 (also the invalid margins) 400, 427: +4 %. A1 asked first 557, 579; A3 asked first 458, 466 (+12 to +19 %): asking before the ladder does not pay as prototyped.
- Per drive, wall: about 105 s today, 150 s under A1, 110 s under A3 (4 threads).
- Asks a leaf reaching each reading: today 36.4 undecided and 34.3 invalid a leaf go unanswered; under A1 the reading is asked on about 36 a leaf and answers 29.5 of them; under A3 on about 70 a leaf.

TILTED CUT, four widths, answer-only ON (as the second lane's): today 252 leaves, 32.2 s, 128 ms a leaf, certified 3.75 of 4 (112 leaves). A1: 154 leaves, 30.6 s, 199 ms a leaf, certified 3.9995 (46), 4 named flips, members 230 of 230. A3: 154 leaves, 32.1 s, 208 ms a leaf, the same verdicts. So +55 to +63 % A LEAF on this document (its leaves are wider boxes and each asks more), for the same total time and 0.25 more of the box certified. That is far from the second lane's 3 to 7 % a leaf; the two are not the same quantity unless its leaves were the same boxes (mine are not: the reading changes which boxes are replayed).

RUNNING NOW, one chain, about 2 h 20 min: (a) the interval member check through Hull nodes on the undecided AND invalid asks (tour first drive, cut, corpus); (b) M22d on the earlier wall-roots tip b944273544 (the one I measured on 11-29; today's tip has main merged and would not take the probe), probes merged: once with PR 7724's repairs kept and once with two commits reverted, 14fcaf8701 (the nearest point's |w|² and the cone's w·â meeting their two readings) and 10306e28cb (the wall's slope and cross square reading the offset once), both reverting cleanly; kept: f47707e219 (a quadratic's roots, each arm on its own side of b) and 2428efa51d (|w|² held as distance and excess). If that is not the set you mean by "`meet_readings` override and read-once re-spellings, keeping the root clamp", say so and I re-cut it. Reading on = A3 (affine on undecided and invalid asks, lean); the form is not in the arm (43 s a leaf). Populations: tour first drive (today and A3), tilted cut, the 312 drives.

## 9. The interval member check, tour

*(as sent 2026-12-06 00:26 UTC)*

(probe lane) THE MEMBER CHECK'S BLIND SPOT IS CLOSED ON THE TOUR. New check (pushed at 8f9c3596a8, `BOXFINISH_M22_HULLCHECK`): each of the 13 members of the box (five on the diagonal, eight corners) is read as an INTERVAL through the ask's graph at that point, a `Hull` node reading the hull of its two arms there and a straddling selector both arms, and that interval must lie inside the affine reading's enclosure over the box. Tour, first drive, observe, measured:
- Undecided asks: 37,382 checked (24,230 with no Hull on the path, 13,152 through a Hull): 0 members outside, 0 members unreadable. The 13,152 that had no member column before are now covered: 170,976 member readings, all inside.
- INVALID asks (which had no member check at all): 35,048 checked, every member readable at its point and inside the affine enclosure: 0 outside. (All 35,048 decide, as before.)
So on the tour's first drive there is no ask, undecided or invalid, where a sampled member's reading leaves the first-order enclosure. The same check is running on the tilted cut and the corpus now; then M22d's two arms.

## 10. The member check on cut and corpus; the corpus re-taken

*(as sent 2026-12-06 00:47 UTC)*

(probe lane) The interval member check on the tilted cut and the corpus, and the corpus re-taken with the memo fix (observe, affine only; the form was not computed in this pass). Measured.

MEMBER CHECK (each of 13 members read as an interval through the graph at its point, Hulls included, against the affine enclosure over the box):
- Tilted cut: 708 undecided asks, 0 members outside, 0 unreadable. 9 invalid asks (5 decide): 0 outside, 26 member readings unreadable at their point.
- Corpus (312 drives, every test included this time): 34,091 undecided asks, of them 8,828 through a Hull: 0 MEMBERS OUTSIDE on any; 11,193 of 443 thousand member readings unreadable at their point (an opaque or free node with no value there, or a domain at the point), all on asks with no Hull. 10,226 invalid asks: 0 members outside, 3,471 readings unreadable.
- With the tour (72,430 asks, 0 outside, 0 unreadable): across the three populations no sampled member's reading leaves the first-order enclosure, on undecided or invalid asks, through Hulls or not. The residue of the blind spot is the unreadable member readings above (3 % on the corpus), where a point reading does not exist to compare.

CORPUS RE-TAKEN WITH THE MEMO KEYED TO THE BOX: the 649 asks of `the_slabs_drives_contradict_nothing_leaf_by_leaf` are back in and clean. 34,091 undecided asks: affine decides 26,936, straddles 6,296, declines 859; 0 sign disagreements with the centred reading; 0 empty intersections with the value channel (were 144). So the earlier 24 disagreements and 144 empties were the stale memo, as inferred. The 859 declines (`period_near_mark` through an opaque node) remain: recording values at the leaf constructor did not reach them, so those opaque nodes are minted by another path; still a gap of the prototype.

CORPUS, INVALID MARGINS UNDER THE FIRST-ORDER READING (this was "not measured" in M22b): 10,226 invalid asks; 9,942 decide (97.2 %); 17 valid but straddling; 267 decline: 188 `side_at_infinity_denom` (the value-channel operands are infinite, the plate's kind, which the form decides and affine does not) and 79 `side_at_infinity_winding` on an `atan2` truly over its cut. By predicate: `curve_carrier_clear` 4,608 of 4,608, `curve_pair_span_end_chord` 3,072 of 3,072, `curve_carrier_gap` 1,535 of 1,535, the winding 617 of 713, the three `props_chart_*` rows 110 of 110, `side_at_infinity_denom` 0 of 188.

Running: M22d (wall-roots with the repairs kept, building now; then with the two reverted). After it, M26's remaining parts.

## 11. M22d: wall-roots, repairs kept against reverted

*(as sent 2026-12-06 02:11 UTC)*

M22d — wall-roots (b944273544) + probe tree, repairs kept vs 10306e28cb and 14fcaf8701 reverted. All MEASURED, same session, same binaries per arm.

Premise notes first:
- 2428efa51d is NOT reverted in either arm: it does not revert cleanly (conflict in line_quadric.rs) and by its own comment it is there for the box's sake. Left in; no third arm.
- "312 drives": 281 drives are common to the runs (the rest belong to the tests that fail under the probe environment in every run); the comparison is over those 281.
- The answering arm is A3 (BOXFINISH_M17=1 BOXFINISH_M16_VALUES=1 BOXFINISH_M22_ON=1 BOXFINISH_M22B_ON=1).

Result: UNCHANGED in every class. Under the affine reading the two repairs buy nothing on these populations.

| population | kept | reverted |
|---|---|---|

|---|---|---|

| tour drive 1, today (no reading) | 211 cert / 301 refused / 511 splits, leaf 562 s | 211 / 301 / 511, leaf 556 s |
|---|---|---|
| tour drive 1, A3 | 211 / 301 / 511, leaf 450 s | 211 / 301 / 511, leaf 428 s |
| tilted cut, A3 (halves 0.0125, 0.025, 0.05, 0.1) | 1 / 1 / 1 / 0.9995 certified; parted 0; members 290 equal, 0 differ | identical, leaf widths identical |
| corpus A3, 281 drives, 32,900 leaves | Certified 913, 222.3394; Flip 326, 14.9399; Budget 15,437, 36.5766; sliver 489, 4.3941; leaf 539 s | identical in every count and volume; leaf 527 s |
| corpus member replays | 5,244 equal, 0 differ | 5,244 equal, 0 differ |
| corpus tests | 3,744 pass, 32 fail | 3,744 pass, the same 32 fail |

- Tour decision counters agree except the no-reading arm's numeric count (2,495,468 kept vs 2,499,332 reverted, +3,864 asks, no verdict changed); under A3 they are equal (2,202,598).
- Also unchanged WITHOUT the reading on the tour's first drive (211/301/511 both). Not run without the reading: cut and corpus on the reverted arm, so "the repairs can go" is measured under A3 everywhere and under today's reading on the tour only.
- No loss, so no select atom or iteration to name.
- Leaf times are single runs; the 1–5% differences are inside the same-session pair spread seen before (inferred, no repeat taken).

Next: M26 (patch, build, one observe pass; build about 15 min, pass about 35 min), plain split first, then additions 5 and 3.

