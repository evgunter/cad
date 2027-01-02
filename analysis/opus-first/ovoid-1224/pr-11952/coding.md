# Blind coding: reports A and B on PR 11952

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run. A's findings are
A-M1 (MAJOR), A-m1 to A-m3 (MINOR) and A-n1 to A-n6 (NOTE). B's are B-M1 and B-M2 (MAJOR), B-m1 to B-m3 (MINOR) and B-n1
to B-n5 (NOTE). Style bullets have no numbers, and are numbered here in report order (S1, S2, ...).

## 1. Correspondence

### Report A (NOT-MERGEABLE-AS-IS)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | MAJOR | `settle_foot` refuses a foot that main proves (`Unproved`), or calls it `Farthest` | code | yes, both commits | BILATERAL (part) | B-M2 **MAJOR**, same severity |
| m1 | MINOR | `end_open` true at every held end passes every row, and loses feet | test-gap | yes (mutant) | BILATERAL | B-m2 MINOR, second half, same severity |
| m2 | MINOR | the body's account is wrong: a gap can end at **another foot**, and the widest brackets cost a refusal | claim (the behaviour under it is code) | yes | BILATERAL | B-M1 **MAJOR** (first bullet); B-M2 **MAJOR** (second bullet) |
| m3 | MINOR | the row that watches the widths excuses the refusals that it should catch | test-gap | no (by inspection) | BILATERAL | B-m2 MINOR, first half, same severity; B-S7 |
| n1 | NOTE | gaps at a plain circle too, a few units in the last place | code | yes | BILATERAL | B-n2 NOTE (the wider brackets), and B's claim 1 |
| n2 | NOTE | `Dual<Interval>` takes the new search | claim | no (by inspection) | UNILATERAL | |
| n3 | NOTE | at `Sym` the name of the admitted foot's node moves with the places read before it | code | yes | UNILATERAL | |
| n4 | NOTE | a residual astride zero over a slope whose middle is zero starts at the last width; the doc covers 0/0 and NaN only | doc, code | yes | BILATERAL (part) | B-n5 NOTE, same severity |
| n5 | NOTE | `falls` is proved outside the detached run at each width on the way down; a final `Farthest` may forward an escalation | code | no (by inspection) | BILATERAL | B-n3 NOTE, same severity |
| n6 | NOTE | some searches do more work | code | yes | BILATERAL (part) | B-m1 **MINOR** |

### Report B (NOT-MERGEABLE-AS-IS)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | MAJOR | another foot than before, with no sign of it | code | yes (measured) | BILATERAL (part) | A-m2 **MINOR**, first bullet; the "another foot" column under A-M1 |
| M2 | MAJOR | no foot where there was one, and not only at the widest widths | code | yes (measured) | BILATERAL | A-M1 MAJOR, same severity; A-m2, second bullet |
| m1 | MINOR | at a corner the new search does some 40 times the work | code | yes | BILATERAL (part) | A-n6 **NOTE** |
| m2 | MINOR | no row can see M1 or M2; a mutant that gives up at any held end is green | test-gap | yes for the mutant; the first half by reading | BILATERAL | A-m3 and A-m1, both MINOR, same severity |
| m3 | MINOR | three texts say what the code no longer does | doc | no (by inspection) | BILATERAL | A-S2, A-S5, A-S6 (**style**, no severity) |
| n1 | NOTE | at a corner of a long zigzag the search refuses or takes another corner; only the refusal's kind moves | code | yes | UNILATERAL | |
| n2 | NOTE | 28 more go from `Farthest` to `Unproved`, 1 from `Farthest` to a root, 4 get a wider bracket | code | yes | BILATERAL (part) | A-n1 NOTE (wider); A-M1's table, last row and last two columns |
| n3 | NOTE | `falls` proved outside the detached frame for every bracket on the way down | code | no (by inspection) | BILATERAL | A-n5 NOTE, same severity |
| n4 | NOTE | the body's third way cannot happen at `Interval`; none found at `Sym<Interval>` | claim | no (by argument) | BILATERAL | A's claim 2 (no severity) |
| n5 | NOTE | the estimate divides by the slope's middle, which says little where the slope's enclosure straddles zero | code | no | BILATERAL (part) | A-n4 NOTE, same severity |

