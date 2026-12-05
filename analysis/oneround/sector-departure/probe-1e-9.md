## probe eps 1e-9
### departures: lane, site, carrier, n, old/below (min..max), above/below (min..max)
  ('Interval', 'topo/src/boolean/fate.rs:452', 'circle'): n=8 old/below 1..1 above/below 1..1
  ('Interval', 'topo/src/boolean/fate.rs:452', 'line'): n=309 old/below 1..1 above/below 1..1
  ('Interval', 'topo/src/star/walk.rs:244', 'circle'): n=296 old/below 1..1 above/below 1..1
  ('Interval', 'topo/src/star/walk.rs:244', 'line'): n=1316 old/below 1..1 above/below 1..1
  ('Interval', 'topo/src/validate.rs:9193', 'circle'): n=1560 old/below 0.8889..1 above/below 1..1
  ('Interval', 'topo/src/validate.rs:9193', 'line'): n=628 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/boolean/fate.rs:452', 'circle'): n=1544 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/boolean/fate.rs:452', 'ellipse'): n=208 old/below 1..1 above/below 1..1.035
  ('f64', 'topo/src/boolean/fate.rs:452', 'line'): n=36147 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/boolean/fate.rs:452', 'spiric/spline'): n=1 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/boolean/reduce.rs:2528', 'circle'): n=116 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/boolean/reduce.rs:2528', 'line'): n=4 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/boolean/reduce.rs:2529', 'circle'): n=114 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/boolean/reduce.rs:2529', 'line'): n=6 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/boolean/sectors.rs:5354', 'spiric/spline'): n=1 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/census.rs:9937', 'circle'): n=162 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/census.rs:9937', 'ellipse'): n=24 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/census.rs:9937', 'line'): n=500 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/sector_face.rs:533', 'line'): n=84 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/splitting/neighborhood.rs:434', 'spiric/spline'): n=1 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/star/walk.rs:244', 'circle'): n=33763 old/below 0.8..1 above/below 1..1
  ('f64', 'topo/src/star/walk.rs:244', 'ellipse'): n=638 old/below 1..1.031 above/below 1..1.035
  ('f64', 'topo/src/star/walk.rs:244', 'line'): n=113730 old/below 1..1 above/below 1..1
  ('f64', 'topo/src/validate.rs:9193', 'circle'): n=77180 old/below 0.8..1 above/below 1..1
  ('f64', 'topo/src/validate.rs:9193', 'ellipse'): n=626 old/below 1..1.102 above/below 1..1.114
  ('f64', 'topo/src/validate.rs:9193', 'line'): n=112647 old/below 1..1 above/below 1..1
