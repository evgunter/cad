# Scripts of the review of PR 10431

- `tables.sh` takes the cost, area, Boolean and bit-identity tables again (usage at its top).
  - D1: `tables.sh area <importer> ell,11,1,1,1 ell,21,1,1,1 ell,25,1,1,1 ell,29,1,1,1 ell,57,1,1,1`.
    The true volume is 0.4727997174 and the true area about 6.346.
  - D2: `tables.sh cost <importer> ell,64,1,1,1 ell,2,64,1,1 ell,18,18,1,1 ell,29,29,1,1 ell,40,40,1,1 ell,64,64,1,1`.
  - d1: `ell,7,7,1,1 ell,11,2,1,1 ell,11,11,1,1 ell,8,8,4,4`, both importers in alternation.
  - d2: `tables.sh bool <importer> ell,11,1,1,1 ell,21,1,1,1 ell,29,1,1,1`.
- `rv_bounds.rs` and `check_bounds.py`: a geom-brep example that prints curve bounds (patch
  bounds with any argument), and their check against exact rationals.
- `rv_fuzz.rs`: a geom-brep example, `rv_fuzz <cases> <degrees> [seed]`, the lost-meeting fuzz.