### Style (none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| 1 the search trusts a guess on one side only, and no comment says that it is a choice | BILATERAL (part) | B-S1; its own M1 again |
| 2 `BRACKET_TRIES` and the module docs, 17-19 | BILATERAL (part) | B-m3, first bullet; the module docs' "narrowest" is A's alone |
| 3 the doubling widths are written three times | BILATERAL | B-S2 |
| 4 a held end's sign is asked up to three times | UNILATERAL | |
| 5 the reason on `proved`'s `#[expect]` | BILATERAL | B-m3, second bullet |
| 6 `first_widening`'s doc | BILATERAL | B-m3, third bullet |
| 7 the bound of 24 reads leaves room | UNILATERAL | |
| 8 the comparison is not kept | UNILATERAL | |

| B style | coding | counterpart |
|---|---|---|
| S1 a sentence does the work of a check; the code does not say that the order is assumed | BILATERAL (part) | A-S1 |
| S2 the ladder of widths is spelled three times | BILATERAL | A-S3 |
| S3 the start is explained in four places | UNILATERAL | its own m3 in part |
| S4 an index stands for a width | UNILATERAL | |
| S5 `end_open` asks after a try that could not hold | UNILATERAL | near A-S4, another repair |
| S6 the test helper repeats the search | UNILATERAL | near A-m3; A calls it a "Good oracle" |
| S7 a test's exemption is keyed on a case's name | BILATERAL | A-m3; its own m2 again |
| S8 a filed row's prose is a log | UNILATERAL | |

Spec deviations carry no severity and are not counted. Both: the row's "Done when ... the brackets of today" is not met.
A alone: `end_open` is not in the row's sketch. B alone: what is "Left" has no home once the row closes with the PR.

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-n2, `Dual<Interval>` takes the new search | NOTE | claim | no |
| A-n3, the `SymId` of an admitted foot moves | NOTE | code | yes, three cases; "It did so before" |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| B-n1, corners of a long zigzag | NOTE | code | yes, 30 of 600; "No caller loses an answer" |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-M1: a proved foot answered as `Farthest`, "which is false" (b = 0.75; 13 of the hard draws). B reports moves *from* `Farthest`, none *to* it. A's mechanism is the walk down that stops at a gap, which is B-M1's | MAJOR | code | yes |
| A-n4: the doc's exception covers "0/0 and NaN only" | NOTE | doc | yes |
| A-n6: 80 reads for 25 on a spline about 1e6, 172 for 134 with a hold at a knot, 10 for 8 at `Sym` | NOTE | code | yes |
| B-M1: `settle_foot` **admits** the other foot, on a small cubic with no box (0.0307 before, 0.0525 now), and in 4, 3 and 0 of 12 cases by ε. A shows another root of the search, and does not say that a door admits one | MAJOR | code | yes |
| B-M1: `Curve3::foot` gives its seed back for a nearer foot (gap 0.055 before, 0.075 now). A has the fallback by reading, and no answer that moved | MAJOR | code | yes |
| B-m1: the corner (a knot of multiplicity 3), 7 reads before and 291 now; 22,123 to 50,767 over 300 points | MINOR | code | yes |
| B-n2: `Farthest` to `Unproved`, 28 times. A has one "another refusal", at `Sym`, its kinds not named | NOTE | code | yes |
| B-n5: a wide box as the cause; "both MAJORs need only that it is small" | NOTE | code | no |

## 3. Bilateral headline and severity

**Both reports give NOT-MERGEABLE-AS-IS, and share the leading MAJOR: a foot that main proves is now refused, since a
start that fails is only widened (A-M1, B-M2).** B's other MAJOR, another foot, is a MINOR in A. All of B's MAJORs and
MINORs have a counterpart in A, and all of A's have one in B. What is unilateral is two NOTEs of A's and one of B's.

