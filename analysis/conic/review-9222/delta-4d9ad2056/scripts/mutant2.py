#!/usr/bin/env python3
"""apply one named mutant at 4d9ad2056 (reviewer scratch, delta read of PR 9222)."""
import sys
ROOT = '/home/user/cad/'
G='crates/geom/src/curves/on_carrier.rs'; A='crates/geom/src/azimuth.rs'; C='crates/geom-brep/src/chart_singularity.rs'; R='crates/sweep/src/blend/reach.rs'; S='crates/step-import/src/normalize/singularity.rs'
M = {
 'X1': (G, 'clearance: circle_clearance(c, q),', 'clearance: (q - self.eval(near)).norm(),'),
 'X9': (A, '            _ => !geom_core::structure_nonzero(self.length()),\n        }\n    }', '            _ => true,\n        }\n    }'),
 'N5': (A, '(Some(y), Some(x)) => y == 0.0 && x == 0.0,', '(Some(_), Some(_)) => !geom_core::structure_nonzero(self.length()),'),
 'T1': (C, '                Ok(false) => Near::Off,\n                Ok(true) => Near::EveryPoint,', '                Ok(false) => Near::Unsettled,\n                Ok(true) => Near::EveryPoint,'),
 'T2': (C, '    if !(inside(SpanEnd::Start) && inside(SpanEnd::Stop)) {\n        return Near::Off;', '    if !(inside(SpanEnd::Start) && inside(SpanEnd::Stop)) {\n        return Near::Unsettled;'),
 'T3': (C, '    decide_near(t, (e.carrier.eval(t) - x).norm(), band)\n', '    let _ = decide_near(t, (e.carrier.eval(t) - x).norm(), band);\n    Near::Unsettled\n'),
 'E1': (C, '                Ok(true) => Near::EveryPoint,', '                Ok(true) => Near::Off,'),
 'E2': (C, '            Self::Carrier { .. } | Self::EveryPoint { .. } => Refusal::Unsettled,', '            Self::Carrier { .. } => Refusal::Unsettled,\n            Self::EveryPoint { .. } => Refusal::Limit,'),
 'E3': (S, 'Unread::EveryPoint { .. } => vertex_off_its_circle(id),', 'Unread::EveryPoint { .. } => foreign_carrier(id),'),
 'E4': (C, 'Unread::Carrier { .. } | Unread::Loop { .. } | Unread::EveryPoint { .. } => None,', 'Unread::Carrier { .. } | Unread::Loop { .. } => None,\n            Unread::EveryPoint { .. } => Some(Self::SplineSide),'),
 'S1': (R, '        Nearest::Every { .. } => Err(disagrees(\n            at,\n            "a link\'s edge point lies on its trimline or spine circle\'s axis, where every point of the circle is its foot",\n        )),', '        Nearest::Every { .. } => Ok(curve.eval(T::zero())),'),
 'U1': (G, '            if self.undirected(q) {', '            if false && self.undirected(q) {'),
 'L1': (G, 'Some(ClosedForm::Line(line)) => Nearest::At(line.param(q)),', 'Some(ClosedForm::Line(line)) => Nearest::At(line.param(q) + near),'),
}
name = sys.argv[1]
path, old, new = M[name]
s = open(ROOT + path).read()
assert s.count(old) == 1, (name, s.count(old))
open(ROOT + path, 'w').write(s.replace(old, new))
print('applied', name, path)
