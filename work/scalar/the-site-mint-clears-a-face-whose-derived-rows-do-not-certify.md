---
id: the-site-mint-clears-a-face-whose-derived-rows-do-not-certify
kind: issue
title: The site mint stores no rows on a face whose derived rows' certificate refuses, so the refusal waits for the finish
status: open
opened: 2026-12-13
priority: P3
cost: E
parent: a-certificates-verdict-selects-what-is-built-at-three-sites
---

Found by the sweep of `a-certificates-verdict-selects-what-is-built-at-three-sites` (2026-12-13), on base `3220734c9`.

`crates/topo/src/pcurves/site.rs` `site_rows`, at its end: `match certify_walked(derived, chart.surface(), band, None) { Ok(rows) => Ok(SiteRows::Mint { .. }), Err(_) => Ok(SiteRows::Clear(every_half())) }`. A face whose derived rows' certificate refuses is left with no rows instead of minted, and the refusal is dropped there; its doc (`site_rows`, "a certification that refuses") calls this C4's licence for a door to drop rows mid-surgery, with the finish completing or refusing the face.

So a certificate's verdict selects what the body holds after the door (rows, or none), though the refusal is met again where the finish re-mints the face. Whether that deferral is DL5.3's case or C4's is the question; if DL5.3's, the site mint would refuse with the certificate's finding (or the door keep it to hand the finish). Not counted: no test was instrumented at this site.