Severity differs in:

- **another foot than the old search's: MINOR in A (m2, as a fault of the body's account), MAJOR in B (M1, as a fault of
  the search)**;
- more work than before: NOTE in A (n6), MINOR in B (m1);
- the three stale texts: style in A (S2, S5, S6), MINOR in B (m3);
- the body's third way: a line of claim 2 in A, NOTE in B (n4);
- a `Farthest` that becomes a foot: a row in the table of a MAJOR in A (M1), NOTE in B (n2);
- the body's silence on refusals: MINOR in A (m2, second bullet), inside a MAJOR in B (M2).

Same severity: A-M1 and B-M2 (MAJOR); A-m1 and A-m3 with B-m2 (MINOR); A-n1 and B-n2, A-n4 and B-n5, A-n5 and B-n3 (NOTE).

Rubric: idiom 4 and 4; test quality **2 in A, 3 in B**; honesty 3 and 3.

## 4. Contradictions on a fact

1. **Can the new search give another foot without refusing, and where?** Both say yes. They part on where and on weight.
   - A-m2: "The bisection runs in the wider bracket and can end at another foot." Its cases have parameters about 1e6, or
     an ellipse 15 turns along ("94 radians off"). Its table has **0 in 60,000** "ordinary shapes" and 26 in 76,000 "hard
     shapes", with 1 more in 300 at `Sym`. Its verdict names only refusals and `Farthest` at `settle_foot`.
   - B-M1: "on smooth curves, with no box at all, the new search can hand back **another foot**". Its case is a one-span
     cubic on [0, 0.104], and `settle_foot` admits the new place with reach 7.2e-14. "So the reach says nothing of the
     foot that was left", and "Both runs answer 'found'".
   - Both hold the body's "None of the three can give a foot that is not one" to be true. A adds "They can deny one that
     is"; B, that it "hides this: it is a foot, and not the one asked for".
   - Not a strict contradiction, since A's 0 is a count of draws, but A's table reads as if ordinary shapes were free of
     it. *Settles it:* B's pinned cubic through `settle_foot` at base and head; and A's 26 cases through the same door,
     to see whether any is admitted.
2. **Does a caller get a worse answer?** A: "I found no caller that makes a wrong answer of it", and "All 123 `on_carrier`
   answers I compared are the same at both commits". B: "In three that I read, `Curve3::foot` gave its seed back where it
   had given a nearer foot before (gap 0.055 before, 0.075 now, in one)", and "M1 is an answer about another branch". On
   *refusals* they agree: B too found no caller that turns one into a wrong answer. A grants the fallback, "whose gap is
   still an upper bound", so they may differ on what "wrong" means. *Settles it:* B's three cases through `Curve3::foot`
   at both commits, and a reading of who uses the place and not only the gap.
   - Within A: the 123 are "`on_carrier` answers" that are all the same in M1, and all the "readings" of the file of
     public doors in "What I executed", whose table has doors that differ. A's output files would say which.
3. **Is the trouble at the last width?** A-M1: "the first width is the last or nearly so". B-M2: "not only at the widest
   widths", the 43 starts "run from the 28th width to the last, and 30 of them are below the last". *Settles it:* the start
   index of each of A's lost draws.
4. **Only near a centre of curvature?** A: "Every case I have is near a centre of curvature, far off the curve." B: "On
   generic points, and points on or near the curve, I saw it once in some 54,000", and corners (n1). Different draws.
   *Settles it:* where B's one case stands.
5. **Does `Sym<Interval>` differ?** A: 300 draws, "3 differ (one lost, one another foot, one another refusal)", all about
   1e6. B: "240 searches, six kinds of carrier, 0 differ; few of them stand where M1 and M2 live", and no parameter of
   1e6 was run. Both can be true. *Settles it:* A's three draws in B's harness.
