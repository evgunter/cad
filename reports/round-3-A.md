# Round 3, designer A: what a limit on work counts

**Position: each question the kernel asks has one equal limit, 4 billion units (about 100 s on the measured machine), times the caller's one factor. No total refuses. A measurement keeps the limit that its caller states.** (likely) I settle with C on everything but the size.

*Unit*: one for an interval operation, two for a margin (one test against the tolerance), at least one for each round of a search. *Reading*: work whose length the input fixes. *Searching*: the refining after it.

## 1. What has the limit

**I hold, but my round-2 test was badly made.**
- It said that large sums which grow with the model confirm this form, and that large sums which do not would make me look for a hidden search. The loft fits the second case: a small body, 13.1 billion, 3,018 outermost searches.
- The fault was to count outermost searches. They are not the questions an operation must have answered. Counted as named questions with inner searches folded in, the dearest section is 0.29 billion, the dearest fit 0.8 and the dearest embedding 1.05. Folded this way, nothing measured needs a total.
- So I drop "outermost search" and take C's definition (point 4).

**C's own tests, read with the new numbers.**
- *Dearest building operation over dearest question:* 12 against an embedding, 2.3 against a whole validity check. The second is the wrong comparison. A validity check lists many findings, so it asks many questions: a volume's sign, an embedding, each edge. At 12, one number cannot do both jobs.
- *Dearest question's share:* of the seven dearest operations, two are callers' measurements and two are first readings that nobody limits. In the three that build by searching (the loft's `shell`, `teapot`, `budfillet`'s `union`), no single search passes 17%, and none of them is a hopeless case. A total would find nothing there to blame.

**Against B's proportional total, on B's own tests (sure).**
- *Searching over reading is wild:* 4.6 for `projectbox`, 49 for `budfillet`, and no volume read at all in the lofted kiss, whose searching is 1.05 billion. B said that this outcome sends B to a constant.
- *The allowance follows the cut into faces, and the need does not.* From 4 walls to 16, the first reading grows 3.9 times, while refining moves between 0.66 and 1.6. B expected the two to offset each other. They do not, so the same body cut finer gets four times the allowance. That is what Ev ruled out on PR 6014.
- *Still open:* reading is counted here as the volume's first reading only, and the plates are not measured. A wider notion of reading could narrow the ratios. It could not cure the second point, since it would grow with faces too.

**What would make a total right:** a small model whose operation runs for hours with every question well inside its limit, met by scripts that state no total of their own. The dearest operation found that builds a body takes 5.5 minutes.

## 2. A volume

**Its caller's own budget stands.** The rule that makes this no exception:

> **Whoever asks a question states its limit.** The kernel asks the questions inside an operation, so the kernel states theirs, one amount for all. A caller who asks for a measurement asks one question, says what it is for, and says how much it may cost.

