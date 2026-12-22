# Unit brief (re-scope): a composite end's meeting is `cross`'s answer, with its run as the allowance

You stopped on `scalar/a-recorded-end-reads-its-run`, and you were right to. This brief re-scopes the unit along the route your 2026-12-22 measurement found.

**Branch.** Cut `scalar/a-recorded-end-is-crosss-meeting` from current `origin/main`, after a fetch, and open its PR against `main`.
- Leave `scalar/a-recorded-end-reads-its-run` as it stands, as the record of the route that main ruled out. Do not merge it in.
- Lift from it only what still serves, such as rows or measurements, and say in the PR body what you lifted.

**Rows.** As before:
- the P1 row `a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run`, with your dated section;
- the riding row `three-readers-hold-three-rules-for-a-window-at-an-end`.

The orchestrator edits both headers at state-sync.

## The rule you build to

Two texts settle it; read both:
- **DL5.2** (`crates/geom-core/README.md`, PR 9181): a decision about where a crossing's root stands against an end is asked of the model. "Where the model puts the two within the band of each other, the root and the feature are one meeting, which is the answer and where the body is split."
- **`crates/geom-brep/README.md`** (PR 9688): "What an end owns is `cross`'s answer". The vertex's record only agrees with it (`ends_agree`).

Your measurement: at the 9249 stops (ε 1e-9) and the 1e-12 stops 10 and 100 bands past the root, the walk's end reads ON, and the run is the end's monotone piece, holding one root. So that root is the end's meeting, and `cross` gives it, with the run as its allowance, as `OnSpan::Joined` gives one.

## The final state

1. **The composite walk answers that end's meeting.** In `curve_face/composite/walk.rs` (`near_end`/`past_the_end`), an end the walk reads ON whose run holds the one root is answered as the end's meeting, carrying the run as its allowance. It no longer refuses on the continuation's reach in the gap or on a `Tangency` stretch. Name each arm you change, and what each refused before.
2. **`edge_roots` is unchanged.** It reads the answer through `ends_agree` as main has it. If it cannot, stop and report.
3. **Every reader of that answer** decides for every candidate in the allowance, or refuses typed. No reader reads the end at a point.

**Done when:**
- the row 9249 pins as a refusal (`edge_roots` at a recorded stop near a shallow crossing, ε 1e-9) answers the end's meeting with its run carried;
- a mutant that drops the allowance (a point meeting) reds a row at ε 1e-12 whose root is past the band inside the span;
- the riding row is read against 9688. `departure` and `region::landings`' gate either call `ends_agree` or say at their own site why their question differs, each pinned by a row a dropped call turns red. Or the row is closed with that reading, if 9688 already answered it.

## Keep out of SPLICE's open question

`[ev]` PR 9733 (SPLICE, C5) asks Ev what happens to an end the band reads in its **gap** (more than ε and at most Kε off the surface) when its stretch's one meeting is farther than the escalation width. Read the PR and its comments.
- This unit changes nothing for an end in the gap. Such an end keeps today's answer.
- Your case is an end the walk reads ON, within ε.

If your change cannot avoid deciding a gap end, stop and report.

## Coupled lanes

The ground is SPLICE's (`crates/geom-brep/src/curve_face/*`; its last walk changes were `a22cb59d934` and `ed0165e705d`, 2026-12-17). Shared ground is expected:
- run `scripts/work.py territory` on your branch;
- announce the seam in the PR body.

The orchestrator has noted the seam on SPLICE's log. The other lanes:
- ONEROUND `[ev]` PR 9580 edits `walk.rs`'s `slope_lever` doc and constant. Merge on a conflict.
- SCALAR's trim lane (`scalar/a-crossings-trim-side-is-asked-of-the-curve-against-the-edge`) works on `face_reading`/`reduce`/`contain`, not the walk.

**Review tier.** DUAL, letter M, sequential, as before.
