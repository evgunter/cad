# What a dual run keeps between steps: round 4 (the owner's reply)

The owner answered `[ev]` PR 8350 (2026-12-06), whose body carried both of your round-3 `For Ev` sections (`A-round-3.md`, `B-round-3.md` beside this file; `git fetch origin boxfinish/briefs`). Read the other's round 3 again first. `docs/prompts/designer.md` binds as before.

**The owner's reply, whole:**

> 1. yes, good catch on this; duals should never have been considered finished
> 2. i'm not sure if i fully see the difference. my comments were like "it's not good if we have something like "here's a dual body, its original body is over there" if that pointer could drift. it is good for there to be one way of bundling a dual with the base into a typed object that is correctly matched by construction and is only produced there"

So decision 1 is settled (a dual body is not finished; no gate at a dual; doors take an operand). On decision 2 the owner has not ruled: the owner does not yet see what separates the two states, and has said what the earlier remarks on PR 5689 meant. That is new input to both of you; the body did not make the difference visible in those terms.

**What to answer.**
1. **Each state in the owner's two sentences**, yours and the other's, as fairly as you can, so the owner can see the difference in one screen. For each: what the typed object bundles; what its "base" is (the body the record's gates finished, or a second computation of that body's numbers); the one place it is produced, and whether anything else can produce one (test code included); what is "correctly matched by construction", what is matched only by determinism, and what is matched by a check (which check, where, failing how); and whether anything in it is "its original body is over there" with a reference that could drift, and what catches the drift.
2. **Does the owner's statement move you**, and why. If neither state as you two described it is what the owner's second sentence asks for, say what state is, as a final state (what is true, what stays possible that should not be, what it costs), and whether it can be built.
3. Your recommendation now, with confidence, and the one thing that would change it.
4. If you both land in one place after this, the exact words for DL3 (what passes between steps) can wait for the next message; say only whether you expect to be able to sign one text.

**What to send back** (≤ 35 lines, `## For Ev` first, unsigned, naming no model and no lane, written to be read on a phone by someone who said they do not yet see the difference; `## For the orchestrator` after). ONE message to the orchestrator with `send_message` (session `session_013QoYWYDafoXFXBkoDoWM5w`).
