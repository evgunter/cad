# Round 2, designer C

## Position now

**A limit that refuses belongs to a question. A limit on the total belongs to the caller, and leaves the run unfinished without refusing anything.** (likely)

1. **Unit:** as we all have it. Interval operations at 1, margins at 2, at least 1 a round, counted where they are done.
2. **Each question has the same limit**, one constant of about a minute, times the caller's factor. A question is one thing the operation could not go on without, and which its refusal can name: a section, a wall's fit, a volume, an embedding. A question asked inside another opens no limit of its own.
3. **Every other bound on a search is a try or part of a construction**, a fixed constant in its own steps. No factor reaches either. *(Changed, from A.)*
4. **A spent limit ends the operation, and no layer may absorb it.** *(Changed, from A.)*
5. **A caller may state a total for a run**, in the same unit and with no default. When it is spent the run returns unfinished (`Underway`), as with the member budget today. The call that charges a round also checks this total and hears a stop. *(Changed: in round 1 I would have waited until someone asked.)*

## 1. What has the limit

**The principle is one that all three reports already use.** We each leave a first reading unrefused because, as A puts it, "refusing it refuses a body for its size before anything is known". Refining is limited because nobody can tell beforehand whether it will end. Six hundred easy questions are size again. A total refuses them, so A and B break their own principle one level up.

**`DESIGN.md` already treats a total this way.** Under "Cancelation", a run that exhausts its member budget returns `Underway`, and "no document caps a family". The counted total that exists today belongs to the caller and refuses nothing. A and B would add a second total that does the opposite.

**"Allow more work" is the wrong thing to say of a model that is only large.**
- The document records no factor. `Evaluation::work_need`'s docs say that a document needing more than 1 "is refused at the default wherever it is opened next". So the plate would refuse on every machine, at every opening, for good, and nothing in it is wrong.
- The advice to change the model has no object: no hole is the hard one.
- The total also follows the spelling. The same 600 cuts pass as 600 nodes and refuse as one node over a family. (Ev accepted that a refusal follows the route on PR 7101, so this only adds weight.)

**A's sum: 1,472 asks at 83 minutes each, 85 days.**
- That search is inside a section, so in my design the section's minute holds all of its asks together. The sum then runs over sections, fits, a volume and an embedding. How many the loft asks has not been counted.
- The rest of the point is fair: the sum of the limits is no useful bound on a wait.
- So yes, the refusing limit promises only "each question ends, within about a minute times the factor, or names itself". That is worth a constant. Without it one question can run for good, and nobody learns which.
- The wait is a separate promise with a separate owner, and position 5 serves it. That moved me: "each question ends" does not protect a script, and `[failure]` says "never a hang".

**B's form, an operation's limit and a few questions' own.** It has the plate's fault, and adds a hand-kept list of which questions earn a limit.

**What A has on me, and I grant it.** "Operation" needs no definition and "question" does. Under mine, each kind of question is opened at a named door, so there is a list. The criterion for the list is what a refusal can name as undecided.

**The same fault inside a question.** An embedding covers a whole body, so its minute is also spent by size in the end, at roughly 12,000 to 23,000 planar faces by arithmetic. Ev chose one amount there (PR 7101). I keep it, and say so rather than claim that it is pure.

## 2. Absorbing a spent limit: never

A is right, and the tree shows why. In `a-body-stands-whose-edge-check-4-ran-out-of-work-on`, a spent bound is passed on as an edge left "unmarked". The body stands, and a larger bound turns that answer into a refusal. The row reports it seen by running.

What keeps "whether, never which" true is then the control flow and not an audit:
- The limit's error has one path, up and out.
- A try may be absorbed, but no factor moves it, so no setting changes what follows.
- A try whose spending leaves the question refused, with nothing further to go on to, is no try. It loses its bound and draws on the question's limit.

This also withdraws my round 1 text, by which tries marked `cap` read the factor. It leaves one class fewer: limit, try, construction, floor.

A's caution holds for me too. A refusal behind a fixed try may say "limit of the kernel" where a longer try would answer, so the census has to look at each.

## 3. What an evaluation reuses

- **A node answered from the store costs nothing**, in every design. An answer is served at any factor and a refusal only at its own (`refusals_hold_at`). So a run at 1 may already hold an answer that a fresh run at 1 refuses. That is today's rule, and none of our designs changes it.
- **A node that runs on operands from the store** is where the designs could go wrong. Its operands carry readings already filled, and those must be charged as if empty. Paying once does that only if "the same reading" is recognised the same way in both runs.
- **I found a leak in all three designs, mine included.** Spline surfaces and curves are shared by `Arc`, with their readings held on the object. Say that node Y reuses X's surface, and Z reads both.
  - In a fresh run they share one object, paid once.
  - After an edit and its undo, X may be rebuilt while Y is served from the store. There are then two objects with equal bits, paid twice.
  - I inferred this from the types and the content keys, and did not run it.
