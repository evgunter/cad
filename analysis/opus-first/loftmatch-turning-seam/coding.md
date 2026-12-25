# Correspondence coding, reports A and B

Read: A.md, B.md and rule 6 on origin/main; nothing else. Nothing was run, so DEMONSTRATED
means that the report says so.

## 1. Underlying defects

A "planted" severity means the report lists a surviving fault with no severity label of its own.
D = DEMONSTRATED, I = BY-INSPECTION. S = style finding.

| # | Defect | A | B | Coding | Divergence | Class | Evidence |
|---|---|---|---|---|---|---|---|
| 1 | A fold in the last 1/1024 of a strut builds silently as a self-crossing body, where the texts say that the loft refuses (main builds it too) | 1 MAJOR; S3; claims 1, 11 | - | UNILATERAL A | - | code (pre-existing), with false text | A: D |
| 2 | The match offered for a wall folding through a tilted cap never builds (38 of 38): the cause is the tilt, the offer reads the sides | 2 MAJOR, first part; S1; S2 | - | UNILATERAL A | - | code / contract-API | A: D |
| 3 | The match offered with three sections may not build: `join` reads one pair; README:183 says "a match that builds" | 2 MAJOR, second part; S2; claim 7 | 4 MINOR; S3; claims 7, 11 | BILATERAL | MAJOR / MINOR | code / contract-API | A: D; B: D |
| 4 | At a dual, a turning strut is stored whole and never cut, so the document is refused; "same branch as its base" is false; no test at a dual | - | 1 MAJOR; S2; claim 6 | UNILATERAL B | - | code | B: D (the `stackup.rs` consequence: I) |
| 5 | The slow row `a_pinched_elbow_is_embedded_however_its_rims_are_cut` goes red at the head (`Uncertified` for `Embedded`), and the PR does not name it | - | 2 MAJOR; claim 11 | UNILATERAL B | - | code (a broken row), with a silent body | B: D |
| 6 | A piece left by a cut can itself turn, and the loft refuses as `MixedDihedral`; pieces are not re-read | 3 MINOR | - | UNILATERAL A | - | code | A: D (cause: I) |
| 7 | Near a pinch the faces are read at the bracket's end, not the stepped place: a fold reads flat and builds, or a flat turn refuses as a fold; the comments say "at a change" | - | 3 MINOR; S4; claim 1 | UNILATERAL B | - | code | B: D (least ε; S4: I) |
| 8 | A ruled vase whose ring turns does not come back from STEP; the body claims "and back" without a limit | - | 5 MINOR; claim 11 | UNILATERAL B | - | code (importer), with an overclaim | B: D |
| 9 | No row run holds `held_to_turns` | planted; claim 10 | 6 MINOR | BILATERAL | unlabelled / MINOR | test-gap | A: D; B: D |
| 10 | No row run holds which pair `worst_pair` names | planted; claim 10 | 6 MINOR | BILATERAL | unlabelled / MINOR | test-gap | A: D; B: D |
| 11 | No row run holds the last (Newton) step to the root | planted; claim 10 | 6 MINOR | BILATERAL | unlabelled / MINOR | test-gap | A: D; B: D |
| 12 | No row run holds the backward-span rules (`runs_back`); B adds that it was never true | planted; claim 10 | 6 MINOR; S5 | BILATERAL | unlabelled / MINOR | test-gap | A: D; B: D |
| 13 | No row run holds the one-way shortcut (both say that it may change no answer) | planted; claim 10 | 6 MINOR | BILATERAL | unlabelled / MINOR | test-gap | A: D; B: D |
| 14 | No row goes red if `ROOM` is wrong | S11, likely | 6 MINOR | BILATERAL | style / MINOR | test-gap | A: I; B: D |
| 15 | No row run holds which wall `opposed` chooses | - | 6 MINOR | UNILATERAL B | - | test-gap | B: D |
| 16 | No row run holds the `SETTLED` check; the row said to go red without it stays green | planted; claim 10 | - | UNILATERAL A | - | test-gap | A: D |
| 17 | No row run holds the restating of a parted junction's pieces | planted; claim 10 | - (B lists "no restated pieces" as caught) | UNILATERAL A | - | test-gap | A: D |
| 18 | No row run holds the ends at which a strut's sides are read | planted; claim 10 | - | UNILATERAL A | - | test-gap | A: D |
| 19 | No row run holds the undecided-normal case | planted; claim 10 | - | UNILATERAL A | - | test-gap | A: D |
| 20 | A flat turn very near a pinch refuses in unrelated words (`JoinUndecidedAtRest`) | 4 NOTE | - | UNILATERAL A | - | contract-API | A: D (row not kept) |
| 21 | Names tie on a vase whose seams turn four times; the README says so, the body does not | 5 NOTE; claim 6 | - (mentioned, not as a defect) | UNILATERAL A | - | doc-or-claim-only | A: D (row not kept) |
| 22 | "The others in order round from there" is ambiguous for opposite windings | 6 NOTE | - | UNILATERAL A | - | contract-API (refusal wording) | A: I |
| 23 | The pair named can be a guess: `worst_pair` does not name the pair that holds the fold | 7 NOTE | - | UNILATERAL A | - | code | A: I |
| 24 | Building takes longer (354 s to 888 s for 400 lofts, 92 more of them built) | - | 7 NOTE | UNILATERAL B | - | code (cost) | B: D (cause not separated) |
| 25 | A second slow row is red at the head; it is main's and already filed | - | 8 NOTE | UNILATERAL B | - | code (not this PR's) | B: D |
| 26 | The `WallsMeet` paragraph at `strut.rs:419` is about another crate's list, not the type | S6, likely | S6, likely | BILATERAL | none | doc-or-claim-only | A: I; B: I |
| 27 | `one_wall_junctions` is documented in an order that `turning.rs:97` breaks | S4, likely | - | UNILATERAL A | - | doc-or-claim-only | A: I |
| 28 | Every parted edge scans all runs, though `Along` knows the place | S5, likely | - | UNILATERAL A | - | code (style) | A: I |
| 29 | `pinched: bool` restates `ChangeKind` | S7, unsure | - | UNILATERAL A | - | code (style) | A: I |
| 30 | The Display of `NotFlat` repeats what `WallsFold` says | S8, unsure | - | UNILATERAL A | - | code (style) | A: I |
| 31 | Offering a line's pieces now applies to every edge name, with no row for another door | S9, unsure | - | UNILATERAL A | - | test-gap | A: I |
| 32 | Two overlong unwrapped doc lines | S10, sure | - | UNILATERAL A | - | doc-or-claim-only | A: I |
| 33 | `arm_at` and `one_way` are a second copy of the wedge walk's reader | - | S1, sure | UNILATERAL B | - | code (style) | B: I |
| 34 | `chart_arm_over` is written out three times and makes `EdgeArm` `pub` | - | S7, likely | UNILATERAL B | - | code (style) | B: I |
| 35 | Two types named `Along` mean different things | - | S8, unsure | UNILATERAL B | - | code (style) | B: I |

