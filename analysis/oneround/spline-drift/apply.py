"""Apply the U2 meter and battery to a tree (base or head). Not committed."""
import sys, os, shutil
root = sys.argv[1]
B = os.path.dirname(os.path.abspath(__file__))
def edit(rel, pairs):
    p = os.path.join(root, rel); s = open(p).read()
    for a, b, *alt in pairs:
        if s.count(a) != 1:
            ok = False
            for a2 in alt:
                if s.count(a2) == 1:
                    s = s.replace(a2, b if not callable(b) else b(a2)); ok = True; break
            assert ok, (rel, a)
        else:
            s = s.replace(a, b if not callable(b) else b(a))
    open(p, 'w').write(s)
METER = '''
/// U2 METER (not product code).
#[allow(dead_code)]
pub(crate) fn u2_meter(site: &str, verdict: String) {
    use std::io::Write;
    let Some(path) = std::env::var_os("U2_METER") else { return };
    let v = verdict.split(|c: char| c == '(' || c == '{' || c == ' ').take(2).collect::<Vec<_>>().join(":");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{site}\\t{v}");
    }
}
'''
# topo
p = os.path.join(root, 'crates/topo/src/spline_region.rs'); s = open(p).read()
if s.count('        match cell.floor(q).decide(SPLINE_REGION_CARRIER, band) {') == 1:
    edit('crates/topo/src/spline_region.rs', [('        match cell.floor(q).decide(SPLINE_REGION_CARRIER, band) {',
      '        match { let r = cell.floor(q).decide(SPLINE_REGION_CARRIER, band); crate::spline_trim::u2_meter("carrier-floor", format!("{r:?}")); r } {')])
s = open(p).read()
if s.count('match { let r') == 0:
    edit('crates/topo/src/spline_region.rs', [('        match decide(SPLINE_REGION_CARRIER, cell.floor(q), band) {',
      '        match { let r = decide(SPLINE_REGION_CARRIER, cell.floor(q), band); crate::spline_trim::u2_meter("carrier-floor", format!("{r:?}")); r } {')])
s = open(p).read()
s += '\n#[cfg(test)]\n#[path = "u2_battery.rs"]\nmod u2_battery;\n'
open(p, 'w').write(s)
shutil.copy(os.path.join(B, 'topo_battery.rs'), os.path.join(root, 'crates/topo/src/u2_battery.rs'))
p = os.path.join(root, 'crates/topo/src/spline_trim.rs'); s = open(p).read()
for a in ['        self.read_window(cells, q, band, true)\n    }', '        self.read_window(cells, q.shifted(-ou, -ov), band, true)\n    }']:
    if s.count(a) == 1:
        s = s.replace(a, '        let side = { ' + a.strip().rstrip('}').strip() + ' };\n        u2_meter("trim-place", format!("{side:?}"));\n        side\n    }')
        break
else:
    raise SystemExit('trim place not found')
s += METER
open(p, 'w').write(s)
# geom-brep
p = os.path.join(root, 'crates/geom-brep/src/pcurve_cache/spline_incidence.rs'); s = open(p).read()
a = '            match decide(HULL, Margin::of(gap), band) {'
assert s.count(a) == 1
s = s.replace(a, '            match { let r = decide(HULL, Margin::of(gap), band); u2_meter("hull", format!("{r:?}")); r } {')
for a in ['                match decide(FOOT, Margin::of(distance), band) {', '            match decide(FOOT, Margin::of(distance), band) {']:
    s = s.replace(a, a.replace('match decide(FOOT, Margin::of(distance), band) {', 'match { let r = decide(FOOT, Margin::of(distance), band); u2_meter("foot", format!("{r:?}")); r } {'))
s += METER + '\n#[cfg(test)]\n#[path = "u2_battery.rs"]\nmod u2_battery;\n'
open(p, 'w').write(s)
shutil.copy(os.path.join(B, 'brep_battery.rs'), os.path.join(root, 'crates/geom-brep/src/pcurve_cache/u2_battery.rs'))
print('applied to', root)
