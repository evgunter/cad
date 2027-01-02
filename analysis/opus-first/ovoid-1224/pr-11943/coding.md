# Blind coding: reports A and B on PR 11943

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run. A's findings are
A-m1 to A-m5 (MINOR) and A-n1 to A-n6 (NOTE). B's are B-M1 to B-M3 (MAJOR), B-m1 to B-m8 (MINOR) and B-n1 to B-n7 (NOTE).
Style items keep their reports' numbers (A-S1 to A-S10, B-S1 to B-S32).

## 1. Correspondence

### Report A (APPROVE-WITH-FIXES)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| m1 | MINOR | no row holds the figures that `profile` states (`Landed::ARC`, `LINE`) | test-gap | yes (mutants) | BILATERAL | B-M3 **MAJOR** |
| m2 | MINOR | two row docs promise a red that does not come: the certificate not summed, and `held_still` | test-gap | yes (mutants) | BILATERAL (part) | B-m4 MINOR, third bullet (`held_still`); its first half is m1 again, B-M3 |
| m3 | MINOR | the fuzz's `built` states figures for arcs that their checks refused | test-gap | yes | BILATERAL (part) | B-S7 (style, no severity) |
| m4 | MINOR | the body's ellipse table holds for constructed loops alone; through a table there is no gain | claim | yes | UNILATERAL | B's claims 6 and 11 report a gain and name no door (section 4) |
| m5 | MINOR | the census loses answers at its door where two parts of one edge share a cut | code | yes, at the door; no body found | BILATERAL | B-M2 **MAJOR** |
| n1 | NOTE | "no outline lost" leaves out a turned rectangle and a turned L, which are lost at some sizes | claim | yes | UNILATERAL | B's claim 6 says the contrary (section 4) |
| n2 | NOTE | the answer depends on order and direction, between clear and undecided | code | yes | BILATERAL | B-m6 **MINOR** |
| n3 | NOTE | `direction_of` swallows an undecided axis | code | no (by inspection) | BILATERAL | B-m8 **MINOR** |
| n4 | NOTE | a closed tracker row names what the PR removed | doc | no (by inspection) | BILATERAL | B-S22 (style, no severity) |
| n5 | NOTE | `SketchSpan::arc` has no production caller left | contract-API | no (by inspection) | BILATERAL | B-S13 (style, no severity) |
| n6 | NOTE | the ellipse rows are thin: one clear over a wide box | test-gap | yes | BILATERAL (part) | B-m2 **MINOR** |

### Report B (NOT-MERGEABLE-AS-IS)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | MAJOR | clippy is red on `f64::hypot` in `held_still`, and the body says clippy is clean | code (the body's sentence: claim) | yes (`cargo clippy` exits 101) | **UNILATERAL** | A did not run clippy, and says so |
| M2 | MAJOR | a shared end that nobody joined loses its bound at the census door | code | yes at the door; by inspection in `topo` | BILATERAL | A-m5 **MINOR** |
| M3 | MAJOR | no test holds the figures that `profile` states | test-gap | yes (mutants) | BILATERAL | A-m1 **MINOR** |
| m1 | MINOR | the line-and-circle fuzz row is red for some seeds, on its premise | test-gap | yes (one seed of ten) | UNILATERAL | A's two seeds passed |
| m2 | MINOR | the ellipse row has no premise | test-gap | no (by inspection) | BILATERAL (part) | A-n6 **NOTE** |
| m3 | MINOR | `roots_at` with any root for both survives; the row named for point 3 does not read `roots_at` | test-gap | yes (mutants) | UNILATERAL | A says the contrary of the first half (section 4) |
| m4 | MINOR | more mutants survive: `reversed`, `part`, `held_still`; two more live in `geom-brep`'s own rows | test-gap | yes (mutants) | BILATERAL (part) | A-m2 MINOR, same severity, on `held_still` |
| m5 | MINOR | the row of point 1 states a false figure in its sound case too | test-gap | no (by inspection) | UNILATERAL | |
| m6 | MINOR | which is named first, or reversed, decides the answer | code | yes | BILATERAL | A-n2 **NOTE** |
| m7 | MINOR | the design page does not carry `landing_within` or `OwnEnd`, and keeps an old *Not yet* | doc | no (by inspection) | UNILATERAL | |
| m8 | MINOR | `direction_of` takes an unread axis for no axis | code | no (by inspection) | BILATERAL | A-n3 **NOTE** |
| n1 | NOTE | some 30 clears hide a lobe 1.0 to 1.28 zeros deep | code | yes | UNILATERAL | A's "deepest lobe" is 0.97 (section 4) |
| n2 | NOTE | clears with a crossing "in the zero", up to 2.4e6 zeros from the vertex | code | yes | UNILATERAL | |
| n3 | NOTE | the body's tables cannot be taken again from the tree | claim | no (by inspection) | UNILATERAL | |
| n4 | NOTE | the stated times are short, and the filed row leaves out a line beside an ellipse arc | claim | yes | UNILATERAL | |
| n5 | NOTE | `Interval` and `Sym<Interval>` do not answer alike over one box | code | yes | UNILATERAL | |
| n6 | NOTE | `Landed::constructed` states `[1, 2]` on the type and on nothing of the arc | code | no (by inspection) | UNILATERAL | |
| n7 | NOTE | `held_still`'s unit is not a unit to the last place; no pad is owed | code | no (by inspection) | UNILATERAL | |

