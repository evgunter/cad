# What the second reviewer adds, and whether it matters which model it is

The first readout of the experiment in `docs/OPUS-FIRST-PROTOCOL.md`,
written on 2027-01-02 from the 100 rows then on main (d8385e55487). It
lives on a branch that is not to merge: an orchestrator with a review in
flight should not read it.

## For Ev: the answer and the choices

**The question.** A change that is especially tricky, or hard to undo
later, gets two reviewers. The first is always an Opus. Since 2026-12-24
a random draw has made the second either another Opus or a Fable. What
does the second one add, and does it matter which model it is?

**The answer.**

- **A second reviewer adds something real in about one change in four.**
  In 18 of 78 changes (23%) it alone raised a serious defect and showed
  it by running something. Under a stricter count of the same defects it
  is 10 of 78 (13%).
- **The two kinds of second reviewer cannot be told apart by what they
  add.** A second Opus alone raised 13 such defects in 42 changes, and a
  Fable 8 in 36: 0.31 against 0.22 a change. The gap, 0.09, is well
  inside chance (95% interval from 0.13 the other way to 0.32 this way).
  Under the stricter count the order turns round, 4 against 7,
  and that is inside chance too.
- **They can be told apart by what they cost.** A Fable's review wrote
  1.5 times the output of the first Opus review of the same change, and
  came to about 1.75 times its price at the public list prices. A second
  Opus came to about the same output as the first, and 1.1 times its
  price. Both took as long as the first review, about 110 minutes on
  average. (The one total that the harness prints shows no such gap in
  cost, but few pairs have it; see "What the second reviewer cost".)

**How sure.** "Cannot be told apart" is not "the same". With this many
changes, only a gap of about one serious defect in every three changes
would have shown itself reliably. To settle a gap as small as the one
seen would take some 560 changes of each kind. The difference in output
is far outside chance.

Terms used here and below:

- The changes that get two reviewers are marked, before any review, as
  **hard** or of **medium difficulty**. A hard one gets both reviews at
  once. A medium one gets the second only if the first raises a serious
  defect, and then on the fixed code.
- A **pair** is two reviews of one hard change at the same commit, by two
  agents that do not see each other. The figures above are from pairs.
- A **serious defect** is what a reviewer labelled MAJOR, the top of
  three grades (MAJOR, MINOR, NOTE).
- It is **demonstrated** if the reviewer ran something that showed it: a
  failing test, a wrong value measured.
- One reviewer **alone** raised it if the other report does not mention
  it at any grade. An agent that did not know which report came from
  which model decided this, for every pair.

### 1. Who is the second reviewer from now on?

**Recommended: another Opus, always. No more draws.**

*The setting.* The protocol fixed the rule before there was any data
(rule 11): at 25 pairs of each kind, "if the arms are still even there,
the choice between them is made on cost". There are 42 and 36, and they
are even on the measure that the protocol named as the main one.

*The reason.* Nothing here shows the dearer reviewer adding more. The
cheaper one also frees these reviews from Fable's own usage limit: today
they stop, and Ev is asked, whenever that runs out (rule 12). **This is a
decision on cost. It is not a finding that an Opus is the better second
reviewer.**

| Answer | What it means from then on | For | Against |
|---|---|---|---|
| **Opus** | Every second review is an Opus. The draw ends | Cheapest; no wait for Fable's limit | All reviewers, and nearly all implementers, are then one model. What that model never sees, nobody sees, and these data cannot show how much that is |
| **Fable** | Every second review is a Fable. The draw ends | A different model reads each of these changes. Under the stricter count it is ahead, within chance. It writes more notes | About 1.75 times the price. In the same 36 changes the Opus alone raised 20 demonstrated serious defects, and the Fable alone 8 |
| **Keep drawing** | As now | More pairs narrow the interval | It would take hundreds more of each kind to matter, and the cost gap is known already |

### 2. Does the record-keeping end with the draw?

**Recommended: yes.** If the answer to 1 is Opus or Fable, the experiment
closes: no byte, no blind comparison of the two reports, no row for each
change. The two reviews themselves, and the one fix list made from both,
stay as they are.

*The reason.* The records exist to compare the two kinds. Once one is
chosen there is nothing left to compare, and each record costs an extra
agent and some of the orchestrator's work.