### per predicate: lane, predicate -> decisions, carriers seen, Between share, old-lever sign moved, straddles
  ('Interval', 'bool_fate_corner'): n=249 carriers=['-', 'line'] between=0 moved=0 straddles=0
  ('Interval', 'bool_fate_corner_bend'): n=54 carriers=['-', 'line'] between=0 moved=0 straddles=0
  ('Interval', 'pinch_corner_after_leaving'): n=1050 carriers=['circle', 'line+circle'] between=0 moved=0 straddles=0
  ('Interval', 'pinch_corner_before_arriving'): n=1050 carriers=['circle', 'line+circle'] between=0 moved=0 straddles=0
  ('Interval', 'pinch_corner_straight'): n=1050 carriers=['circle'] between=0 moved=0 straddles=0
  ('Interval', 'pinch_corner_turn'): n=1050 carriers=['circle', 'line+circle'] between=0 moved=0 straddles=0
  ('Interval', 'pm_census_overlap_corner_after_leaving'): n=24 carriers=['line'] between=0 moved=0 straddles=0
  ('Interval', 'pm_census_overlap_corner_before_arriving'): n=24 carriers=['line'] between=0 moved=0 straddles=0
  ('Interval', 'pm_census_overlap_corner_straight'): n=16 carriers=['line'] between=0 moved=0 straddles=0
  ('Interval', 'pm_census_overlap_corner_turn'): n=24 carriers=['line'] between=0 moved=0 straddles=0
  ('Interval', 'pm_census_wedge_after_leaving'): n=28 carriers=['-'] between=0 moved=0 straddles=0
  ('Interval', 'pm_census_wedge_before_arriving'): n=28 carriers=['-'] between=0 moved=0 straddles=0
  ('Interval', 'pm_census_wedge_straight'): n=18 carriers=['-'] between=0 moved=0 straddles=0
  ('Interval', 'pm_census_wedge_turn'): n=28 carriers=['-'] between=0 moved=0 straddles=0
  ('Interval', 'sector_arm'): n=1439 carriers=['-', 'circle', 'line', 'line+circle'] between=0 moved=0 straddles=0
  ('Interval', 'sector_reflex'): n=1438 carriers=['-', 'circle', 'line', 'line+circle'] between=0 moved=0 straddles=0
  ('Interval', 'sector_straight'): n=938 carriers=['circle', 'line'] between=0 moved=0 straddles=0
  ('f64', 'bool_fate_corner'): n=43104 carriers=['-', 'circle', 'ellipse', 'line', 'line+circle', 'line+ellipse'] between=373 moved=0 straddles=1
  ('f64', 'bool_fate_corner_bend'): n=9284 carriers=['-', 'circle', 'ellipse', 'line', 'line+circle'] between=53 moved=0 straddles=1
  ('f64', 'bool_sector_partner_tilt'): n=206 carriers=['line'] between=0 moved=0 straddles=0
  ('f64', 'bool_sector_within'): n=354 carriers=['line'] between=0 moved=0 straddles=0
  ('f64', 'pinch_corner_after_leaving'): n=58410 carriers=['-', 'circle', 'circle+ellipse', 'ellipse', 'line', 'line+circle', 'line+ellipse'] between=718 moved=0 straddles=1
  ('f64', 'pinch_corner_before_arriving'): n=58213 carriers=['-', 'circle', 'circle+ellipse', 'ellipse', 'line', 'line+circle', 'line+ellipse'] between=718 moved=0 straddles=0
  ('f64', 'pinch_corner_bend'): n=379 carriers=['line'] between=0 moved=0 straddles=0
  ('f64', 'pinch_corner_straight'): n=58623 carriers=['-', 'circle', 'circle+ellipse', 'ellipse', 'line', 'line+circle', 'line+ellipse'] between=1394 moved=0 straddles=0
  ('f64', 'pinch_corner_turn'): n=58023 carriers=['-', 'circle', 'circle+ellipse', 'ellipse', 'line', 'line+circle', 'line+ellipse'] between=816 moved=0 straddles=0
  ('f64', 'pm_census_overlap_corner_after_leaving'): n=112426 carriers=['-', 'circle', 'line', 'line+circle'] between=0 moved=0 straddles=0
  ('f64', 'pm_census_overlap_corner_before_arriving'): n=80880 carriers=['-', 'circle', 'line', 'line+circle'] between=0 moved=0 straddles=0
  ('f64', 'pm_census_overlap_corner_bend'): n=59461 carriers=['-', 'circle', 'line', 'line+circle'] between=0 moved=0 straddles=0
  ('f64', 'pm_census_overlap_corner_straight'): n=100127 carriers=['-', 'circle', 'line', 'line+circle'] between=0 moved=0 straddles=0
  ('f64', 'pm_census_overlap_corner_turn'): n=51765 carriers=['-', 'circle', 'line', 'line+circle'] between=0 moved=0 straddles=0
  ('f64', 'pm_census_wedge_after_leaving'): n=9053 carriers=['-'] between=0 moved=0 straddles=0
  ('f64', 'pm_census_wedge_before_arriving'): n=7955 carriers=['-'] between=0 moved=0 straddles=0
  ('f64', 'pm_census_wedge_straight'): n=5622 carriers=['-'] between=0 moved=0 straddles=0
  ('f64', 'pm_census_wedge_turn'): n=7955 carriers=['-'] between=0 moved=0 straddles=0
  ('f64', 'sector_apex_tilt'): n=1147 carriers=['-', 'line'] between=0 moved=0 straddles=0
  ('f64', 'sector_apex_window'): n=3865 carriers=['-', 'line'] between=0 moved=0 straddles=0
  ('f64', 'sector_arm'): n=117459 carriers=['-', 'circle', 'ellipse', 'line', 'line+circle', 'line+ellipse'] between=354 moved=0 straddles=0
  ('f64', 'sector_reflex'): n=117137 carriers=['-', 'circle', 'ellipse', 'line', 'line+circle', 'line+ellipse'] between=354 moved=0 straddles=0
  ('f64', 'sector_straight'): n=62041 carriers=['-', 'circle', 'ellipse', 'line', 'line+circle'] between=208 moved=0 straddles=0
  ('f64', 'split_cone_corner_after_leaving'): n=278 carriers=['ellipse', 'line', 'line+ellipse'] between=12 moved=0 straddles=0
  ('f64', 'split_cone_corner_before_arriving'): n=228 carriers=['ellipse', 'line', 'line+ellipse'] between=12 moved=0 straddles=0
  ('f64', 'split_cone_corner_bend'): n=100 carriers=['line'] between=0 moved=0 straddles=0
  ('f64', 'split_cone_corner_straight'): n=280 carriers=['ellipse', 'line', 'line+ellipse'] between=40 moved=0 straddles=0
  ('f64', 'split_cone_corner_turn'): n=178 carriers=['line', 'line+ellipse'] between=16 moved=0 straddles=0
### decisions: lane, predicate, carriers, arm, old-sign, below, above, verdict: count
