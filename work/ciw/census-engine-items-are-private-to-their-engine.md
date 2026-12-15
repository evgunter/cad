---
id: census-engine-items-are-private-to-their-engine
kind: unit
title: topo's engine items are private to their engine, and engine-leaves is deleted
status: open
opened: 2026-12-11
priority: P4
cost: X
points: 12
design: true
refs: [8965]
---

**The question (Ev, PR 8965 Q7e, asked for an explanation).** `[topo.homes]`
(`crates/topo/README.md`) already rules that an operation's directory
(`boolean/`, `splitting/`) is a leaf: its `pub` items are its doors,
re-exported by `lib.rs`; nothing outside it imports from it, test code
included; neither operation imports the other. Today Rust does not hold
that rule. `boolean` and `splitting` are `pub mod`, so any module of
`topo` can write `crate::boolean::<anything>`, and a grep gate holds the
rule instead: `scripts/gates/engine-leaves.sh` counts every outside
mention of an engine's items, 1,818 of them, and since PR 8966 reds when a
count rises above the merge base's.

**Proposal.** Make Rust's visibility say what the clause says. Each item
inside an engine is declared `pub(in crate::boolean)` (or
`crate::splitting`), visible only inside its own engine; the doors stay
`pub` and are re-exported at the crate root. An outside module, or the
other engine, that names an engine's insides then fails to compile, and
`engine-leaves.sh` is deleted. The rule is unchanged; only its holder
moves from a text count to the compiler. The cost is the move itself:
the 1,818 outside mentions are code that today reaches into an engine and
must move to the engine, go through a door, or become a crate-root
reading (the clause's rule 2). That move is owed under the clause
already; the gate's counts are its list.

**The alternative weighed.** Split each engine into its own crate
(`topo-boolean`, `topo-splitting`). "Neither names the other" becomes a
Cargo fact as well, but the homes the clause names change, and a
crate-root reading both engines share would have to move to a third
crate. The designers leaned to visibility.

**Ev's answer (PR 8990, 2026-12-12): visibility, approved.** "concept is
good; that is an intimidating number of outside mentions, but hey, at
least that'll be something compute-light for your subagents to work on.
(but if it seems like there aren't a few nice patterns to make those go
through instead, we might need to reconsider)". So the unit's first step
is to sort the 1,818 outside mentions by the route each would take
(into the engine, through a door, a crate-root reading) and check that a
few patterns carry most of them. If they do not, the unit goes back to
Ev before any code moves.
