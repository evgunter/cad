# Review A: tie bar, per places_line call (MEASUREMENT ONLY)

`REVA_ALL=1 SRP_BAR="tie bar"` on `tmp_srp_posed_census` (dev, opt-level 1).
strip_slack = distance of O's end reading inside vc on the strip side (negative = past vc).

| ask | verdict | calls | placed | new-only | step straddles 0 | min strip slack (new-only) | refused by a strip-side miss (range) |
|---|---|---|---|---|---|---|---|
| T∪P as built | Refused | 162 | 89 | 0 | - | - | 73 (-1.7e-16 .. -5.6e-17) |
| T∪P turned | Embedded | 1117 | 1117 | 1117 | 1117 | +2.2e-16 (vc width 3.2e-15) | 0 |
| T∪P mirrored | Refused | 1156 | 1010 | 1010 | 1010 | 0.0 | 60 (-1.7e-16) |
| T∪P 100 out | Refused | 653 | 0 | 0 | - | - | 500 (-2.6e-15 .. -6.7e-16) |
| T∖P as built | Refused | 79 | 0 | 0 | - | - | 79 |
| T∖P turned | Embedded | 975 | 975 | 975 | 975 | +2.2e-16 | 0 |
| T∖P mirrored | Refused | 1040 | 957 | 957 | 957 | +1.1e-16 | 83 (-1.7e-16) |
P∪T reads as T∪P. No placed stop has O's end past vc in any pose; no stop the old rule placed is refused (lost = 0).
The lane's 6186 = turned 3209 + mirrored 2977.
