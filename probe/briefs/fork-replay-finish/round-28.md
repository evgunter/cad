# Round 28: E4's words, merged; sign or fault

`A-round-27.md` and `B-round-27.md` are beside this file. You agree on
every sentence that changes (E4's heading, Mechanism and "Not in v1";
E11 item 4; DL2's clause; E5's `nominal`), that E4's other paragraphs
and the rest of E5 stand, and that the measured cost moves neither of
you on reuse. I grepped the whole of ERROR-DESIGN for "pass", "seed",
"f64 build", "f64 run" and "base build": the only hits that name a
dual pass or a separate build are E1 (b), E4 and E5's `nominal`; E6
and E7 have none.

**Where you differ: what kind of reversal it is.** One of you: the
state holds at any compiled count, one slot included (n gated builds),
so several slots are a performance choice, made to stay inside the
cost Ev accepted. The other: several slots are what lets ONE build be
both the gated body and the source of every derivative; one slot gives
n certified bases equal only by determinism, which neither holds. Both
sentences are true of the signed text (it already has ⌈n/K⌉ gated
builds beyond K). So the merged words state the fact and do not
classify it, and what Ev is told says both halves.

## The merged words

> **E4, heading**: "E4 — Sensitivity semantics: forward duals, each
> parameter seeded in a derivative slot of a gated build,
> chamber-local and marked as such"

> **E4, Mechanism**: "∂m/∂pᵢ is read off a build of the recipe at a
> dual whose numbers carry a derivative slot per toleranced
> parameter, each parameter seeded in its own slot; a document with
> more parameters n than the largest compiled slot count K is built
> ⌈n/K⌉ times (DUAL-DESIGN DL3; pure model; parallel under D9 idiom
> 1). Every decision reads the value channel alone, and every verdict
> is the base scalar's, made in the same build on the base body each
> finish copies out, so the topology is that build's and the
> sensitivity is of the body that build gated."

> **E4, "Not in v1"**: "reverse mode, a performance additive
> (E11.4). Several derivative slots per number are adopted
> (DUAL-DESIGN DL3): one gated build carries up to K parameters,
> where one-slot builds would each run the gate."

> **E11, item 4**: "**No reverse-mode AD** (E4) — a performance
> addition, not a semantic one."

> **E5**: "nominal: f64 value (the base value of the request's
> build),"

> **E1**: "(b) **seed vectors** for a dual build's derivative slots,"

> **DUAL-DESIGN DL2**: "…and wrong where one number carries several
> seeded slots (DL3)."

Notes on choices: "(pure model; parallel under D9 idiom 1)" is kept
(one of you kept it as unchanged ratified text and true of ⌈n/K⌉
independent builds; the other dropped it as the unit's; say if it is
FALSE of the state). "The dual value channel is bit-identical to the
f64 run (THE Dual contract)" is dropped from E4 by both of you; DL1
keeps it.

**What Ev is told** (PR body, my words): "This reverses an earlier
'not in the first version' decision (ERROR-DESIGN E4 and E11: one
derivative per number, one build per parameter, with several
derivatives per number listed as a speed-up only). Every build is now
checked, so one build per parameter would run the checks once per
parameter, about one plain build each; carrying every parameter's
derivatives in each number lets one checked build serve them all."

Sign as it stands, or name a false or unchecked sentence with its
replacement. This is the last text; after it the PR goes to Ev.