6. **Does the log part where the answer does?** A, claim 5: "The live escalations of the two searches are equal in all 300
   `Sym` draws", three of which differ in the answer. B, claim 5: "Where M2 strikes the log parts with the answer." A
   compares the search's escalations, B perhaps the whole verdict log. *Settles it:* the full log of A's lost `Sym` draw.
   Neither ran a guided replay.
7. **The worst extra work on smooth curves.** B: "On smooth curves the worst I found is 14 reads more." A: 80 for 25, on "a
   spline about 1e6", and 172 for 134, on an "ordinary" shape with "a hold at a knot". A does not say whether these are
   smooth. *Settles it:* A's two carriers. A did not meet B's corner (291 for 7).
8. **Why the mutant that splices a superseded record is green.** A: "F55 says that no row reaches it", so it could be seen.
   B: "off the log, so nothing could see it". A's is spliced "live, at three sites"; B's may be another mutation.
   *Settles it:* the two switches, side by side.
9. **How often a foot is lost.** A: 10 of 60,000 ordinary, 150 of 76,000 hard. B: 43 of 126,000, and 60 of 21,167 aimed
   draws lose an admitted foot. Different populations, and both say that they are no rates for models.
10. Apparent only. **The suites' counts**: A, 25,056 searches over `geom`, `profile` and 487 rows of `geom-brep`; B, 28,800
    brackets in `curve_pair::` alone. A stopped `geom-brep` "for time", and the unit or the ε may differ. Both find no
    difference. **A red row**: A has `two_arc_held_ellipses_through_one_point_meet` red, as on main, "of the slow set"; B
    names none, and did not run the slow rows "as such". **Claims 3 and 4**: "held in the code and broken in effect" (A)
    and "broken in what matters" (B) say the same; on `end_open` both say held, A "At `Sym` not settled".

They agree that claim 1 is broken, that no bracket of the suites that they ran differs, that the three ways are all but
cost more than the body says, that the tests do not see it, that `f64` and `Probe` do not take the search, that the
lanes now part in some cases, and that the saving is real.

## 5. Tally, rule 6 (a) to (e)

**No finding meets (a) as coded**: each of the three MAJORs is raised by the other report at some severity. What the rule's
words give for each, with the decision left to the orchestrator:

