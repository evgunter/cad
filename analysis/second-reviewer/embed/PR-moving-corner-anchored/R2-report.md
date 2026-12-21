MOVING-CORNER-2 REVIEW
PR 9706 `embed/moving-corner-anchored` @ 29f5b00cba (diff vs 770cfd773d). Probe branch: `embed/moving-corner-2-review-fea8ec` @ fa8cecc740 (env-switched mutants + 4 probe rows; not for merge).

VERDICT: APPROVE-WITH-FIXES. No MAJOR. The composed read, the kinds and the per-member frame read hold under every probe and every mutant I ran. The fixes are the sliver's stated bound (it undercounts), a module-doc sentence the sliver contradicts, and one test gap: the end pin's end selection is unpinned, and a mutant of it survives.

## MAJOR
None.

## MINOR
M1 [doc/claim, BY-INSPECTION]: claim 6, the sliver's bound is stated as "two residuals, each decided at the band" (injective.rs:273, the work row's new section, the log entry at 00:15Z). The code's own comment says otherwise (injective.rs:8887-8888): where the corner is spelled from e2's end, rim 1 misses its edge by r = |a1 − a2| ≤ pin1 + pin2, which is itself two residuals. With ψ(c) ≤ check 5 of e2, the worst point is past the separator by held2 + pin1 + pin2: three residuals decided at the band, up to ~3·band.zero. Spelled at the stored vertex it is two (r = one pin per rim), and spelled at e1 as on main r is not bounded by tier 3 at all. The form |ψ(c)| + r and s = (|ψ(c)| + r)/sin α are derived correctly: a wedge point at s along the rim sits at ≥ −|ψ(c)| + s·sin α − r(1 − s/L), so no point goes deeper than |ψ(c)| + r. Only the count in words is wrong.
M2 [doc/claim]: claim 6, injective.rs:253, the paragraph just before the new sliver paragraph, still says "Two faces may then meet unread only within a slab no deeper than ε off the separator". The next paragraph concedes up to |ψ(c)| + r, so the module doc now contradicts itself. The sliver is also absent from DESIGN, whose principle reads "bounded as one distance and decided within ε" (see N4).
M3 [test gap, DEMONSTRATED]: `Facts::pin` (injective.rs:1095) chooses pins[0] or pins[1] by which end is the vertex. Mutant `pin_swap` (take the other end's pin) SURVIVES all 14 unit rows, the two presentation rows and my 4 probes. No row reaches the composed read through `Facts::of` → `two_edges` → `planes_through`. The composed and kinds rows hand-build `Origin`, and the reached row shares an edge, so it goes through `Parts::Anchor`. No row holds a real `Identity` record or a real `Certificate::ends` record: the floor's pins are `Recorded::stated`. In my runs, no topo body reached the composed read either (see "what I executed"). A swapped pin is a silent undercount at Interval, so this is the row's own subject.
M4 [filing]: the open P1 row `a-round-hole-over-a-document-box-spends-the-pair-budget-on-the-departure-at-its-notch-corners` names asks 11, 13, 17 and 19. The PR measures asks 11 and 17 `Embedded`, but the row is not edited, and 13 and 19 are stated nowhere. The work edit that does exist (the sliver row) says what was measured and repeats M1's "two residuals".

## NOTE
N1 [contract]: claim 8, "no f64 verdict moves", rests on the round-hole asks only. The new one-fact read `At(v)==At(v)` has no gate on record kind, and the spelling now moves to e2's end or the stored vertex. Both act on f64 bodies too. Composed reads cannot sign at f64: every record there is `Band`, so the sum is 2·zero. My run: six f64 body rows plus four Interval body rows, with the read on vs `anchor_off`. Pass/fail was identical, and the anchor read decided zero corners at body level. So the claim holds where measured; as worded it is broader than the evidence.
N2 [code]: at a point scalar, check 5 decides the distance less its rounding (`charged_distance`), and end pins are rounded readings, yet `Band` counts exactly band.zero. Band + Identity sums to exactly zero and signs, because `is_zero` is inclusive, while the true residual can exceed band.zero by that rounding. This is the same concession as the one-fact read. `DecidedBy::Band`'s doc ("all it shows is that the residual is within the band") overstates it.
N3 [contract]: claim 5 holds by type. `Dual::Carries = Uncertified`, `Certifies` is sealed, and `Recorded::of`, `end_residual`, `incidence_recorded_at`, `line_recorded` and `point_recorded` are all bounded on `Certifies`. Two loose ends: `Recorded::crossed<U>` (recorded.rs:92) takes any U, and `Recorded::of` is pub and never checks `decided.sign == Zero`.
N4 [doc]: claim 10. The DESIGN sentence matches the code (shared spelling, e1 fallback, parts, composed sum and its counting) and stays a means under the unchanged principle. The sliver, which this unit states and ruled "listed", is a crossing that is not "decided within ε". It predates the unit and is carried by the open row; I record it for Ev visibility, not as a defect in this sentence.

## Claims
1 HELD. Identity comes only from the symbolic discharge (sym.rs:5853 `as_proven`; `jointly` gives Proven only when both inputs are). Value counts the whole |enclosure| through Interval abs and an outward add. Band counts band.zero, and the band passes unchanged through `reattach` → `run_checks` → `end_residual`, and through `edge_on_plane` and `vertex_on_plane`. Subject to N2's rounding at a point scalar.
2 HELD. ψ(c) = n·(p−q) + n·(a−p) + n·(Q(a)−a) + n·(P−Q)(a) telescopes to c − q. The pin is |carrier(t_end) − stored vertex|, the same point as `edge_endpoints` and as q in `planes_through` ([], []). The sum is an outward Interval add, and two Band passes give 2·zero, which refuses. The value read runs first (`||` at sign_on ≈20543). A value read that says "not zero" and one that is undecided both come back `false`, so the composed read can run after a decisive "not zero". Both reads are sound enclosures at Interval, so it cannot then sign.
3 HELD. The frame is read per member, and an enclosure scalar's rounding is exactly zero. `.ok()?` turns a refusal into `None`, never a sign. The refusal itself is unreachable (S5).
4 HELD. The `unpinned` mutant reds `a_cell_holding_a_thin_faces_end_presents_it` and `a_straight_corner_sharing_one_edge_is_parted_in_every_pose`. Pins are keyed per EdgeKey, so a foreign pin cannot be read. `pinned` reads presence only (the 1 mm floor fixture opens the shared spelling with 1 mm pins), and that is sound only because tier 3 stores a pin only after check 2 passes it. Pin selection is a gap (M3).
5 HELD (N3).
6 PARTLY FALSIFIED (M1, M2). The bound's form is right, the residual count is not, and the sliver is not stated everywhere it applies.
7 HELD. Probes (they are in the rows file on the probe branch):
 - a family raised [0, 3ε] off the plane: real check 5 refuses it; not signed under the vertex plane or the edge's plane;
 - real check 5 Value [0, 0.9ε] (charge hi 9.0e-10) beside a pin of 0.3ε: refused; beside 0.05ε: signed;
 - a Band pin beside that near-band Value, and beside a Band: refused;
 - the vertex plane's q off the edge end by d, recorded honestly: d = 0.9ε signs, d = 1.2ε refuses.
 A frame that is not a rotation cannot be built at Interval. No `embedded` body reached the composed read.
8 HELD where measured (N1).
9 Mutants, all env-switched via REVIEW_MUTANT on one build. Set = 14 unit rows + 2 presentation rows + 4 probes:
 Author's (all reproduce):
 - band0: kinds row, probe 7b;
 - identity_value: kinds row;
 - composed_off: composed row, kinds row, 2 probes;
 - frame_family (part 1's G read): turning-frame row, short-normal row;
 - e1_always: naming row, reached row.
 Mine:
 - value_mid (Value counted at its middle): kinds row, probe 7a';
 - band_esc (Band counted at band.escalate): kinds row;
 - identity_any (Identity taken on any pass): check_five row, 2 probes;
 - unpinned (shared spelling opened without pins): thin-face row, straight-corner row;
 - sum_lo (sum folded inward): kinds row, 2 probes;
 - sum_nearest (sum folded in f64 round-to-nearest): SURVIVES. A one-ulp difference no fixture can separate; equivalent at row resolution.
 - pin_swap: SURVIVES (M3).
 - Dual mutant not built. By type, no dual can hold a record (N3).
10 HELD (N4).
11 Each unit row runs in under 0.02 s (16/16 pass). I did not time every row in the edited files (injective.rs holds ~4,700 lib rows). Filings: M4.

## Style
Exercised Q1, Q2, Q3 (mutants), Q4, Q5, Q6, Q7, and Q8 partly. I read every diff hunk in full, injective.rs module doc lines 1–300, sign_on, planes_through around 23380–23440 and anchored: ~1,700 of 73k lines, not the whole file.
S1 rest_facts.rs:651. keep_once's doc line now sits above keep_first, so keep_first's doc opens with a sentence about keep_once, and keep_once has no doc at all. — sure
S2 pcurve_cache.rs:15449, 15873, 15910 (Q1). `incidence_recorded_at`, `line_recorded` and `point_recorded` re-spell `incidence_at`'s decide-and-match, `incident_as`'s line arm (spline gate, `anchored` move, span shift, unwrap) and `point_incident`. Their docs promise "the same read and the same verdict", and nothing enforces it. At every certifying scalar the record path skips `incident_as`'s `place.shown` short-circuit and the `skip-incidence` mutant site (mutants.rs:224). One read now has two spellings. — likely
S3 pcurve_cache.rs:13014, 13067; validate.rs `end_pins`. A new hand pattern: a `ran: &mut bool` flag tells whether the certify half ran, and the derive read is called a second time when it did not. It is written twice, plus a third CertifyHalf bridge. Look for a shared "certify else derive" helper. — likely
S4 "check 3" names two different checks: tier 3's vertex-on-plane check, and the certificate's end pinning, which runs inside tier 3's check 2. Docs alternate between them: certify.rs:2440 "Check 3's two end pins", Origin's doc "its certificate's check 3", DESIGN "check 3 for the vertex", the brief "check 2". — sure
S5 injective.rs:20677. `AnchorRefused` has one variant and no reachable trigger, and sign_on's `.ok()?` collapses it into the same `None` as "not signed". The "refused rather than read by value" distinction it exists for is invisible to every caller and to every row. — likely
S6 injective.rs:20643. The composed arm matches `(At(_), Through(_))` with wildcards. Soundness needs the At vertex to be the pin's vertex, which holds only because `planes_through` lists just v and sign_on demands that the Zero::Point vertex be listed. Nothing at the site checks it. — likely
S7 recorded.rs:47. `Recorded::of` is pub, pairs any value with any `Decided` and does not check that the sign is Zero. "Built only from a Certifies scalar's decision" is a convention here, not a type. — likely
S8 The DL5.3 argument is restated in prose at six sites: recorded.rs module doc, Certificate.ends, read_edge_incidence_held, incidence_recorded_at, `Incident`, HeldResidual. Q2: one rule, many sentences. — unsure
S9 The rows file header (corner_on_its_edge_rows.rs:1-3) and `a_corner_piece_names_the_edge_its_origin_is_the_end_of` still speak of "the line edge its separator was built through, read in three parts". The file now covers the vertex anchor, the composed sum and the four-part decomposition. Q5. — likely
S10 injective.rs:82. "Drops points ... within the band, in metres, of a corner's other edge": with the new spelling r can be 2·band.zero. — unsure
S11 Quadrant arm: when the other rim is near π/2, the sliver past it can fall outside the quadrant [0,x]×[0,y]. Such face points are dropped rather than read past a separator, and the sliver paragraph speaks only of crossing. — unsure
S12 Tier3Facts: `end_pins` uses `insert` (last write wins) while `on_plane` and `vertices_on_plane` use keep_first (first wins). Two policies in one struct. — unsure
S13 certify.rs:2440. `ends` is kept out of `Debug` because "the replay pins read" its bytes. That is output stability choosing *how* to print, which is permitted; noted only. — unsure

## Spec deviations
Reported by the author:
- the e1 fallback where pins are missing (an improvement, found by probes);
- the composed read built as fallback item 3, justified by the measurement that the notch and slot stay at Budget without it;
- the frame refusal unreachable.
Not reported:
- no row reaches the composed read through the presentation (M3);
- the round-hole row is not edited (M4).

## Rubric
- Idiom and structure: 3. Clean `Parts` and `Origin` types, but S2 and S3 add parallel spellings and S5 adds a dead variant.
- Test quality: 3. Every author mutant goes red as listed; pin selection and real record kinds are unpinned (M3).
- Doc and comment honesty: 3. The derivations at the site are careful and checkable, but the sliver count is wrong (M1) and the module doc contradicts itself (M2).

## What I executed vs read
Executed:
- gate-profile build of topo and geom-brep libs (14.5 min) and of editor-core's `all` (17.8 min);
- the 14 unit rows and the 2 presentation rows;
- 4 sign_on probes;
- 12 mutants;
- f64 and Interval body rows with the anchor read on/off and logged: tongue at_f64 (3 rows), revolved notch at_f64 embedded, narrow faces, slit ring by bracket, and their Interval twins. Zero body-level anchor decisions; pass/fail unchanged;
- injective:: fast rows with the anchor logged: 23 decisions, all from fixtures;
- editor-core `a_flip_on_a_body_with_a_round_hole_is_refused_named`: passes, zero anchor events. The row does not run the gate's ask that the author's harness logged, so the body-level composed read and the "both kinds Identity" claim are NOT reproduced by me.
Read only: claims 1, 3 and 5, DL5.3 and DESIGN. I did not time every row in the edited files, and I did not resolve or verify the PR's hosted runs.
Wall clock: ~70 min (00:35–01:45Z).