- I checked the case that set the 11 billion. `projectbox`'s volume is asked by the tour through `printed()` (`demos/tour/src/lib.rs`), at 1.024 µm and within `Budget::readings(65536.0)`. The caller chose the precision and the budget, and refining to that precision is what costs.
- When the kernel itself needs a volume (the sign at a finish, a Boolean's decision), it draws on the kernel's amount. `KERNEL_QUESTION_WORK` goes. In the measured `finish`, `sweep_body` and `union` rows, refining is 0 to 5% of the work.
- `[tolerance.measure]` changes in one place: "The kernel's own questions each state a constant" becomes "draw on the kernel's one amount ([failure])".
- The caller's budget stays a multiple of reading, as Ev ruled on PR 6102. That multiple also grows with the cut (3.9 times above). This is an existing tension with PR 6014 that nobody had measured; tell Ev, but it does not decide this question.

## 3. The size: 4 billion units, about 100 s

**Derived from:** the dearest answered question that the kernel asks (1.05 billion, the embedding of the lofted kiss) with room of about four times. As a check, today's volume constant is about 80 s on a torus, by PR 9813, or roughly 3.2 billion, and fits inside. C's minute (2.4 billion) does not quite hold that.

- **It refuses, of what was measured and answered:** no question that the kernel asks. By arithmetic from PR 7101's figures and 53 µs a pair, a planar body's embedding would reach it at roughly 20,000 to 38,000 faces. Today's cap refuses at an estimated 700 to 1,300.
- **It lets through:**
  - the wall fits of the loft turned 0.6, which answered with 0.19 billion once allowed;
  - `a_retry_on_the_reached_cap_alone_gets_the_never_finite_fit`, at 0.8 billion.
  - It also gives more room to the vase's fit and to embeddings stopped at 65,536 pairs. Whether those then answer is unknown.
- **It does not touch** the stalled marches (0.31 billion), nor sections stopped at `REGULARITY_CELLS` or `EXIT_PIECES`. The first stopped narrowing; the others are bounds of a construction.

"What a cap refuses today weighs about what the dearest answer does, or less" fits this: today's caps sit among the answers and not above them.

## 4. What is left between us

**A hopeless question at this size** burns up to 100 s before it is named. The dearest refused by a cap today burned 0.62 billion, about 16 s. This is acceptable:
- it happens once, since a spent limit ends the operation;
- a search that has stopped narrowing is refused earlier, by the stall rule;
- someone watching can stop it, once a stop is heard inside an operation. That stop has to land together with the limit, not after it.

**Settled with C.**
- *Definition:* C's, with one clause of mine. A question is one thing that an operation must have decided to go on, and that its refusal names, however many searches settle it. **Every search runs inside one.** Hold that by type: a search takes the limit as an argument, and only opening a question makes one. A check that lists findings is many questions and has no limit of its own.
- This also reaches the loft's 43% "under no question". What of it is searching (the ladder of tube radii, for one) falls under a section. What the input fixes stays free.
- *C's stated total:* accepted. A caller may state one for a run, in the same unit and with no default, and it leaves the run unfinished without refusing. It costs one comparison in the call that already hears the stop. It is also the plain answer to Ev's wish for a cap that stands for time.
- *Same entry:* by content, as C says. The measurement confirms the need: readings held on surfaces are told apart by object today, and equal surfaces built apart are paid for twice.
- *Charging:* by the list (own work, and which entries were read), since it equals the count from nothing to the last operation. Its cost in space and time must be measured first. If it is dear, one number for each entry is as independent of history, and at most 1.8 times over.
- *Parallel jobs:* `topo`'s `props.rs` does run them (`map_detached`); I was wrong in round 1. Jobs settle in slot order.

**To B, on the loft's `shell`.** Its reading is 14% of 13.1 billion, about 1.8 billion, so *k* must be about 6 for it to build. To cover `budfillet`, *k* must be about 50. The loft may then search for 90 billion, some 38 minutes. So that amount does not say how long the operation takes either. Set lower, it refuses the loft and can only report that its dearest single search took 14%.

## 5. Text for `[failure]`

> **Every search ends: never a hang.** Work is either **reading**, whose length the input fixes, or **searching**, which refines until something settles and whose length nobody can tell beforehand. Only searching is limited, so no model is refused for how much there is to read in it, or for how many questions it raises.
>
> **Each question has one limit on its searching, stated by whoever asks it.** A question is one thing that must be decided before the work can go on, and that a refusal names, however many searches settle it. Every search runs inside one. Its parts share its limit, and two questions share none. The kernel gives every question that it asks itself the same amount, times one factor, which the call states and the document does not record. A caller who asks for a measurement states that question's own ([tolerance.measure]).
>
> **Work is counted where it is done**, in one unit, so that no search can leave out what it does and a limit stands for time to about an order of magnitude. It is never counted by a clock. The count is a function of what was asked: a result kept from before is charged once in a question, told by its content, at what it costs from nothing.
>
> **A limit decides whether there is an answer, never which.** A spent limit ends the operation, as a stop does, and nothing goes on another way because of it. The refusal names the question and what in it spent most. A search that had stopped narrowing says that instead ([tolerance.recourse]).
>
> **A bound at which a search turns to another way is no limit.** It is part of the construction, or a try inside a question. It is a constant in the search's own steps, and no factor reaches it.
>
> **How long a run may take is for its caller to say**, by stopping it or by stating a total. Either leaves the run unfinished and refuses nothing. *Not yet* inside one operation: `work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`.
>
> *Today's means:* one for an interval operation, two for a margin, at least one for each round; 4 × 10⁹ for a question of the kernel's own.

This replaces everything from "Every traversal is bounded" through "Today's means". The *Not yet* paragraph on caps that do not follow the rule stays until they do.

## What to tell Ev plainly

- Ev called a pool "fine and may be better". It was weighed again in the new unit and lost, because it refuses large models in which nothing was hard, and it does not foretell the wait either.
- An embedding is one question over a whole body, so a very large body can still be refused there, as Ev accepted on PR 7101.

**Confidence.** The caller states a measurement's limit: sure. No proportional total: sure on the numbers given. No constant total: likely; the plates could still move the emphasis, but not the reason. The size: likely to within about two times; it rests on five suites at ε 1e-9, so check it at 1e-12 before landing. That every search can be placed under a named question: likely, not traced.
