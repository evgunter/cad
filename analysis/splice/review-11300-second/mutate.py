import subprocess,re
R='./'
def sub(f,a,b,n=1):
    p=R+f;s=open(p).read(); assert s.count(a)>=1,(f,a[:60],s.count(a)); 
    if n==1: assert s.count(a)==1,(f,a[:60],s.count(a))
    open(p,'w').write(s.replace(a,b))
M='geom_core::r2m'
p=R+'crates/geom-core/src/lib.rs';s=open(p).read()
open(p,'w').write(s+'''
/// Review probe.
#[allow(clippy::disallowed_methods, missing_docs)]
pub fn r2m(n: u32) -> bool {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("R2M").ok().and_then(|x| x.parse().ok()).unwrap_or(0)) == n
}
''')
t='crates/topo/src/'; b='crates/geom-brep/src/'
sub(b+'curve_face/pose.rs','            within(span, surface, band).ok()\n        },','            let band = if geom_core::r2m(1) { Band::new(3.0 * band.zero(), 3.0 * band.escalate()).unwrap_or(band) } else { band };\n            within(span, surface, band).ok()\n        },')
fr=t+'boolean/face_reading.rs'
sub(fr,'let ends = [Some((end, run)), closed.then_some((other, None))];',f'let ends = [Some((end, run)), (closed && !{M}(2)).then_some((other, None))];')
sub(fr,'found.places.retain(|place| !beside.is_the_ends(place));',f'if !{M}(3) {{ found.places.retain(|place| !beside.is_the_ends(place)); }}')
sub(fr,'between.into_iter().all(|s| contact(s) != Some(false))',f'({M}(4) || between.into_iter().all(|s| if {M}(5) {{ contact(s) == Some(true) }} else {{ contact(s) != Some(false) }}))')
sub(fr,'        let mut searched = Places::none();\n        if unread {',f'        let owed = if {M}(6) {{ None }} else {{ owed }};\n        let mut searched = Places::none();\n        if unread {{')
sub(fr,'        if leaves_at_the_end(surface, span, &from, band) {',f'        if {M}(7) || leaves_at_the_end(surface, span, &from, band) {{')
sl=t+'boolean/slit.rs'
sub(sl,'    if surfaces.iter().any(|s| s.spline_chart().is_some()) {',f'    if {M}(8) || surfaces.iter().any(|s| s.spline_chart().is_some()) {{')
sub(sl,'''    .is_some()
        && shows(''',f'''    .is_some() | {M}(9)
        && shows(''')
sub(sl,'''            SizedPass::Positive,
        )
        .is_some()
}''',f'''            SizedPass::Positive,
        )
        .is_some() | {M}(10)
}}''')
sub(sl,'    let along = Span::new(carrier, (t0, t1));\n    let Ok(at) = cuts(body, named, e, f, &along, band) else {',f'    if {M}(11) {{ return Ok(None); }}\n    let along = Span::new(carrier, (t0, t1));\n    let Ok(at) = cuts(body, named, e, f, &along, band) else {{')
rc=t+'census/run_on_curved.rs'
sub(rc,'''        let loose = |i: usize, past: &mut dyn Iterator<Item = usize>| {
''',f'''        let loose = |i: usize, past: &mut dyn Iterator<Item = usize>| {{
            if {M}(12) {{ return false; }}
''')
sub(rc,'let until = |s: T| from.until(&span, surface, s, band);',f'let until = |s: T| if {M}(13) {{ Between::Stays }} else {{ from.until(&span, surface, s, band) }};')
sub(rc,') -> Result<bool, PairFindings> {\n    let surface = body.proven_face(face).expect_described();\n    let carrier = e.carrier();\n    let span = Span::new(&carrier, (T::zero(), e.len));\n    let at = crossings',f') -> Result<bool, PairFindings> {{\n    if {M}(14) {{ return Ok(false); }}\n    let surface = body.proven_face(face).expect_described();\n    let carrier = e.carrier();\n    let span = Span::new(&carrier, (T::zero(), e.len));\n    let at = crossings')
sub(rc,'''            .all(|s| until(within(s)) == Between::Leaves)
        {''',f'''            .all(|s| until(within(s)) == Between::Leaves) && !{M}(15)
        {{''')