### Style (none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| S1 a figure stated in one crate and tested in another | BILATERAL | B-S3, B-M3; its own m1 again |
| S2 "Red where" clauses that were not run | UNILATERAL | its own m2 again |
| S3 a fallback that hides a refusal in a test | BILATERAL | B-S7; its own m3 again |
| S4 the rule about shared ends leaves out cuts | BILATERAL | B-S2, B-M2 (section 4, item 2) |
| S5 `landing_within([u8; 2])` has no names | BILATERAL | B-S24 |
| S6 `Landed` and `OwnEnd` are two names for one idea | BILATERAL (part) | B-S3, which counts four spellings |
| S7 `SketchSpan::arc` is a constructor for tests | BILATERAL | B-S13; its own n5 again |
| S8 a closed row's premises are overturned | BILATERAL | B-S22; its own n4 again |
| S9 the disclosed gaps have no tracker row | UNILATERAL | |
| S10 each new mechanism pinned by one plain row | BILATERAL (part) | B-m4, fourth bullet; near B-m3 (section 7) |

| B style | coding | counterpart |
|---|---|---|
| S1 `held_still` by the platform's `hypot` | UNILATERAL | its own M1 again |
| S2 the door's paragraph, and the caller not swept | BILATERAL | A-S4, A-m5; its own M2 again |
| S3 one fact, four spellings, five homes | BILATERAL (part) | A-S1, A-S6; its own M3 in part |
| S4 the sound case is as false as the unsound | UNILATERAL | its own m5 again |
| S5 a premise that the seed can fail | UNILATERAL | its own m1 again |
| S6 the ellipse row drops its counts | BILATERAL (part) | A-n6; its own m2 again |
| S7 `built` falls back to `ByConstruction` | BILATERAL | A-m3, A-S3 |
| S12 `direction_of` swallows an escalation | BILATERAL | A-n3; its own m8 again |
| S13 `SketchSpan::arc` is public for tests | BILATERAL | A-n5, A-S7 |
| S22 the closed row reads as the present | BILATERAL | A-n4, A-S8 |
| S24 `[u8; 2]` with no name for which is which | BILATERAL | A-S5 |
| S21, S25, S26, S27 (its own m7, n4, n4, n3 again) | UNILATERAL | S27 is near A-n1: both say that the switch rests on "no outline lost" |
| S19 (its own n6 again) | UNILATERAL | |
| S8 to S11 (the oracle's steps, a shadowed `off`, ellipses on the axes, one width for all) | UNILATERAL | |
| S14 to S18, S20, S23, S28 to S32 | UNILATERAL | |

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-m4, the ellipse table and its door | MINOR | claim | yes; the cause was traced for the half ellipse alone |
| A-n1, a turned rectangle and L | NOTE | claim | yes; "Main loses 4 of the same 59, so this is not the PR's doing" |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| **B-M1, clippy red** | **MAJOR** | code | yes |
| B-m1, the seed that fails the premise | MINOR | test-gap | yes |
| B-m3, any root for both | MINOR | test-gap | yes |
| B-m5, the false figure in the sound case | MINOR | test-gap | no |
| B-m7, the design page | MINOR | doc | no |
| B-n1, lobes of 1.0 to 1.28 zeros | NOTE | code | yes |
| B-n2, far crossings in the zero | NOTE | code | yes; "By design (C5)" |
| B-n3, tables not reproducible | NOTE | claim | no |
| B-n4, times | NOTE | claim | yes |
| B-n5, two lanes over one box | NOTE | code | yes; "Expected" |
| B-n6, `Landed::constructed` | NOTE | code | no; "it holds today" |
| B-n7, the unit's last place | NOTE | code | no; asks for nothing |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-m2: the "Red where" docs at `boxed_joint_fuzz.rs:260` and `:552` are false | MINOR | doc | yes |
| A-m3: the outline row clears "half an ellipse on a line", which `Profile::validate_guided` refuses | MINOR | test-gap | yes |
| A-m3: of the arcs so stated, 21 of 121 are refused outright, and not left open | MINOR | test-gap | yes |
| B-m2: no premise, so the row may pass having judged nothing | MINOR | test-gap | no |
| B-m4: `Span::reversed` and `Span::part` survive (A lists two like them in claim 10 and calls them inert) | MINOR | test-gap | yes |
| B-m4: `moves_with` off and `roots_at` never are caught by `profile`'s outline row alone | MINOR | test-gap | yes |

Evidence under a shared defect that one report alone has, and that the same repair would mend: B-M2's legs at an unjoined
corner (565 apart to 176) and a circle cut in two (282 to 89); B-M3's clears that the reader at `f64` contradicts (section
4, item 5); A-m5's 46 bodies and its `Sym<Interval>` lane.

