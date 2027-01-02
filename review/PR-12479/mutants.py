p='crates/step-import/src/build.rs';t=open(p).read()
def r(a,b,c=1):
    global t; assert t.count(a)==c,(t.count(a),a); t=t.replace(a,b)
t+="""
fn mu(k: u32) -> bool {
    std::env::var("RVMUT").is_ok_and(|v| v == k.to_string())
}
"""
# 1 the closed form asked alone
r('''let (off, band) = own.ok_or(refused)?;
                            Stands {''','''let (off, band) = own.filter(|_| !mu(1)).ok_or(refused)?;
                            Stands {''')
# 2 the built edge's cover read at the file's band; 3 the file's refusal dropped for a distance of zero kept own
r('''                                off,
                                own: Some(band),''','''                                off,
                                own: if mu(2) { None } else { Some(band) },''')
# 3 no cap at the band's escalation ; 4 the cap for a fitted one too
r('''        Some(_) => zero * file.band().k(),
        None => file.band().escalate(),''','''        Some(_) if !mu(4) => zero * file.band().k(),
        None if mu(3) => zero * file.band().k(),
        _ => file.band().escalate(),''')
# 5 the printed tube not asked to hold the band
r("geom_core::Band::new(zero, past.min(round_printed))","geom_core::Band::new(zero, if mu(5) { past } else { past.min(round_printed) })")
# 6 every refusal of the tube is a None; 7 every one an error
r("Err(e) if tube_off_the_walls(&e) => return Ok(None),","Err(e) if mu(6) || (!mu(7) && tube_off_the_walls(&e)) => { if mu(8) { f64::MAX } else { return Ok(None) } }")
# 8 a curve off the walls let through (above); 9 the tube not found let through
r("        Err(e) => {\n            let what = format!(\n                \"an edge whose printed curve is near","        Err(_) if mu(9) => f64::MAX,\n        Err(e) => {\n            let what = format!(\n                \"an edge whose printed curve is near")
# 10 a closed form counted as its own piece never ; 11 a fitted one always
r("round_built.is_none_or(|round| one_piece(middle, (round_printed, round), off, (sa, sb)))","round_built.map_or(!mu(10), |round| mu(11) || one_piece(middle, (round_printed, round), off, (sa, sb)))")
# 12 the distance not read again ; 13 the limit escalation read as the zero's own (the move not reported)
r("    Ok(one.then_some((off, band)))","    Ok(one.then_some((if mu(13) { 0.0 } else { off }, band)))")
r('''        .sup
        .min(within);
    let zero = max_bound''','''        .sup
        .min(within);
    let off = if mu(12) { within } else { off };
    let zero = max_bound''')
# 14 a printed limb in the band taken as near
r('''            | A::Escalated {
                operand: Some(_),
                ..
            }
    )''','''    ) || (!mu(14) && matches!(e, A::Escalated { operand: Some(_), .. }))''')
r("const fn tube_off_the_walls","fn tube_off_the_walls")
open(p,'w').write(t)
