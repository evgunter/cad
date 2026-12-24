# `docs/prompts/` — text handed to agents, not prose for humans

Everything in this directory is given to an agent **by path**, verbatim and
binding. It is not background reading and it is not a design document.

**The rule: point, never paste.** A dispatch says "read
`docs/prompts/<file>.md` in full before you start"; it does not reproduce the
text. The same goes for a program's plan and its briefs: they say what is
particular to the program and point here for the rest, because a copy does not
change when the rule does.

| file | given to | dispatcher notes |
|---|---|---|
| `reviewer-style-lane.md` | reviewers, alongside the claims to falsify | `docs/REVIEW-STYLE-DISPATCH.md` |
| `implementer-discipline.md` | every implementer lane | `memories/orchestration-model.md` |
| `ci-and-merging.md` | whoever verifies or merges a change: every implementer lane, by `implementer-discipline.md` §2, and every orchestrator | `memories/orchestration-model.md` |
| `designer.md` | the Opus and Fable designers who weigh a design fork before it goes to Ev | `memories/orchestration-model.md`, `docs/DESIGN-FORK-PROTOCOL.md` |
| `ev-pr.md` | whoever writes an `[ev]` PR, the orchestrator included; designers keep it in mind | "Asking Ev" in `CLAUDE.md` |

**Scope: repo-general prompts only.** A program whose specs carry their own
standing brief lines keeps them there.
