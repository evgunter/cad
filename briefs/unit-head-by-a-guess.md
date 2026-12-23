# A head is guessed, then certified once

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/head-by-a-guess`, from `embed/head-on-any-carrier` at `97333fa7298b30f5006138b1e7b91e1bc576f904` (PR 9999, in review; it sits on `embed/rest-feet-run`). Merge its later heads in as they come. Push only to your branch.

**The cost.** `within_band_from` (`crates/topo/src/clearance/part_distance.rs`) finds a head's end by halving from the whole edge. On a metre-long edge about 27 readings fail before a piece is short enough to pass, and about 50 more halve the piece at the leave down to one rounding. Nearly every one of the 78 is a certified reading that fails. On the demo tour with the rest ask wired, heads are 204 s of a 413 s run that takes 172 s without the ask, and the bar is twice.

**What to build.** The place where a head ends is a choice: any point will do whose head is certified within the level and whose rest starts clear of the band. So:
1. Find a place `t*` cheaply, by plain values with nothing certified, where the edge first stands about `T + (1 - s)(L - T)` from the face: `T` the band's top (10 eps), `L` the head's level (11 eps), `s` about 1/8. Step out from the shared end by doubling, then close in.
2. Certify `[start, t*]` as one piece, by `piece_within` as it is. Where that passes the head ends there, and nothing past it is read.
3. Where it does not, fall back to cutting, from what the guess taught (the piece nearest the start is still short), and stop once the undecided piece is no longer than `s` of the slack `L - T`, since distance to a face moves no faster than the point.

**What must hold.**
- **Soundness rests on nothing new.** Every stretch called head is certified by `piece_within`; a guess only picks which stretch to ask. Say so where the guess is made.
- **The first leave.** An edge may leave, return and leave again. The rest past `t*` is read from below and refuses a return, so no guess hides one. Show it with a row.
- **The rest's room.** What the guess gives up, at most `s` of the slack, must leave the from-below reading beside the head able to decide. Count the pieces the rest spends beside the head before and after, on the slow rows, and choose `s` by that.
- **No head shorter than `T`** where today's is not: a head that ends inside the band is a wrong refusal. Every row on where a head ends keeps its bar, or its bar is argued again from `s`.
- **The guess's distance is to the face as trimmed.** The nearest of the vertices, the edges and the carrier's foot where the foot is in the face. Knowing whether a foot is in the face costs a placement; find the way that asks it least (the certified piece will ask it once in any case), and say what a wrong guess costs.
- Every carrier and every scalar the reading serves, both ends of an edge, an edge that is all head.
- `RunStop` and what the wired ask's refusal says of a head (`short_head`, on `embed/rest-ask-wired`): a head that stops by the guess has reached its leave and is not short.

**Measure**, opt level 1: certified pieces and time a head, before and after, on PR 9999's three bodies and on `path_rows`' faces; then the tour's first 48 bodies with the ask wired. For the wired tree merge `embed/rest-ask-wired`, `embed/trim-error-without-locus` and your branch in a scratch worktree; the lane `session_018u3gVGnEwUXh58bu9CjQEA` has such a tree and can say how it resolved the conflicts. The aim is under a tenth of today's time on heads.

If the measurement says the time is not where I say it is, stop and tell me.

**Rows and mutants.** Where a head ends, in closed form, over the corners, sines and poses `surface_stratum_rows` has; an edge that returns; one level with the face; a guess forced wrong each way (past the leave, inside the band, at the start, not a number), each still right by the fallback. Mutants: the guess taken as head with no certificate; the fallback dropped; the share taken whole.

**Checks** by the common rules, `topo` and `sweep`.

**Report** as `HEAD BY A GUESS READY <head>`. Send `HEAD BY A GUESS DESIGN` first, ten lines, and build without waiting.