| | A-M1 | B-M2 | B-M1 |
|---|---|---|---|
| (a) unilateral, and MAJOR | MAJOR; **not** unilateral (B-M2, MAJOR) | MAJOR; **not** unilateral (A-M1, MAJOR) | MAJOR; **not** unilateral: A-m2 raises it, as MINOR. "BILATERAL (both reviewers raised it, at any severity — record severity divergence)" |
| (b) class | code: met | code: met | code: met (A's counterpart is claim class) |
| (c) dedup | one defect with B-M2 | one defect with A-M1 | B: "Both come from one cause", with M2. Its repair has two halves (below a start that fails; past the first gap), so one or two defects is open |
| (d) by execution | met: base and head | met: measured | met: measured wrong value, pinned |
| (e) fair pair | see below | see below | see below |

- **The close one is B-M1.** A met the same behaviour and ranked it lower, with no door that admits the other foot. By the
  words of 6 that is bilateral with a severity split. Were it held unilateral, (a), (b) and (d) would be met, and (c)
  would ask whether it counts apart from M2, which is bilateral.
- **A-M1's unmatched part**, the false `Farthest`, is MAJOR, code and demonstrated, and is not in B. It is not a finding
  of its own in A, and by A's mechanism (the walk down that stops at a gap) it traces to the defect of B-M1, so (c) bears on it.
- **(e), for the orchestrator to weigh.** The rule excludes "pairs where either review was interrupted or truncated
  (outage, kill, lost session)". Both reports disclose an outage from 27 December to 2 January. A: "A usage outage
  interrupted the review ... Its state was kept, and nothing was cut short by it." B: "An outage (a usage limit) stopped
  this review ... It cut nothing short: what was running was run again." So "interrupted" is met by A's own word, and
  "truncated" is denied by both. If (e) excludes the pair, it does so for the pair count as well. A also stopped
  `geom-brep`'s library "for time". Neither report mentions a relaxed method, or a glimpse of the other.

## 6. Counts

| | A | B |
|---|---|---|
| findings | 10 (1 MAJOR, 3 MINOR, 6 NOTE) | 10 (2 MAJOR, 3 MINOR, 5 NOTE) |
| bilateral (MAJOR, MINOR, NOTE) | 8 (1, 3, 4) | 9 (2, 3, 4) |
| of these, in part | 3 (M1, n4, n6) | 4 (M1, m1, n2, n5) |
| unilateral (MAJOR, MINOR, NOTE) | 2 (0, 0, 2) | 1 (0, 0, 1) |
| unilateral, demonstrated | 1 (n3) | 1 (n1) |
| style items, counted apart | 8 | 8 |
| style, bilateral / unilateral | 5 / 3 | 3 / 5 |
| mutants run | 16 | 12 |
| mutants red | 8 | 8 |
| mutants surviving | 8 (1 loses feet, 4 "work only", 3 a spliced record) | 4 (1 keeps no foot at a held end, 2 work alone, 1 a spliced record) |

A's 16 are counted from its table, the splice at three sites as three. The rows differ: A ran `one_foot`'s rows, and two
mutants against all of `geom`'s library; B names the 283 `curves::` rows for mutant 6 and does not say which rows for the others.

Survivors in both, 4 kinds: a held end given up whatever its sign (A-m1, B's 6), the residual's nearer end (B's 12), the
slope's sign kept (B's 11), a superseded record spliced (B's 10). In A only: the start three too narrow, NaN starting last.
In B only: none. The matches are by description.

## 7. Where I was unsure

- **A-m2 against B-M1.** Same behaviour and same cause (a proved wide bracket, a gap below it, another root). But A faults
  the body, which a rewritten body would mend, and B the search, which it would not; a search that gives the old foot
  would mend both. Were they two, A's table under M1 ("another foot", 26) and its claim 1 still mention the behaviour, so
  B-M1 would stay bilateral by "never mentioned it at any severity". Only if those did not count either would B have 8
  bilateral and 2 unilateral, one of them MAJOR, and B-M1 meet (a). A-m2 would stay bilateral through B-M2.
- **B-M1 and B-M2 as one defect.** B numbers them apart and gives one cause. Counted apart here; as one, B has 9 findings,
  8 of them bilateral, with 1 MAJOR.
- **A-M1's `Farthest`.** Split off as a finding, it could be matched to B-M1 by its cause or be unilateral in A. In the
  first case A has 11 findings, 9 bilateral. In the second it has 3 unilateral, one MAJOR, which meets (a), (b) and (d).
  B's "43 refuse now" may hold some such answers; B does not say.
- **A-n6 against B-m1.** One subject, more work, but other inputs. One repair need not mend both. As two, A has 7 bilateral
  and 3 unilateral, and B 8 and 2, B's then a MINOR.
- **B-m3** is bilateral only through A's style items, and **B-n4** only through a line of A's claims. Were those not to
  count, B would have 7 bilateral and 3 unilateral.
- **A-n4 against B-n5.** Both name a slope whose middle is near zero; A asks for the doc, B explains the MAJORs. As two, A
  has 7 and 3, and B 8 and 2.
- **A-n1 against B-n2.** Matched on wider brackets and on B's "on circles but for one wider bracket". Unmatched, A has 7
  and 3; B-n2 stays bilateral through A-M1's table.
- **B-n1** could be A-M1's and B-M2's defect at another carrier, and one repair might mend it. Coded unilateral, since A
  names no corner and no `Off`. Otherwise B has 10 bilateral and none unilateral.
- **B-m2** holds two of A's findings (m1, m3), so the bilateral counts of the two columns need not agree. Split, B has 11
  findings and 10 bilateral.
- **Classes.** A-m2 is coded "claim", and could be "code" by its cases. A-n2 could be "code". B-n4 could be "doc".
- A-S1, A-S6, B-S3 and B-S7 repeat the report's own findings, in whole or in part, and are counted only as style.