| Answer | What it means from then on | For | Against |
|---|---|---|---|
| **Yes** | The protocol is closed. Pairs already under way finish with the reviewer they drew, and need no row | Less work on every such change | Nobody would notice if second reviews stopped paying |
| **No** | Rows go on, with no draw | It would show a change after a new model release | The cost goes on with no question waiting for it |

### 3. Does a hard change always get its second review?

**Recommended: yes, as now.** The alternative is to run it only when the
first review raises a serious defect, as changes of medium difficulty
already do.

*The setting.* The experiment was not built to ask this; it came up in
the data. Where the first reviewer raised no serious defect, the second
alone demonstrated one in 2 of 30 changes. Where the first raised one,
the second alone demonstrated another in 16 of 48.

*The reason.* These are the changes where a miss costs most. Two in
thirty is few, but the interval runs from 2% to 21%, and both defects
were real. Waiting for the first review also adds the second's 110
minutes or so to those changes that still need it.

| Answer | What it means from then on | For | Against |
|---|---|---|---|
| **Always** | Two reviews side by side, on every hard change | Catches the two in thirty; faster where both are needed | 30 of the 78 second reviews were of this less fruitful kind |
| **Only after a serious defect** | The first review runs alone; the second follows the fixes, if there was anything serious to fix | Some four in ten second reviews saved; the second also reads the fixes | Some serious defects would land. It rests on a pattern noticed after the fact |

## The measures

