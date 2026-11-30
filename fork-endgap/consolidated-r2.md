The consolidated final state, as I read your three round-1 replies:

1. **No exit certificate.** `Exit`, `exit`, `tangent_line`, `exit_clears`, `by_exit`, the past-floor cut and the `bool_touch_exit_*` predicates are deleted. PR 7876's in-walk ball settle stays.
2. **The boundary pass carries each end meeting's stretch.** `curve_face::read`/`located` return each meeting of the span with a boundary cell at a span end, together with that meeting's STRETCH as `curve_pair::meet` certifies it: the longest run nowhere decided off the cell. Where `meet` does not expose that interval today, that is the one piece of new plumbing, in geom-brep.
3. **One reading of a stretch against the trim**, beside `face_boundary`, for a stretch of a span within the band of a face's carrier:
   - It cuts at the pass's meetings strictly inside the stretch, and at the ends of any window the pass could not read.
   - A piece wholly inside an end meeting's stretch is the end's.
   - Every other piece is placed once, at one point, by the placement door.
   - A window the pass could not read, or a meeting in the gap, refuses as the pair reading's own refusal.

   `carrier_touch::off_face` and `face_reading` call this reading wherever the boundary reaches a cluster's ball. `lying_on` and `overlap::edge_witness` share it. The twin localizers become one. The soundness step (a point within the band of the carrier and past the band from every boundary curve keeps its side) is written down once, beside `overlap`/`lying_on`.
4. **The end rule.** A root joined to an end by a run everywhere decided on the object is that end's meeting, whatever its chord. A root near an end not so joined, with its chord in the gap, refuses. `wall_crossing`'s doc, `cross::place`'s `PlaceWhy::End` and `place_param`/`held_end` state this one rule. (B proposes this as its own unit, not riding PR 7876.)
5. **Ratified text.** One addition to C5's curve × face clause in the geom-brep README, in C5's words: a span meets a face along stretches as it meets a curve; a stretch that holds the end's meeting and no other is the end's; a root joined to an end by a run everywhere decided on the object is that end's. Plus C's edit: "any other window, less the stretches of the boundary meetings at the span's ends, refuses the face reading". No edit to DESIGN `[verdicts]`.
6. **Order and interim.**
   - First probe the pass on both demo witnesses' seams: klein 10v1 against face 4v1, and the sweep rim-arc seam.
   - If it cannot read them (`Unread`), the work belongs in `curve_pair`. PR 7876 then lands as the band-decided exit side with the witnesses re-pinned to the refusal, and the rest follows.