## 3. Bilateral headline and severity

**The verdicts differ (APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS), and two of B's three MAJORs are in A as MINORs.** Both
reports found that no row holds `Landed`'s figures, and that the census door lost answers at a spline's cuts. The third,
clippy, is B's alone. Neither found a false clear in the shipped code.

| defect | A | B |
|---|---|---|
| the figures that no row holds | MINOR (m1) | **MAJOR** (M3) |
| the census door | MINOR (m5) | **MAJOR** (M2) |
| order and direction | NOTE (n2) | MINOR (m6) |
| `direction_of` | NOTE (n3) | MINOR (m8) |
| the thin ellipse row | NOTE (n6) | MINOR (m2) |
| `built`'s fallback | MINOR (m3) | style (S7) |
| the closed row | NOTE (n4) | style (S22) |
| `SketchSpan::arc` | NOTE (n5) | style (S13) |

Same severity: `held_still` held by no row (A-m2, B-m4, MINOR).

The reasons given for the two large splits: on the figures, A says "A small error here is not shown to do harm", and B that
a start figure of 0 "is too small in a way that a draw can show". On the census, A says "The change is toward refusal, so
it is not unsound" and "I did not reach it from a body"; B says "a loss, not a wrong clear", and that the PR "says that it
does" read as before.

## 4. Contradictions on a fact

1. **The census door: is the lost answer ever reached?** They agree on the door at `Interval`: apart on the base, not on
   the head, over a box wider than the band (A from 1e-8, B from 1e-7), and no change at 1e-9 (A) or 3e-9 (B) and less. They
   part on what follows.
   - A: "46 bodies with a spline side that turns back, boxed from 1e-11 to 1e-3, read the same in both trees. Above about
     1e-9 the edge's own certificate refuses first." Claim 5: "Broken at the door (MINOR 5), held from bodies".
   - B: "What `topo` then does with the pair I did not run"; by reading, "a boxed spline loop that was clear on the base is
     read through its cut, and is left open where that reading does not decide."
   - A also says "At `Sym<Interval>` ... both say `true`". B ran "`f64` and `Interval`" and does not say that `Sym` is
     spared.

   *Settles it*: B's 60 splines as sides of bodies, validated on both trees at each scalar that the census runs at, with a
   count of the calls in which `apart_past_ends` is handed a cut over a box wider than the band. One body clear on the base
   and open on the head proves B's reading; A's certificate refusing first on all of them proves A's.