All of this section is the 78 **fair concurrent pairs**: 42 whose second
reviewer was an Opus (the protocol's arm **OO**) and 36 whose second was
a Fable (arm **OF**). Every one is a hard change (letter H). The
reviewers were Opus 5.6 and Fable 5.2 throughout, one era, with no model
release in it. The implementers were Opus 5.6 but for one unknown (11867).

`readout-1.py` recomputes the figures from `readout-1-units.csv`.
**Intervals** are 95%, from drawing whole pairs again with replacement
20,000 times; for a share of pairs they are Wilson intervals. **p** is
how often a random relabelling of the same pairs gives a gap at least as
large. No allowance is made for the number of comparisons. About twenty
were looked at, so one p of 0.05 or so is to be expected by chance.

### Serious defects that only one reviewer raised (the main measure)

Three counts are given, since the blind coders had doubts:

- **strict**: raised as MAJOR by one reviewer alone, demonstrated, and
  about code, a test or a contract rather than only a document. These are
  the criteria of the dual-review protocol (its rule 6);
- **firm**: strict, less every defect for which the coder or the row
  names a reading under which it would not count;
- **wide**: every MAJOR raised by one reviewer alone, documents and
  undemonstrated ones included.

| Per pair (total) | OO, 42 pairs | OF, 36 pairs | OO less OF | p |
|---|---|---|---|---|
| **Second alone, strict** | **0.31 (13)** | **0.22 (8)** | **+0.09 [−0.13, +0.32]** | 0.53 |
| Second alone, firm | 0.10 (4) | 0.19 (7) | −0.10 [−0.26, +0.08] | 0.39 |
| Second alone, wide | 0.33 (14) | 0.25 (9) | +0.08 [−0.14, +0.32] | 0.54 |
| OO read both ways, strict | 0.33 (28 in 84) | 0.22 (8) | +0.11 [−0.09, +0.31] | 0.33 |
| OO read both ways, firm | 0.17 (14 in 84) | 0.19 (7) | −0.03 [−0.19, +0.13] | 0.76 |
| First alone, strict | 0.36 (15) | 0.56 (20) | −0.20 [−0.52, +0.11] | 0.26 |
| First alone, firm | 0.24 (10) | 0.36 (13) | −0.12 [−0.38, +0.11] | 0.41 |

"Read both ways": the two Opus reviewers of an OO pair are
interchangeable, so each may be taken as the second, which doubles the
data on that side.

| Pairs with at least one, strict | OO | OF |
|---|---|---|
| Second alone | 10 of 42, 24% [13%, 39%] | 8 of 36, 22% [12%, 38%] |
| First alone | 13 of 42, 31% [19%, 46%] | 14 of 36, 39% [25%, 55%] |

**The firm count is a weak instrument, and the OO pairs show it.** There
both reviewers are the same model, and they come out at 10 against 4. A
gap that large between two identical reviewers is what noise and the
coders' habits can do. Some coders list many doubts and some none.

**Inside the OF pairs** the first reviewer, an Opus, alone raised more
than the Fable did on the same commits: 0.33 a pair more, strict [+0.08,
+0.58]; 0.17, firm [−0.06, +0.42]. In the OO pairs the strict figure is
0.05 [−0.14, +0.24]. This is not the experiment's question, which is what
the *second* adds once an Opus has read the change. It does speak against
the idea that a Fable sees everything an Opus sees and more.

**What the second reviewers alone demonstrated, strict.** "Doubt" marks
those that the firm count drops.

| PR | Second | The defect |
|---|---|---|
| 10442 | Opus | a fit gives up on a poor first round and refuses ordinary bands (doubt) |
| 10614 | Opus | a loop of three arcs doubled on itself, with no width, validates (doubt) |
| 10657 | Opus | a pinned red row that the change turned green went unsaid (doubt) |
| 10888 | Opus | a fold in the last 1/1024 of a strut builds, with walls that cross (doubt) |
| 10888 | Opus | a refusal offers matches that do not build, at a cap (doubt) |
| 10979 | Opus | where the first outline starts changes the answer (doubt) |
| 11224 | Opus | slim tori against spline walls refuse where main builds |
| 11224 | Opus | some poses run out of cells where main builds (doubt) |
| 11327 | Opus | a leaning piece on the trimline refuses a chamfer (doubt) |
| 11443 | Opus | corners recorded as the ones across the wall, 19 mm off, in silence (doubt) |
| 11577 | Opus | a cut at a knot's height builds, and meshing it exhausts memory |
| 11577 | Opus | a cylinder that stops on a whole turn is refused for most upright starts |
| 12045 | Opus | a cell on a flat cone's mirror half read `Outside` |
| 10371 | Fable | wide crossings on a spline that nearly stops are refused |
| 10373 | Fable | a seeded test row fails about one run in 18 |
| 10418 | Fable | a cut near the axis gives a body that fails validation |
| 10438 | Fable | a slow row is red: a corner that no cell reads splits to the depth floor |
| 10814 | Fable | faces abutting inside one touch's arc read as shared, a regression |
| 10961 | Fable | a split half's record forgets a stretch that the plane divides |
| 11690 | Fable | a sound thin bowl is refused |
| 11774 | Fable | a sound small cap beside a pole is refused (doubt) |

### Smaller findings

| Per pair | OO | OF | OO less OF | p |
|---|---|---|---|---|
| MAJOR for the second, lower for the first | 0.26 | 0.11 | +0.15 [−0.02, +0.33] | 0.19 |
| MAJOR for the first, lower for the second | 0.19 | 0.17 | +0.02 [−0.18, +0.22] | 1.00 |
| MINOR, second alone | 2.1 | 2.2 | −0.1 [−1.0, +0.8] | 0.86 |
| NOTE, second alone | 2.4 | 3.5 | −1.0 [−1.7, −0.3] | 0.01 |
| MINOR, first alone | 1.9 | 3.0 | −1.1 [−2.1, −0.1] | 0.03 |
| All MAJOR of the second | 1.2 | 0.7 | +0.5 [+0.1, +1.0] | 0.03 |
| All NOTE of the second | 3.9 | 5.2 | −1.3 [−2.1, −0.5] | <0.01 |

A Fable grades fewer things MAJOR and more things NOTE. Part of that may
be where it sets the bar, so it is not by itself a measure of what it
sees.

### What the second reviewer cost

Each figure is the second review over the first review of the same
change, averaged as a ratio (geometric mean). The first is an Opus in
both arms, so it cancels how large the change was.

| Second over first | OO | OF |
|---|---|---|
| Wall-clock | 1.04 [0.92, 1.16], 42 pairs | 1.02 [0.87, 1.19], 36 pairs |
| Output tokens | 0.98 [0.91, 1.05], 37 pairs | 1.50 [1.34, 1.68], 33 pairs |
| Tokens read from cache | 0.87 [0.75, 1.01] | 1.78 [1.49, 2.10] |
| Tokens written to cache | 1.30 [1.05, 1.67] | 0.73 [0.58, 0.92] |
| At public list prices | 1.12 [0.98, 1.29] | 1.75 [1.50, 2.03] |

| Median second review | Opus | Fable |
|---|---|---|
| Wall-clock | 86 min | 105 min |
| Output tokens | 76,347 | 116,360 |
| At public list prices | $9.6 (mean $11.7) | $16.6 (mean $20.6) |

The median times differ because the changes do: the first reviews of the
OF pairs had a median of 103 minutes, against 89.

**List prices** are only a way to add four kinds of token into one
number. They are, per million tokens of output, cache write (the
five-minute kind), cache read and plain input: Opus 5.6 $20, $5, $0.20,
$4; Fable 5.2 $40, $10, $0.20, $8 (Anthropic's API price list as cached
on 2026-12-10). The rows do not say which kind of cache write was used.
At the hour-long kind's prices the ratios are 1.16 and 1.68. How Ev's
plan charges the two models is not in the records.

Eight pairs give only the harness's single total for one or both reviews,
and are left out of the token rows. That total is not the sum of the
four kinds (it is some 300,000 where cache reads alone are in the
millions), and where both reviews have one (12 and 7 pairs) the ratios are 1.24 [0.95,
1.61] for OO and 1.01 [0.89, 1.14] for OF. **On that measure the cost gap
does not show.** I lean on the split by kind, which covers 70 pairs and
is what list prices are set on.

### Defects found later

Three of the 78 changes have had a defect traced to them since, and in
all three neither review had raised it: one OO (9588) and two OF (10817,
11074). That is too few to compare, and the first of the 78 merged only
nine days ago.

### Sequential units, apart from the pairs

Changes of medium difficulty (letter M) get one Opus review. A second runs on
the fixed code only if the first raised a MAJOR. Of the 13 rows, two have
reviewers of unknown version (11539, 12050). Of the other 11:

- seven had no MAJOR, so no second review ran (four OO, three OF);
- four had one, and in three of those the second review demonstrated a
  new MAJOR (10816, 11002, 11169; not 12083), once in the fix itself.

All four second reviewers were Opus, so there is nothing to compare. One
change (10816) has a later defect that no review raised.

## What could mislead

- **I am an Opus, and so were the blind coders.** This readout was
  written by an Opus 5.6 that dispatched none of these reviews. It
  recommends an Opus.
- **Labels are the reviewers' own.** The main measure rests on what each
  reviewer chose to call MAJOR, and the two models may set that bar
  differently. Of the defects that both raised, the second called 15 MAJOR
  that the first graded lower, and the first 14 that the second did.
- **Adjudication was not blind.** The orchestrator knew the arm. So the
  counts here follow the blind coder wherever coder and orchestrator
  differ, and the orchestrators' "taken" and "argued down" are not
  tallied. Whether a pair was fair was the orchestrator's call.
- **"Firm" is my reading** of the coders' and the rows' own doubts.
- **Were the units alike? As far as can be checked, yes.** The first
  reviewer is the same model in both arms, so it serves as a gauge:

  | | OO | OF | p |
  |---|---|---|---|
  | MAJOR / MINOR / NOTE of the first review, mean | 1.24 / 4.33 / 3.93 | 1.06 / 4.50 / 3.86 | 0.50 / 0.67 / 0.90 |
  | Its marks out of 5: structure, tests, docs | 3.7, 3.2, 3.4 | 3.7, 3.1, 3.4 | 0.6 to 1.0 |
  | Its time, mean | 105 min | 110 min | 0.71 |
  | Its output tokens, mean | 80,970 | 81,456 | 0.94 |
  | Lines the PR added, median | 2,913 | 3,186 | 0.22 (means) |

  The PR's size includes the fix pass and, for some, other work merged
  through it.
- **A few programs weigh heavily.** EMBEDGATE gives 18 of the 78 pairs
  and OVOID 12, and nine of the 20 programs are in one arm only.
  Comparing inside programs alone gives +0.07 in place of +0.09 (p 0.61).
  Without EMBEDGATE it is 0.38 against 0.25 (p 0.50).
- **Time holds waits.** Reviews shared machines and queued for one build
  slot. The two of a pair mostly shared the same queue.
- **Two Fable reviewers used helper agents.** In 10418 they took 444,245
  tokens more by the harness's total, which the cost rows leave out.
- **Rows land when a change merges, so slow changes are missing.**
  - 13 more pairs, 7 OO and 6 OF, have whole rows on the integration
    branch `embedgate/gate` and not on main. No second reviewer alone
    raised a MAJOR in any. With them: 13 in 49 against 8 in 42, a gap of
    +0.07 [−0.12, +0.28].
  - 24 more open changes, 14 OO and 10 OF, have a blind comparison and no
    row yet. By those comparisons alone the second Opus has 8 more strict
    defects, in three changes (10486, 10930, 11533), and the Fable none.
    That would make it 21 in 63 against 8 in 52, a gap of +0.18 [−0.02,
    +0.40]. They are not counted, since nobody has yet ruled those pairs
    fair. They lean the same way as the recommendation.

## What the data cannot answer

- Whether the two kinds are equally good. They only fail to show a gap
  of less than about one serious defect in three changes.
- Whether a Fable sees a *kind* of defect that no Opus sees. With 8 and
  13 defects there is no telling kinds apart.
- What a Fable as the *first* reviewer, or two Fables, would do. Neither
  was drawn.
- What either does on easier changes. Every pair is a hard one.
- What reviewers miss together. Three later defects are all there is.
- Whether any of it holds after the next release of either model.
- What a review costs Ev in money.

## How rows were counted

- **The blind coding decides** which findings are one defect and which
  reviewer raised it. The orchestrator's row settles only whether a pair
  was fair. One coder left that open (10961), and the row says fair.
- A MAJOR that both raised, one of them at a lower grade, is not "alone".
  It is in the table of smaller findings.
- "Likely MAJOR" counts as MAJOR (12100).
- MAJORs that are one defect by the coding count once (11099).
- Two MAJORs about a document only (10782, first; 11556, second) and one
  found by reading only (10667, second) are in the wide count alone.
- Findings of style, or with no grade, have a column of their own in the
  CSV and enter no measure.
- 11867 was drawn and reviewed as PR 11050, and 10724 landed as PR 11799.
  Each is one unit. In 11867 the PR's body changed while the first
  reviewer was still writing and after the second had reported. The row
  holds the pair fair, and it stays in.
- 11769's difficulty letter reached the log only after the draw. The tracker
  row held it before, so it stays in.
- Missing figures stay missing.

**Concurrent pairs left out (9):**

| PR | Arm | Why |
|---|---|---|
| 10328 | OO | both reviewers were told to end early |
| 10340 | OO | the second was asked to finish early |
| 10868 | OF | a usage limit cut the first off |
| 11180, 11236, 11495 | OO | the reviewers' versions are not known; 11495 has no blind coding either |
| 11250 | OO | a usage limit cut both off |
| 11943 | OF | a usage limit cut both off |
| 11952 | OO | a change of medium difficulty run as a pair, against rule 2, and cut off |

**Not on main, so not counted:** the 13 pairs above (10376, 10468, 10518,
10524, 10600, 10609, 10640, 10663, 10699, 12004, 12034, 12067, 12106),
and the sequential 10639, on `oneround/ev-definite-sign`, whose second
review demonstrated two new MAJORs. They are in the CSV, marked. I looked
for rows on those two branches only, so others may hold more.

**Drawn, with no row:** 10335 and 10452 (closed unreviewed), 10803 (a
usage limit; rule 12), and the open changes. Nothing from an earlier
experiment was read for its conclusions or counted.

**The CSV** has one line for each of the 100 rows and the 14 that are not
on main. `row` and `coding` give the file and commit that each was read
from.

**The recheck.** With the table built, 12 lines were drawn at random
(11443, 11789, 11169, 11943, 11910, 12098, 10817, 11582, 12083, 10374,
11952, 10462) and every entry was read again in the row and the coding.
No figure was wrong. Two lines (11169, 12083) had a 0 where the row gives
no figure; that was one fault of the script, and is mended for every
line. Apart from the draw, a second look at the codings behind the firm
count found two defects that it should have dropped, one of a Fable's
(11774) and one of an Opus's (11074). Both are put right above.
