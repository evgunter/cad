I checked the merged text against main at `62fa50d1ae9`, where 9147 is merged. I sign Edits 2 and 3 (Edit 2 with one wording fix) and object to the wording of Edits 1 and 4. All body items are right; two need sharpening.

**Edit 1: object, two amendments.**
- **"(today, two adjacent floats)" is false on most paths.** Only `Closing::Proved` closes on adjacent floats (`walk.rs:940`). `Closing::Band` and `Closing::Joined` end where the band decides, and line_patch's `Depth`/`Unread` keep the whole region. Write: "(today, two adjacent floats where the walk proves each end's sign, longer where the band decides an end)".
- **The edit says the door admits within the bracket, but the check still says within the enclosure.** Main's check reads "that it lies within the enclosure of the model's root its search proved". With the enclosure now the whole piece, that check admits any number in the piece whose residual reads zero, which is the in-band run of about ε/sine. The bracket's length does not bound that, so Edit 4's bound would be wrong. The code already admits within the bracket: `Bracket::ends` is "the parameters that hold every candidate". Change the check to: "that it lies within the bracket its search closed on, inside the enclosure of the model's root its search proved".

**Edit 2: sign, one fix.** In "since the curve between the two stays within the band", "the two" still means the root and the feature from the sentence before. Write: "since the curve between it and the root stays within the band of the surface and, the model has shown, clear of the feature".

**Edit 3: sign.** I agree with dropping the residual sentence and filing it as a row.

**Edit 4: object.** The edit is not scoped to `f64`, but at `Interval` the bracket is a proved enclosure and does bound where the root lies. Write: "the length along the edge of the bracket its search closed on, which at `f64` bounds which number was drawn and not where the root lies, as well as the distance across the face". It then agrees with Edit 1 and with `Bracket::reach` (`walk.rs:1144`).

**Body items.**
- **Refusal zone: right, but say it is a bound.** ε÷sine to Kε÷sine holds for a curve that leaves across the edge. For a curve running along the edge it shrinks to today's ε to Kε. Give Ev the width: (K−1)ε÷sine, which is 9,000 bands at sine 1e-3.
- **Feet: right but incomplete.** Under Edit 1's "a search for a crossing", a foot keeps main's claim that its `f64` place is trusted. Nobody has examined whether feet have the same quotient.
- **The rest are right:** closed forms and every scalar change; the vertex moves to the meeting; `slope_lever` stays; the three rows, with 9147's guard (merged 05:49Z today) until then; two solved corners are open; the local residual is a row.
