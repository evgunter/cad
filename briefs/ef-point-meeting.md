# ef-point-meeting: decide a minted edge–face point meeting on the carry (HELDRECORDS P1)

The row is `work/heldrecords/a-minted-edge-touching-a-minted-face-at-a-point-lands-with-no-decision.md`. It is on main once state-sync PR 9548 merges, or on branch `heldrecords/state-sync-ef-point` before that. Read it first.

Follow `docs/prompts/implementer-discipline.md` and `briefs/common.md`. Work on the branch `heldrecords/ef-point-meeting`, from origin/main, and open a PR titled `heldrecords: ...`.

**The defect.**
- The carry's landing pass (`crates/topo/src/boolean/records.rs` around :1080-1120) reads an edge–edge pair through `confirm.edges_meet`, and keeps the point. Every other pair goes through `confirm.meets(pair)`, which keeps no point.
- `minted` needs a point (`at_a_point`).
- `minted_meeting` (`crates/topo/src/boolean/ops.rs:6914`) has no edge–face arm.
- So an edge–face point meeting between two minted cells lands with nothing that decides it.

**Do:**
1. Read an edge–face pair on the carry the way edge–edge is read. Use the existing edge–face meeting reader the census confirms with (find it; do not write a second one). It should give Nowhere, Along or InFace, and Point(point, edge parameter). Keep the point as the landing's `meeting`. Mark `minted` when both cells are minted, as edge–edge does.
2. Give `minted_meeting` an edge–face arm. It confirms the point by the same reader at `band`, and refuses `JoinDesync` where the door reads otherwise, as the vertex–edge arm does. It returns a margin that cites a DecisionSite the at-rest gate can read.
   - Coordinate the site's name and shape with EMBEDGATE (session_01BJC3B5VnVPNBUnubXXnFfw). Its gate wants a Decided citation for an edge–face tie, alongside its edge–edge crossing unit (PR 9545, on `embedgate/gate`). Ask it what it reads, by send_message. Do not edit EMBEDGATE's files.
3. **Pins:**
   - A minted edge touching a minted face at one point inside it lands `minted`, with the point, and its record cites the decision. Do this at both ε.
   - Pin the in-band case: it refuses typed.
   - Pin an edge along the face: it is not a point meeting.
4. **Evidence:** the slow set at both ε against the merge base. Report built→refused and refused→built by name, and stop if any built→refused appears. Measure the gate-flip row's count too (`the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build`) if it is cheap: how many of its unbacked meetings are edge–face points.
5. The state-sync goes last in the PR: close the row, and add a log line.

Do not merge. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message, with the head, a line per item, and the measurement.
