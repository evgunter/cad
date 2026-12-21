# Second-reviewer record: the rest head's placement (`embed/rest-trim-bound`)

- **Unit:**
  - `cell_region::near_region_lifted`, which places a set of a face's carrier read about a piece;
  - `part_distance::by_projection`, which reads it: a straight part beside a plane face is read by its projection. Row B of the rest head.
- **Tier: dual, letter H** (a concurrent pair on the frozen head). Logged in `work/embed/log.md`, 02:20Z 21 Dec, through PR 9709, merged at 2026-12-21T02:22:10Z, before this draw.
- **Frozen head:** `2b81a56124ae31d063fc8f46d5a6ded96daa8a01`, reported by the lane `session_018u3gVHLGmVCQ6p8Y1P8inq` at 03:28:13Z.
  - Merge base with main: `d96775f6fa` (PR 9669's merge).
  - The lane's checks at the head: fmt, clippy, gates, rustdoc and lint clean; topo ci 5539/5539; sweep ci 3060/3060; the diff's slow rows 69/70.
  - The one red slow row is `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`. It is main's red, filed as `work/embed/main-red-the-recourse-roster-has-no-line-for-9654s-collapsed-side-names.md`.
- **Draw** (2026-12-21T03:30:45Z, `od -An -tu1 -N1 /dev/urandom`, twice):
  - second reviewer: byte **155**, odd, so the second reviewer is Fable (**FF**);
  - blind: byte **99**, odd, so **A = R2**.
- R1 is Fable (`claude-fable-5-2`), as the protocol sets; R2 is Fable by the draw.

## Dispatch (03:33Z)

- PR 9713 opened on `embed/rest-trim-bound` at the frozen head `2b81a56124`.
- The brief is `briefs/review-placement.md` on `embed/w3-briefs` @ `20bde6adcb`.
- Both reviewers were dispatched together, at 03:33:32Z and 03:33:34Z:
  - R1 (Fable): `session_018u3gVJHJhbMvwySVEFVghT`
  - R2 (Fable, by draw): `session_018u3gVFNiniedGGTv54JVM5`

## R1's report (04:06Z)

Saved verbatim in `PR-placement-R1-report.md`. R1 approves with fixes, no MAJOR, and five MINORs:
1. `Near`'s connectivity claim;
2. the stand-down's bound, red at ε = 1e-10;
3. five mutants survive;
4. the author's mutants are undefined;
5. the timings disagree.
