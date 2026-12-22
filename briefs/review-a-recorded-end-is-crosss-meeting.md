# Review brief: PR 9771, an end the composite walk reads on the surface is that end's meeting

- **Unit row:** `work/scalar/a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run.md` (P1). Read its 2026-12-22 dated section. The riding row is `work/scalar/three-readers-hold-three-rules-for-a-window-at-an-end.md`.
- **Implementer brief:** `briefs/a-recorded-end-is-crosss-meeting.md` on `scalar/briefs`, a re-scope of `briefs/a-recorded-end-reads-its-run.md`.
- **The PR:** 9771, branch `scalar/a-recorded-end-is-crosss-meeting`, FROZEN HEAD `139dc4cb93bf4152880d628dafb032fa210b1bee`. Review `git diff origin/main...139dc4cb93b`. The PR body is the author's account.
- **Tier:** DUAL, letter M, sequential. This is the unit's first review, and a FULL one.
- **Hosted CI** on the frozen head: every job green at dispatch, and its `gate ok` summary still queued.
- **Ratified text:**
  - DL5.2 in `crates/geom-core/README.md`, as ruled on `[ev]` PR 9181: the paragraph that begins "Nothing is decided from an admitted proposal…", through "…the reader refuses as unresolved at the band".
  - `crates/geom-brep/README.md`, PR 9688: "What an end owns is `cross`'s answer…", with `ends_agree`.
  - C5's end rule (`crates/geom-brep/README.md`, curve × face, PR 7887).
- **Rows:** put them on your own branch `scalar/review-recorded-end-<your label>` and push. Your commits carry no trailers, and your report names no model.

## Context the PR does not carry

- **SPLICE's `[ev]` PR 9733** (open) asks Ev what an end the band reads in its **gap** is owed: more than ε and at most Kε off the surface. The unit was told to change nothing for such an end. Read 9733's body; do not read its comments dated after this brief's commit.
- **The unit's first route** (`scalar/a-recorded-end-reads-its-run`) had `edge_roots` decide from the vertex's record. PR 9688 ruled that out, and the unit was re-scoped onto the walk. The old branch is a record only, not under review.

## Claims to falsify

1. **An end the walk reads ON is the end's meeting, and its arc holds the model's crossing.** The arc is the run inward plus, outward, the continuation's reach where one brackets, or else the band's escalation (`past_the_end_reach`).
   - Build fixtures with an exact oracle, varying each of these:
     - carriers: a cubic, a torus tangency start, a ring;
     - sines: down to 1e-5;
     - both ends;
     - an end at a knot;
     - an end whose `f` reads exactly zero;
     - ε: 1e-9, 1e-12 and 2e-13;
     - scalar: `f64`, `Interval` and a dual.
   - Find an end meeting whose arc misses the root it stands for, or an end read ON whose run holds two roots.
2. **"ON" is the model's reading, with none of the crossing's sine in it.** `spline_composite_root_on` must decide the end's own distance from the surface. Is there an arm where "ON" is read from a chord, a continuation or a reach, any of which has the sine in it? That is DL5.2's question.
3. **Nothing changed for an end in the gap.** `ROOT_ON` undecided must still refuse over its run in both arms and in `settle`. Find a gap end that now answers a meeting, or a gap end whose answer moved at all.
4. **Every reader of the wider answer decides for every point of the arc, or refuses typed.** The readers:
   - `Place::reach` → `on_surface::reach_of` → the leg and section readers;
   - the span's end rule and the storing door;
   - `settle`'s crease check: is "a run lies inside one Bézier piece" true at every arm that builds one?
   - `edge_roots` / `ends_agree`;
   - `carrier_distance::departure`;
   - `region::landings`' gate.

   A reader that reads the end at a point, where an arc is carried, is a finding.
5. **What moved is what the body says.** Run a differential at head and base:
   - over the topo booleans, the sweep crate and the tour;
   - at ε 1e-9 and 1e-12;
   - report every user-visible verdict that moved.

   Specifically:
   - `ruled_region_rows`' far case now lands where it grazed: is the landing's reach sound?
   - The sweep census's `0.1ε` case now builds: is the body right, by volume and closure against the closed form?
6. **The rows can go red.**
   - Re-run the author's point mutant: arc zero at `walk::end_meeting`.
   - Write one mutant each for the `past_the_end` arm and `near_end`'s zero arm, and say which row reds it.
   - A mutant that stays green is a finding.
7. **The riding row's reading.** Do `departure` and `landings`' gate really ask a question other than "is this window the end's"? Should either call `ends_agree`?
8. **The sweep and its blind spot.** The body names `Span::place_root`'s generic chord, used by every closed-form door, as unswept. Is that a defect of the same class that this unit should have filed, or one that is filed already?
9. **The deviations.**
   - `near_end`'s zero arm was taken into scope.
   - The point mutant was run as a temporary edit rather than kept as a switch.

   Are both sound?

Point the style lane at:
- `Meeting::End`'s arc, no longer optional, against `Bracket::End`'s remaining `None`;
- the new docs at each reader's site that say why it does not call `ends_agree`.