- **The mend:** what has been paid is recorded by the content that was read, never by the object or the place it is kept. `[determinism]` already has the tool: "a bit-key is a proof". With that, no refusal depends on the store.
- **A caller's total does depend on the store**, since it counts what this run does. That is harmless, because `Underway` is no evaluation of the document. A total that refuses must never span two nodes, and here A and B agree with me.
- **Threads:** A found no parallel map inside `topo`. There is one: `decide_faces` and `decide_each` in `props.rs`, through `k_stats::map_detached`. Settling in slot order is needed from the start.

## 4. What a caller states

One factor, on one constant, and separately an optional total for the run.
- **Refused by a question's limit:** "the fit of wall B's offset used its limit, about a minute; allow more work, or split that face". Both ways out concern the thing named. A larger factor lengthens only the questions that need it, and the factor that a document needs stays the largest of its questions' needs, as `WorkNeed::and` has it.
- **Stopped by the run's total:** "unfinished after the work you allowed; most went to these nodes". Run it on, or state more.
- **Refused by A's total:** the factor is equally easy to raise. But the reader cannot tell a hard model from a large one except by reading the shares.

I take A's and B's list of who spent the most, for the `Underway` report and as detail in a question's refusal.

## The others' remaining arguments

- *"Own cap or pool stops being a fork, since scopes nest" (B).* True of the mechanism. What a spent scope means still has to be decided: a refusal, or an unfinished run.
- *Ev leans to a pool (A).* On PR 10010 Ev called it legitimate, and that it is. PR 7101 concerned one question's parts. Neither says that size should refuse.
- *A total can be generous to a hard question (A).* It also lets a hopeless one spend everything: A's 4 minutes against my one.
- *To bound the wait, each question's amount must be small (A).* Only if the question's limit has that job. It does not.
- *The factor should mean the wait for an operation (B).* For the loft at factor 1, my design should build it, as B's does. Where many questions are heavy, the caller's total speaks of the wait and the factor does not.

## Where numbers send me

| Measurement | Outcome | Then |
|---|---|---|
| Dearest question's share of its operation's work, for operations over a minute | nearly always over half | the plate is an imagined case: **I move to A**, whose boundary is simpler |
| | often small, as the loft suggests | I hold |
| Dearest operation that builds, over dearest question that answers | under about 3 | one number could do both jobs: towards A |
| | 10 or more | I hold: A's total must let a hopeless question burn that much |
| Dearest question a user could name | sets the constant, with a few times' room | if above some 5 minutes, "a minute" is wrong, not the design |
| Questions that still move | none, once traced and charged by content | the unit stands |
| | some that cannot be mended | the unit may not decide anything: back to steps, with the count for reporting only (B's runner-up) |
| Charge-once against work from nothing | within about 1.5 times | stands; much above, nested entries need their parts recorded |
| One body cut two ways | within about 10% | `[tolerance.measure]` needs one clause |
| | twice or more | the volume keeps a count laid on the surface, turned into units |

## Text for `[failure]`

> **Every traversal is bounded: never a hang.** What is limited is searching, since nobody can say beforehand whether a search ends. **A model is never refused for being large:** work whose amount the input fixes, and the number of questions that a model raises, are not limited by the kernel.
>
> **Each question has one limit on its work.** A question is one thing that an operation cannot go on without, and that its refusal names, however many searches settle it. Its parts share the limit, and two questions share none. A spent limit ends the operation, and nothing in it goes on another way, so a limit decides whether there is an answer and never which. A bound at which a search turns to another way is a **try**, fixed as a construction's constants are, and no work factor reaches it.
>
> **Work is counted in what is computed**, so that a limit stands for time to about an order of magnitude, and never by a clock. What a question is charged is a function of what it was asked: a result kept from before is charged once, by its content, at what it costs from nothing.
>
> **How long a run may take is its caller's to say**, by stopping it or by stating a total. Either leaves the run unfinished and refuses nothing.
>
> *Today's means:* interval operations and margins, each at a weight, and a least charge for each round; one constant for every question, times one factor that the call states and the document does not record.

The paragraph that tells a reached limit from a stall stays as it is.

**Confidence.** No absorption, and tries without a factor: sure. A total should not refuse: likely, subject to the first row of the table. Charging by content: likely, not built. The size: unsure.
