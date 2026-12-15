The case-2 trigger now reads the clearance's OWN verdict. Probe 6c… pushed (log below).
- While the probe records, `lay` stores every polygon side whose `Side::meets` holds the node's box. The displacing edge is that side's edge. Each record is flagged side_only when neither of the side's points lies in the box.
- An unlaid node with no side found is counted separately (no_culprit_unlaid).
- Pass 3 (the check) classifies pass 2's own unlaid nodes and declines nothing. Any trigger found there is reported as a finding.

Refusing cell (tube 0.001, 0.0127 step, State 3), measured with the new reading:
- The same 2 declines (θ 45° and 315°); meshes at 108; the same canonical bytes as before (fedca0278c873b3f).
- The verdict now also attributes 8v1's nodes (rows −45°, 0° and 45°, edges 13v1 and 18v1) as well as 5v1's (135°, 180° and 225°, edges 16v1 and 9v3). The point-only reading had seen only 5v1's.
- All the records are case 2; side_only = 0; no_culprit_unlaid = 0.
- Pass 3: 0 new triggers.

So on this cell the approximation was empty in outcome (the same declines), but it had missed attributions on one face. The ci set and pole map under the verdict reading, the controls and the sweeps (both with LANE_REV, the gap log and the check pass) have restarted on this binary. The earlier C2 ci and pole-map figures (zero records) came from the point-only build and will be re-read on this one.
