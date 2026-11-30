# The problem: a verdict about whole faces, used over faces it was not read over

You are asked to design an answer before it is put to Ev. Read `docs/prompts/designer.md` in full first; it is binding. This statement is a hypothesis: check it against the tree. It names no candidate solutions; the options are yours to find. Work read-only in the worktree you are given (branch `oneround/ev-sector-bound`, level with main as of 2026-11-30); build or run only what you need to check a claim, in a `CARGO_TARGET_DIR` of your own outside the checkout. Do not push, do not post, do not message any session.

## Where this sits

PR 7634 (the branch you are on; `git diff origin/main -- crates/geom-core/README.md`) adds three sentences to "Float rounding". The second: "A verdict on the turn between two directions out of one point, each with its own extent, when used over the part where both run, is levered at the lesser of the two extents' far distances from that point, each read from below and from above. A verdict used over more or less reads the extent it is used over. A direction drawn between them has no extent of its own, and a verdict on it reads the extent it is used over: that same part, or the face the direction lies in." The third: a record whose verdicts all read from one point over one extent may hold that extent's lever; one whose verdicts read from different points, or are used over different extents, holds its region, not a lever.

Ev asked of an earlier wording whether it was invalid for a valid consumer; it was, and the text was changed. On the changed text Ev said (2026-11-24): "this state seems like an improvement, though i'm still not sure if it is fully sound. it can go ahead and we'll see if the reviewers find any issues, i guess."

The design that goes with the text (the decision document is `design.md` beside this file) holds the invariant in types: whatever keeps one of two coincident faces, drops, merges or lumps a face, or treats a face as lying in a plane takes a whole-face verdict in its signature, a type with private fields and one mint, a door that takes the face and levers at its far distance. A corner's neighbourhood Zero is then a different type and cannot be handed in. A unit is building that now (`work/oneround/a-whole-face-verdict-is-minted-only-from-the-face.md`).

## What that unit found, by reading; nothing was built or run

In the n-ary boolean, a pair of faces that an EARLIER operation judged to lie on one carrier enters a later fold step as a given decision the step does not read. `topo::boolean::GivenDecision::{Rest, Continuation}` (in `crates/topo/src/boolean/mod.rs`) is documented as "its class alone, since a step that glues one carrier reads nothing of the carriers", and `given_verdicts` inserts the pair into the step's verified one-carrier set unread. It has two sources: `GlueVerdict::decision()`, the n-ary door's pairwise judgement handed to fold steps (`GlueVerdict::of_rows`, from the deciding operation's coincidence rows); and `nary::tool_parts`, which writes `GivenDecision::Rest` from a carried face-face contact record (`contact::area_record`; its doc: "No step decides a carrier pair of its own"). Both reach `GluedPairs::glued_relation` → `fan::meeting` (`Coincident::Glued`) → the lump (`tables::{surviving_copy, lump_keeps_one, eq15_3_lump}`), `recl`, `vtxfac`, `shell_witness` and `ops`'s one-record act, exactly as a pair the step's own door decided (`carrier_pair::decided_over`, which builds its extent from the two faces' covers).

Two things follow, by the unit's account:

1. With one mint that takes the faces, a given pair has no verdict of the whole-face type in the step that acts on it.
2. A given verdict was read over the faces that were JUDGED, and is used over every accumulation face whose lineage holds one of them (`nary.rs`: `tool_parts`' doc and the fold's doc). After a continuation merge that face can be larger than what the verdict was read over. The three sentences give such a reader no lever: it uses a verdict over more than it was read over.

The same record shape carries a tangency: `GivenDecision::Tangent`'s margin is "the margin the deciding operation read", which a fold step "places against its pieces' faces, deciding nothing of the carriers".

The unit cites the fold's rule as DM4's (FORK-DM4; `docs/INTENT-STAGE3-SPEC.md` names PRs 4527 and 4674 and "DM4's pairwise pass"). Whether "a step decides nothing of the carriers" is ratified text, and in whose words, is for you to find (`designer.md` §2).

## What needs deciding

What a verdict about whole faces is when the faces it is used over are not, or are no longer, the faces it was read over; what a fold may carry from step to step, and what each step owes for what it acts on; and whether any ratified text has to change for that: the three sentences of PR 7634, the lever and consumed-extent bullets they sit in, or the fold's rule.

Check, and say with your confidence: whether the flow is as described; whether a wrong answer is reachable through real doors (a body: e.g. a continuation merge that grows a face past what a given verdict was read over, the grown part standing off the other carrier by more than the band, and a lump that keeps one copy), or what prevents it; and whether the shape recurs elsewhere (a verdict stored in a record and acted on later or elsewhere: contact records, the editor's replay, the census, a split's rule re-read at each vertex, `one_record`'s seam verdict).

## Where to look

`crates/geom-core/README.md` "Float rounding"; `crates/topo/src/boolean/mod.rs` (`GivenDecision`, `GlueVerdict`, `given_verdicts`, `VerifiedGlue`, `GluedPairs`), `boolean/nary.rs`, `boolean/contact.rs`, `boolean/carrier_pair.rs`, `boolean/fan.rs`, `boolean/tables.rs`, `boolean/merge_faces.rs`; `crates/geom-brep/src/extent.rs` (`ConsumedExtent`, `ExtentBall`, `LeverBounds`); `geom_brep::CarrierVerdict`, `CarrierRelation`; `docs/DESIGN.md` and the crate README design pages its companion table lists; `docs/INTENT-STAGE3-SPEC.md` for FORK-DM4; `work/oneround/log.md`, the entries of 2026-11-23 from 20:54Z and of 2026-11-24 from 00:27Z, for how the three sentences were reached; `work/oneround/the-sector-machinerys-defects-found-while-weighing-what-a-bound-holds.md`.

Your report: the two sections `designer.md` §5 asks for, at most 150 lines, written to the file path you are given. Do not name yourself or your model.