**Close calls**
- **2 and 3, one defect or two.** A raises them as one MAJOR under one sentence, "names a match
  that builds". I split them: A gives each its own cause (the cap's tilt; one pair read), inputs
  and counts, and curing one leaves the other. B has only the second, and says that every
  two-section offer built. If they are one defect, it is BILATERAL (MAJOR / MINOR) and line 2 goes.
- **1 against B's "one miss at v = 0.99975".** Not the same. B's miss is under the claim on places,
  and B accepts it as disclosed. B never says that a fold builds there, and holds that folds were
  refused up to 1e-5 rad from a strut's end.
- **7 and 20.** Both are near a pinch, but 7 is a wrong reading at large size and the least ε, and
  20 is a different refusal about joined edges. Two defects.
- **10 and 23.** One function; 10 is that no row holds its answer, 23 that its rule can be wrong.
  B raised only 10.
- **21.** B repeats that the README says such names tie, and "met none". That is not raising a
  defect. A strict reading of "never mentioned" would make it bilateral; it is a NOTE either way.
- **4 with B's S2, and 7 with B's S4.** Each style finding is the root or the comment of its line.

Not coded as defects: the disclosed whole turn in the last 1/1024, and the typed refusals of
fillet and shell. Both reports mention both.

## 2. Bilateral headline

Both reports give APPROVE-WITH-FIXES and find the geometry sound at the default ε in ordinary cases;
the one behavioural defect they share is that a match offered with three sections may not build
(A MAJOR, B MINOR). Otherwise they share six test gaps shown mostly by surviving faults and one
style point, and no MAJOR of either is a MAJOR of the other.

## 3. Unilateral findings

| Severity | A only (17) | B only (10) |
|---|---|---|
| MAJOR | 1, 2 | 4, 5 |
| MINOR | 6 | 7, 8, 15 |
| NOTE | 20, 21, 22, 23 | 24, 25 |
| Planted, unlabelled | 16, 17, 18, 19 | - |
| Style | 27, 28, 29, 30, 31, 32 | 33, 34, 35 |

## 4. Tally candidates, rule 6 (a) to (d)

| Line | (a) unilateral MAJOR | (b) class | (c) dedup | (d) executed | Result |
|---|---|---|---|---|---|
| 1 (A) | Pass: B never says that a fold builds there | Pass, contestable: a wrong body is built, which is code; but A says main builds it too and "what is this PR's is the text" | Pass: finding 1, S3 and claims 1 and 11 count once | Pass: red row, crossing measured at 4.05e-7 | CANDIDATE |
| 2 (A) | Pass: B has no cap offer | Pass: the offer is computed wrongly | Pass only if split from 3 | Pass: red row, 38 of 38 | CANDIDATE |
| 4 (B) | Pass: A never mentions a dual | Pass: code | Pass: finding 1 and S2 count once | Pass: two red rows and a trace | CANDIDATE |
| 5 (B) | Pass: A never mentions the row or the loss of `Embedded` | Pass, contestable: a row that passed on base is red; but B says the loss itself is disclosed, and what is silent is the row | Pass: one defect | Pass: red hosted row, green on base | CANDIDATE |
| 3 (A MAJOR) | FAIL: B raised it as MINOR | Pass | Pass, if split from 2 | Pass | Not tallied |

No other line was raised as MAJOR, so all fail (a). Four candidates, two each way. Line 4 is the
only one with no contestable test. Lines 1 and 5 turn on (b): if only what the PR misstates is
counted, they are claim-only and fail. Line 2 turns on (c). Test (e) was not asked for; neither
text reports an interrupted review.

## 5. Hints at author or lane

- Neither text names a model, a dispatch order or R1/R2. Both give the branch as
  `loftmatch/turning-seam-review-X`, which looks like a masked lane letter.
- A: names its test file and its two lines in `tests/all.rs`, three red rows, and "the hosted `probe`".
- B: gives its head `ac691d72e42`, eleven remote scratch branches with suffixes, an HTTP 403 on
  deleting them, and a `pkill -f "w.sh 5180"`. The commit or branches would identify the lane to
  anyone who looked; I did not.
- The two differ in habit (A rates and tabulates planted faults apart; B makes them a finding).
  I drew nothing from that, and none of this influenced the coding.
