# PR 8994 first-round adjudicated union (fix pass ran off this)
Round-1 frozen head d9d5a7e59f. Fix-pass head cc4635bb4c.
Round-1 probe branches (both reviews are in, so both are open to you):
  band/line-contact-review-8a7b66, band/line-contact-review-fbd40f

MAJOR A. Another contact's record is consumed: open/contact.rs rest_of returns the first rest face; the support's fate is Divided{pieces:[held]}. Order-dependent on a shared plane support (two rods on one plate).
MAJOR B. Seam placement decides the build: the foot is sought only on one support face's rims. Rod on plate with seam at -pi/2+0.3 refuses; rod in bore with seams at pi/2 refuses.
MINOR 1. The ContactCapRing area goes through Margin::of (the metres door), on a vertex-chord polygon loop_turn. It escalates at 0.3mm tubes and gives BodyNotIntact at 1e-4 scale. The recourse is wrong for in-band.
MINOR 2. Two contacts sharing a piece in one request refuse defect-class or UnsupportedGeometry (stale plan off source).
MINOR 3. touch_line does not check parallel axes; end_point divides on an undecided value; defect conditions are mapped to user-geometry refusals.
MINOR 4. Narrowings unfiled: unequal-length Ends (the filed issue under-describes it); feature inside the band; mixed-seam kiss with no line record from topo::union; FaceClearance margin about -1.2e-8 as a fixed value on a narrow plate.
STYLE. Local copies of faces_of/loop_of, battery copies (resolve_link restated, Chain::minted, radius_headroom loop). chunks(2) pairing should be [ContactLink;2], crescent u8. The contact refusal names a face. edge_key / Option as the site kind in reach.rs. Stale docs (tags.rs repeated_edge, Caps, step-6 doc, test doc). The block test is loose. O(F*H) whole-body scans in loops. The consumption pin is monotone the wrong way. The orientation doc is long.