2. **The door's doc: silent or false?** A: "The new doc of `apart_past_ends` does not mention cuts"; A-S4: "`sure` that the
   doc is silent". B-M2: "The door's doc still says the old thing: ... 'that is taken and not read'", and, in the rubric,
   that this is "false at this head". B calls the text old in M2 and "new" in S2. *Settles it*: the text at
   `beside.rs:113-121` beside `Span::own_within`, and the diff of those lines.
3. **The lint failure.** No denial, but A's table can be read as one.
   - B: `cargo clippy -p geom-brep --lib --all-features -- -D warnings` "exits 101 on the frozen head".
   - A: "Gate **held**", where the gate is `from-computed-sites.sh` and "eight other gates"; and under "What I did not":
     "clippy, rustdoc and the full gate script".
   - B's own `run-gates.sh` passes as well, so the gates do not hold this lint. The contradiction is between B and the PR
     body ("Clippy on both crates ... clean").

   *Settles it*: B's command on a clean checkout of `5016b6549aba`, or the CI lint job of that commit. B's tree carried a
   switched mutant in `held_still` itself, so a clean checkout matters, although B cites the line by the frozen head.
4. **`roots_at` with any root for both: caught or not?** A, claim 10: "Caught: ... `roots_at` taking any or every root or
   none"; and "with `roots_at` broken three ways it reports 80 to 97 faults in 30 s on a line and an arc". B-m3: with `.all`
   made `.any`, all 153 of `profile`'s lib rows pass, `geom-brep`'s `curve_pair` rows pass "but the known red one, and in
   3,000 joints of my probe it changed no answer". The PR body sides with A ("caught at once"). A does not say whether a row
   of the PR or its own oracle did the catching, nor give the edit. *Settles it*: the two edits side by side, each run
   against the same rows at B's seed (`0x5eed0001`) and against both probes.
5. **The figures that no row holds: does a smaller one do harm?** They agree that `[0, 0]`, `[0, 2]`, `[1, 1]`, `[2, 1]` and
   `LINE = [3, 3]` survive, that `[9, 9]` is red, and that the row which the body names cannot see `Landed`.
   - A: "under `[0, 0]` and `[1, 1]` my own draws found no false clear either."
   - B: under `[0, 0]`, 7 and 2 joints of 1,500 each are "cleared over the box while the same reader at `f64` on a member
     meets"; yet "My geometric oracle counted none of those as a crossing past the escalation".

   So the judges differ: A's is geometry, and by geometry B agrees. *Settles it*: B's nine joints read by A's oracle, and a
   ruling on whether a member that the reader itself reads as meeting makes the clear false.
6. **What the checks admit** (claim 2). A measured constructions at "at most 0.999 and 1.412" and an ellipse's arc at "0.02
   and 1.004". B, by reading: a constructed arc "is within `[1, 1]`", an ellipse arc "within `[0, 1]`". A's 1.412 is over
   B's 1; its 1.004 is over by little. Both hold `[1, 2]` sufficient. Also, B: whether the stop needs 2 "no draw of mine
   showed"; A reached 1.994 at a stored circle's stop. *Settles it*: A's worst construction, by kind, and the definition of
   the miss that it measured.
7. **Is a figure kept at a cut inert?** A: "three that I read as inert (... `cut` keeping its figure)". B: `Span::part`
   keeping `own` at a cut end "is the unsound direction (a cut end said to be within a zero of a point that no check read)".
   Both say that it survives. *Settles it*: whether any caller hands a door a cut end, as shared, whose vertex is not the
   cut. That the two edits are one is the coder's match by description.
8. **Is an outline that `seg` validates lost?**
   - A-n1: a **rectangle** and an **L**, turned by 0.4 rad, "read `Undecided` where `seg` clears them, when the box is wide
     for the sides"; "At ordinary size 3 of 59 L's turned at ±0.1 are lost. Main loses 4 of the same 59". Claim 6 adds 2
     lost at 1.37e-12 (a turned slot, a turned rounded corner, at ±0.1) and 3 at sizes fifty times smaller.
   - B, claim 6: "**held**, for what I drew", 1,800 outlines with the rectangle and the L among them, in 3 poses:
     "`seg` alone **0**"; "No kind is lost"; "on the head the reader validates all 1,440", and on the base 240, "which are
     the rectangle and the L", that is, all of them.

   B has 10 draws in a cell and A 59, and B gives neither its sizes nor its ε for this run, so both can be true of what was
   drawn. "No kind is lost" is wider than that. In A, claim 6 has "0 at 1e-9" lost where note 1 has 3 L's "at ordinary
   size": the two seem to be different runs, and A does not say so. *Settles it*: A's rectangle of 0.2298 by 0.0587 at
   ±0.024 and its three L's, read by both readers in B's harness, on both trees.