sub(rc,'            if !long {',f'            if !long && !{M}(16) {{')
sub(rc,'    let mut runs = Vec::new();\n    let mut open',f'    let mut runs = Vec::new();\n    if {M}(17) {{ return Ok(runs); }}\n    let mut open')
co=t+'star/corner.rs'
sub(co,'(Ok(Beside::Side(s)), Err(_), Ok(turn))\n                | (Err(_), Ok(Beside::Side(s)), Ok(turn)) => by_one_side(turn, *s),',f'(Ok(Beside::Side(s)), Err(_), Ok(turn))\n                | (Err(_), Ok(Beside::Side(s)), Ok(turn)) if !{M}(18) => by_one_side(turn, *s),')
sub(t+'validate.rs','(Err(_), Ok(after), Ok(before)) if after == before => {',f'(Err(_), Ok(after), Ok(before)) if after == before && !{M}(19) => {{')
sub(t+'boolean/mod.rs','    vv.sort_by_key(|c| {',f'    if !{M}(20) {{ vv.sort_by_key(|c| {{')
sub(t+'boolean/mod.rs','mints.minted_by(Operand::A, c.a).is_some() && mints.minted_by(Operand::B, c.b).is_some()\n    });','mints.minted_by(Operand::A, c.a).is_some() && mints.minted_by(Operand::B, c.b).is_some()\n    }); }')
cu=b+'props/curved.rs'
sub(cu,'record.rise(at.1, at.0) * half,',f'record.rise(at.1, at.0) * (if {M}(21) {{ T::zero() }} else {{ half }}),')
sub(cu,'        sum - chord.rise * turn_less_sine(axis, from, chord.ends, chord.du)',f'        if {M}(22) {{ sum }} else {{ sum - chord.rise * turn_less_sine(axis, from, chord.ends, chord.du) }}')
sub(t+'props.rs','    let ends = halves.iter().zip(halves.iter().cycle().skip(1));',f'    if {M}(23) {{ return false; }}\n    let ends = halves.iter().zip(halves.iter().cycle().skip(1));')
sub(t+'boolean/vtxfac.rs','Err(gap) if gap.escalated().is_some() => {\n                    in_gap',f'Err(gap) if gap.escalated().is_some() && !{M}(24) => {{\n                    in_gap')
sub(t+'boolean/reduce.rs','            if at(&tie) != at(&first) {',f'            if at(&tie) != at(&first) || {M}(25) {{')
sub(t+'ring_path.rs','Pose::Lies(_) if p.is_a_point(band)',f'Pose::Lies(_) if !{M}(26) && p.is_a_point(band)')
sub(t+'census/point.rs','if runs.is_ok_and(|runs| runs.is_empty()) {',f'if !{M}(27) && runs.is_ok_and(|runs| runs.is_empty()) {{')
sub(t+'line_runs.rs','    let off_the_boundary = |i: usize, run: &[T]| {\n        run.iter()',f'    let off_the_boundary = |i: usize, run: &[T]| {{\n        run.iter().filter(|_| !{M}(28))')
sub(t+'boolean/reduce.rs','        SpanVerdict::LiesOn => {\n            let tangency',f'        SpanVerdict::LiesOn if !{M}(29) => {{\n            let tangency')
# the boundary is refused past the root as before it (C5's letter)
sub(fr,'            if past_root(s) && owed.is_none() {',f'            if past_root(s) && owed.is_none() && !{M}(30) {{')
sub(sl,'''        match piece_placed(body, f, carrier, over, band) {
            Ok(PieceRead::In) => {''',f'''        match piece_placed(body, f, carrier, over, band) {{
            Ok(PieceRead::In) if !{M}(31) => {{''')
print('ok')
