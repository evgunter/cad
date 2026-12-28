---
id: work-is-counted-in-one-unit-where-it-is-done
kind: unit
title: Work is counted in one unit where it is done, a kept result charged once by its content, and the count reports and refuses nothing yet
status: dispatched
opened: 2026-12-28
priority: P1
cost: H
---

The first unit of `docs/DESIGN.md` `[failure]` as Ev approved it (PR 11000, 2026-12-28).
It carries no cap: until the count of a question depends on the question alone, it may only
report.

**Done when:**

- `geom_core` counts work where it is done: one for an operation on intervals, two for a test
  of a number against the tolerance, at least one for each round of a search. No search states
  its own count.
- An outermost search opens a question, and what it asks on the way is counted in it. Parts
  that run in parallel are counted to the same number in any schedule.
- A kept result is charged once in a question, known by its content, at what it costs from
  nothing: an entry holds its own work and the list of the entries that it read. Every store of
  kept results goes through one door that charges, `bern_weights`
  (`geom-core/src/spline/compose.rs`) and `large_weights` among them, and a gate finds a
  store that does not.
- Readings held on curves and surfaces are known by content. Today two equal surfaces built
  apart are two entries.
- A test asks the same questions with the stores full and empty, and the counts are equal.
- What is handed down has room for the caller's stop beside the factor, so that a stop inside
  an operation
  (`work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`) needs no
  second pass over the signatures.
- **What it costs is measured**, in time and in memory, on the suites, the tour and the loft
  turned by 0.6: the count alone, and the lists. The count alone slowed four tests by 0.6 to
  8%. If the lists are dear, stop and say so: Ev was promised to hear of it before anything
  is changed.

**Where to start:** the scratch recorder on `scalar/what-a-step-costs` (`stepcost/REPORT.md`,
`REPORT-2.md`), which counted all of this and is not for merging; the designers' reports
(`briefs/fork-cap-unit/` on `scalar/briefs`).

## Design note (2026-12-28)

**The count.** Each thread has one number that only grows. An interval operation adds one, in
`interval-transcendentals` itself, whose arithmetic nothing in the kernel can go round. A test
against the tolerance adds two, in `geom_core`'s one classification. Code that works never
reads it: a *tally* reads it when it opens and when it closes, and the difference is its work.
- *Not in `geom_core`'s `Interval`*: `mesh` and parts of `Interval` use the backend directly.
- *Not an argument*: arithmetic has no parameter to carry one. An allowance is one, since it
  can change what a function returns. The count cannot.

**A tally** holds its own work and the kept results that it read, each once. There are three:
- **A question.** `work::Search::open(name)` stands at the head of every loop that is a search.
  With no question open on the thread it opens one, and otherwise it belongs to the one that
  is open. `round()` adds one at each round, whatever the round did: "one if it did nothing"
  would turn on what was charged before. The name is the outermost search's.
- **A kept result being worked out.** It starts a tally of its own, as if nothing were open
  around it, so what it records is the same whoever asked first. Its work is taken out of the
  tally around it, which then reads it as it would read a held one.
- **A parallel job.** `k_stats::Spawner` starts one for each job, and it knows whether a
  question was open where the job was asked for. The running thread's own tally is set aside
  for the job, so stolen work goes to its asker. The asker takes the jobs in slot order. Sums
  and sets do not depend on the schedule, so neither does the count.

**An entry** is a kept result's own work, the entries that it read directly, the questions that
it opened, and an identity. A question that reads one charges its own work and that of every
entry below it that the question has not charged yet. An entry holds its children by `Arc`:
numbers only, so a store that drops a value drops it. One that counted nothing and read
nothing is no entry, and a hit on it costs nothing.
- *Not one number for an entry* (own and all below): two that share a third charge it twice,
  up to 1.8 times over (REPORT-2, point 1).
- *Not every hit charged*: 34 times over at the worst.

**What tells two entries apart** is the function that was kept and the whole input that it
reads, written as words (a number is its bits) and held as a 128-bit digest. It is worked out
on a miss that counted something, and never on a hit. A collision, at some 2^-64 for the life
of a process, would miscount and could not change a value. *Not the object*: two equal
surfaces built apart are one entry. For a cell that lives and dies inside one operation (a
box list, a face's cover) the entry is the cell: writing out a body as its key would cost more
than many of the readings, and no history can decide whether such a cell is one or two.

**The one door** is `work::Held<V>`: a kept value with its entry. `Held::make` works a value
out under a tally, `read()` is the only way to the value, and it charges. A store holds `Held`s
and is otherwise as it was: `geom-brep`'s `Memo`, `geom`'s `session_memo` and `Table`, the
degree tables. A cell that needs none says why at its definition, `// kept: CLASS — REASON`
(it counts nothing; it never outlives one question; tests alone), and a gate reads every
`OnceLock`, `OnceCell`, lazy cell, `thread_local!` and static lock of the five covered crates.
Its blind spot is a plain map passed by `&mut`, which I sweep by hand.

**What is handed down.** `WorkAllowance` gets a lifetime, `WorkAllowance<'a>`, and stays
`Copy`: the stop enters it later as a borrowed reference, and no signature moves. An `Arc`
would end `Copy` and touch every call.

**What the next unit gets.** A question charges as it reads, so a cap can be asked at each
round. An entry lists the questions that it opened with their counts, so one kept at a factor
of 4 can be refused at 1 as working it out would be: without that, whether a kept result's own
search is answered would turn on history. *For that unit to settle*: jobs of one question do
not see one another's work while they run, so where a cap stops them is not where it would
stop a serial run, though whether it is reached is the same.

**Cost, as expected; each is measured before the last stores move.** The count alone: one
thread-local add for an operation, 0.6 to 8% on the scratch branch with allocations counted
too. A hit: one lookup of a digest. A miss: one digest of the input. Memory: some 100 bytes an
entry and 8 for each that it read.

**The ratified text settles all that this builds.** One reading of it is mine: "known by its
content" is met for an operation's own cell by the cell, as above.

**The cut**, if one PR is too large: first the count, questions, jobs, the door, and the stores
that outlive an operation (the degree tables, the memos, the readings on curves and surfaces),
with the full-and-empty test and the gate, whose list of cells still to read only falls. Then
the cells inside operations. The first is right by itself: a count is then the same whatever
an earlier *operation* asked.