9. **Does an outline with an ellipse arc gain?** A-m4: constructed, yes; "through a table (`Profile::validate_guided`) I saw
   **no gain at all**, over seven kinds of outline". B, claim 11: "my half ellipse on a line validates 0 of 6 on the base at
   ±0.001, ±0.01 and ±0.1 and 6, 6, 6 on the head", with no door named. At ±0.1, constructed, A has 0 of 12 when a size is
   boxed and B has 6 of 6. *Settles it*: which door B's harness built by, which sizes it boxed, and B's half ellipse
   through both doors.
10. **How deep a lobe is excused.** A: "The deepest lobe excused is 0.97 of a zero." B-n1: "some 30 clears had a member whose
    two legs stand 1.0 to 1.28 zeros apart between the vertex and a crossing that is within 13 zeros of it". Both say that
    no crossing was wrongly cleared. *Settles it*: one of B's 30 in A's oracle, and what each calls a real crossing.
11. **The README.** A-S5: long comments "on the door, on `Landed` and in the README say who may state them". B-m7: the
    `geom-brep` README names neither the door nor `OwnEnd`. B-S3 mentions the README of `profile`, so both can be true if
    that is A's. *Settles it*: a search for `landing_within` and the figures in both pages.
12. Apparent only. The fuzz row passed on A's two seeds and failed on one of B's ten random ones. A's `[2, 1]` passes every
    row and B's swap of `own[0]` and `own[1]` is caught: different mutants, and B's `[2, 1]` survives too. A has `roots_at`
    never and `moves_with` off as "caught", and B has them as caught by `profile` and not by `geom-brep`.

They agree that no false clear was found, that nothing moved at a point against the base, that ends named by `joined` lose
nothing at the census door, that no order or direction turns a clear into a crossing, that no rounding is charged, that
`held_still` earns its place, and that ellipse arcs are the least tested part.

## 5. Tally, rule 6 (a) to (e)

Three findings are raised as MAJOR, all by B. What the rule's words give for each, with the decision left open:

| | B-M1, clippy | B-M2, the census door | B-M3, the figures |
|---|---|---|---|
| (a) unilateral, raised as MAJOR | **met**: A never mentions it | **not met**: A-m5, MINOR ("at any severity") | **not met**: A-m1, MINOR ("at any severity") |
| (b) code / test-gap / contract-API | met if the banned call in `beside.rs:320` is the defect; not met if it is only the body's "clean" (claim) | met, code | met, test-gap |
| (c) dedup | one defect; B-S1 is the same | one defect; B-S2 and A-S4 are the same | one defect; A-S1 and B-S3 in part are the same |
| (d) demonstrated by execution | executed: the command exits 101. It is no probe, mutant or wrong value; it is the command of CI's lint pass, and not a CI row that was seen red. B found "no answer that it moves" | met at the door (measured answers); not in `topo` | met (surviving mutants); no row that kills them was written |
| (e) fair pair | see below | see below | see below |

**(e), for the whole pair.** The rule excludes "pairs where either review was interrupted or truncated (outage, kill, lost
session)". **Both reports say that an outage interrupted them.** A: "An outage interrupted this review (28 December to 2
January). Nothing was cut short by it: the unfinished runs were done again or finished after it, at the same head." B: "A
usage limit stopped the session in late December and it resumed on 2 January, at the same head and under the same brief";
"It cut nothing else short". By the word "interrupted" the pair is excluded; by "truncated" it is not, on both reports' own
account. The rule joins the two with "or".

On rule 4: neither report names a relaxation, or a glimpse of the other's findings. B says that `topo`'s "lib tests are out
of bounds here"; A lists them as not run, without a reason, and did read 46 bodies. Whether the two were permitted the same
is for the briefs to say. B's ellipse runs were cut by its "own time caps", and not by the outage.

