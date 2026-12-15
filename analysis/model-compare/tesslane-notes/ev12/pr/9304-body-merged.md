## Decided

Ev approved this on 2026-12-15, on this PR: "other than that, looks great! … you can merge after those edits". The edits were two cuts, both made in the last commit: `ev-pr.md`'s opening sentence saying that a designer reads it too, and the clause in `memories/orchestration-model.md` saying that the designers' reports are not pasted into the body, which denied a rule that nothing states any more.

Ev's four earlier comments of that day are also in: the rule that each designer's report goes into an `[ev]` PR's body verbatim is dropped; a designer's report is for the orchestrator and need not follow this file's form; the file says "unless you know otherwise, assume Ev has not seen…"; and no prompt mentions Ev's phone.

Below is the decision document as Ev read it, so "you" is Ev.

**The proposal in one sentence.** One file says how anything that asks you for a decision is written: the agent asks about the rule behind a change, not about a detail of it, and gives each decision the same five things in the same order.

**The setting.** You asked for this file on this PR on 2026-12-14, having asked on PR 8761 for a note about diagrams, which this PR first held on its own. Until now the guidance on writing to you sat in two places. `memories/ev-profile.md` said an `[ev]` PR is a decision document and held the diagram note. `docs/prompts/designer.md` told a designer (an agent that weighs a design fork before it reaches you) to define its terms. Nothing told the orchestrator, who writes the PR body, to lead with the rule, tie it to a design principle, or weigh it against the alternatives.

**What the file says.** It opens with its own principle: you decide from the PR alone, and unless the agent knows otherwise it assumes you know `docs/DESIGN.md` but have not seen the session, so what reaches you is a question of design with its reasons. Then:

- **What to ask.** The rule, not the detail: a constant, a guard or one case follows as today's means of meeting the rule. Only what needs you. One numbered question per decision.
- **What each decision carries**, in order: the proposal as one plain sentence; the setting, with any earlier ruling quoted; the design principle it follows from (and a new principle proposed only rarely); why it is right as a final state; every coherent alternative and why it lost.
- **How it reads.** Every term defined; every step of an argument on the page; a sketch where one is quicker than the words (the note you asked for on PR 8761, unchanged); a worked example where the case is subtle; evidence behind one pointer.
- **The diff, keeping the body current, and six questions to read the body against before opening it.**

**Why one file.** An agent about to open an `[ev]` PR now has one thing to read, and `CLAUDE.md`'s "Asking Ev" tells it to read that in full first. The guidance had been split between a memory and a designer's prompt, and each reader got only its own half.

**Where the file goes past Ev's words.** Each of these comes from Ev's comments on earlier PRs:

1. *Ask only what needs you.* A choice that is easy to change later and whose consequences are plain to see is the agent's to make and log (your answer on PR 8205).
2. *The cost of getting there is not a reason.* Churn or a migration argues neither for nor against a final state, since nothing is deployed (PR 8497).
3. *The plain sentence comes before the design principle.* You said to lead with the general principle behind the change. The opening sentence is that rule in plain words; the `DESIGN.md` clause it follows from comes third, after the setting, because it cannot be judged before the setting is known.
4. *"How it reads" covers anything written for you*, not only an `[ev]` PR, so the diagram note keeps the wider reach you gave it.

**Alternatives for where it lives** (the file is easy to move):

- *A section of `CLAUDE.md`.* Every agent would pay for it in every session, and most never open an `[ev]` PR.
- *A memory under `memories/`.* Designers are not handed memories, and the body is written from their reports.
- *`docs/prompts/` (chosen).* It is the directory of text handed to agents by path and binding on them, and a designer's prompt can point at a file there.

## What else changes

- `CLAUDE.md`, "Asking Ev": the pointer to the memory becomes "read `docs/prompts/ev-pr.md` in full before you open or rewrite one".
- `memories/ev-profile.md`: its two paragraphs on PR writing move into the file, and one pointer stays.
- `docs/prompts/designer.md`: its section on the report is rewritten (see the next two bullets).
- `docs/prompts/README.md`: a row for the file.
- **The designers' reports are no longer pasted into the PR body.** The rule stood in four places, and all four change so that none contradicts another:
  - `memories/orchestration-model.md`: the body is one decision document that the orchestrator writes from the designers' reconciled recommendation. Where they split, the body states each position by its label (A, B) with its argument. The reports stay with the fork's record on its analysis branch.
  - `docs/prompts/designer.md`: the report is for the orchestrator. It was two sections, one "forwarded to Ev as written".
  - `docs/DESIGN-FORK-PROTOCOL.md`, rules 2 and 8: "its `For Ev` section goes in the PR" becomes "the PR states its position".
  - Unchanged: nothing you read before deciding says which model recommended what. That is now the orchestrator's rule alone.
- **A designer's report is for the orchestrator** (your third comment of 2026-12-15). `docs/prompts/designer.md` now says: read `ev-pr.md` and keep it in mind, because the orchestrator will need the answers it asks for, but the report need not follow its form. The instruction to a designer not to name its model is removed. The prompts index says the same.
- **No mention of your phone** (your fourth comment). The only one was in `docs/prompts/designer.md` ("Ev reads it on a phone, so lead with the decision"), and it is gone. Both files now give the reason you gave: you should not have to read into the body to work out why a choice was made, so each decision's reason stands with it at the top.

## Evidence

The comments each rule answers, by kind and PR number, are in one entry of `work/tesslane/log.md` on this branch ("Where `docs/prompts/ev-pr.md` comes from"). The entry after it records the dropped rule.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