**Outcome: one candidate, B-M1.** It meets (a) and (c). (b) and (d) turn on the readings above, and (e), read by its
letter, excludes it with the whole pair. B-M2 and B-M3 fail at (a).

## 6. Counts

| | A | B |
|---|---|---|
| findings | 11 (0 MAJOR, 5 MINOR, 6 NOTE) | 18 (3 MAJOR, 8 MINOR, 7 NOTE) |
| bilateral (MAJOR, MINOR, NOTE) | 9 (0, 4, 5) | 6 (2, 4, 0) |
| of these, in part | 3 (m2, m3, n6) | 2 (m2, m4) |
| unilateral (MAJOR, MINOR, NOTE) | 2 (0, 1, 1) | 12 (1, 4, 7) |
| unilateral, demonstrated | 2 | 7 (M1, m1, m3, n1, n2, n4, n5) |
| style items, counted apart | 10 | 32 |
| style, bilateral / unilateral | 8 / 2 | 8 / 24 |
| mutants run | 20 (19 can be counted from the text) | 18 |
| mutants red | 10 | 8 |
| mutants surviving | 9 | 10 |

A matches nine to B's six because three of A's (m3, n4, n5) are style items in B, where B numbers them apart.

A's 10 red: `[9, 9]`, `[60, 60]`, a construction that states nothing, `roots_at` three ways, the sum made the least, the cap
removed, `moves_with` off, the ellipse arcs' `held` unmoved. Its 9 surviving: five figures, `held_still`, and three "inert".
One of its 20 is not accounted for. B's 18 add up.

The rows differ. A ran the line-and-circle and outline fuzz rows, `plane_differential`, `round_legs` and two `curve_pair`
modules, at 1e-9 and 1e-6. B ran all of `profile`'s lib rows at one pinned seed, and for ten of its mutants `curve_pair`'s,
at 1e-9. So a survivor in A has met fewer rows, and one in B a single ε.

Survivors in both, 8: `[0, 0]`, `[1, 1]`, `[0, 2]`, `[2, 1]`, `LINE = [3, 3]`, `held_still`, and, by the coder's match of
descriptions, `cut`/`Span::part` and `run_back`/`Span::reversed`. In A only, 1: `constructed` stating at `f64` too. In B only,
2: `[1, 0]`, which A did not run, and any root for both, which A has as caught.

## 7. Where I was unsure

- **B-M1's class.** Coded "code", since the repair is in the code. Were the finding read as the body's false sentence, or as
  a matter of process, it would fail (b), and there would be no candidate. The counts would not change.
- **A-m5 and B-M2** are coded as one: the same function, the same cuts, and one repair (name the cuts, or clamp every shared
  end again). B's unjoined corners are wider. Were those a defect of their own, that part would be unilateral, and MAJOR by
  its heading; but B names no caller that hands them over.
- **A-m1 and B-M3** are one without doubt: the same constant, the same row, the same missing test.
- **A-m2** has two halves, one in B-M3 and one in B-m4, and its own point, the false docs, is in neither. A row that held
  each would make the docs true in substance. Read as a fault of the docs alone it would be unilateral: A 8 and 3. B would
  not change if B-m4 kept its match through A's claim 10, and would otherwise be 5 and 13.
- **A-m3, A-n4 and A-n5** are bilateral only through style items of B's with no severity. Were those not to count, A would
  have 6 bilateral and 5 unilateral, and B would not change.
- **A-n6 and B-m2**: a premise mends B's, and more draws mend A's; a premise strong enough would ask for both. As two, A
  would have 8 and 3, and B 5 and 13.
- **B-m3 against A-S10**: A asks for one plain row for each mechanism, `roots_at` among them, which would mend B's second
  half. A also says that the mutant is caught, so it is coded unilateral. As bilateral, B would have 7 and 11.
- **A-n1** is coded "claim", since A faults the sentence and says that main does it too. It could be "code". A NOTE enters
  no tally either way.
- **B-n2, B-n5, B-n6 and B-n7** ask for no repair. Were they left out as observations, B would have 14 findings, 8 of them
  unilateral.
- **The mutants** are matched by description alone. Were `cut`/`part` and `run_back`/`reversed` not the same edits, the
  common survivors would be 6, with 3 in A only and 4 in B only.
- Style items that repeat a report's own findings are counted only as style.
