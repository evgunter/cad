import subprocess, sys, re
o = open('orig.rs').read()
M = {
 'none': None,
 'M1 u slopes not asked along one': ("leans(d, both) && leans(d, one)", "leans(d, both)"),
 'M2 v slopes not asked along one': ("leans(d, both) && leans(-d, one)", "leans(d, both)"),
 'M3 lean 0': ("lean: 2.0 * zero / clear", "lean: 0.0"),
 'M3b lean halved': ("lean: 2.0 * zero / clear", "lean: zero / clear"),
 'M4 no charge for the partner net': ("gap: clear + zero", "gap: clear"),
 'M5 gap 0': ("gap: clear + zero", "gap: 0.0"),
 'M6 closes at clear': ("closed: closes(net, zero)", "closed: closes(net, clear)"),
 'M7 first piece over a seam alone': ("us.iter().all(|&u|", "us.iter().take(1).all(|&u|"),
 'M8 v seam: first piece alone': ("vs.iter().all(|&v| {", "vs.iter().take(1).all(|&v| {"),
 'M9 every chart closes': ("if self.closed[axis] && low.0", "if low.0"),
 'M10 window a row short': (".then_some(first - axes[axis].degree()..last)", ".then_some(first - axes[axis].degree()..last - 1)"),
 'M11 halves of one cell not met': ("[[low, low], [low, high], [high, high]]", "[[low, low], [low, low], [high, high]]"),
 'M12 points on a side passed': ("if sides.iter().any(to_a_point)", "if false && sides.iter().any(to_a_point)"),
 'M13 weights of the sides unread': ("&& single(weights[i]).is_some_and(|w| single(weights[j]) == Some(w))", ""),
 'M14 past a right angle': ("< 1.3", "< 9.0"),
 'M15 slopes read at one end cell': ("self.net.rect_slopes(u, v)", "self.net.rect_slopes((u.0, 0.5 * (u.0 + u.1)), v)"),
 'M16 parted by the guess': ("shown(bl, ah) || shown(al, bh)", "true"),
 'M17 touching cells parted too soon: corner touch is none': ("high.0 <= low.1", "high.0 < low.1"),
 'M18 cut by length alone': ("if touch && h.most_turn() > 0.25 * angle", "if false"),
 'M19 cut by turn alone': ("if touch && h.most_turn() > 0.25 * angle", "if touch"),
 'M20 wide cells parted however they turn': ("h.several && h.most_turn() > 1.0", "false"),
}
M={'M1+M2 the second direction not asked at all':('du.iter().all(|&d| leans(d, both) && leans(d, one))\n                    && dv.iter().all(|&d| leans(d, both) && leans(-d, one))','du.iter().all(|&d| leans(d, both))\n                    && dv.iter().all(|&d| leans(d, both))'),
'M21 no charge for the partner, and closes at clear is not asked': ('gap: clear + zero','gap: zero')}
for name, m in M.items():
    s = o
    if m:
        assert s.count(m[0]) == 1, (name, s.count(m[0]))
        s = s.replace(*m)
    open('src/one_sheet.rs', 'w').write(s)
    r = subprocess.run('cargo test --release 2>&1', shell=True, capture_output=True, text=True, timeout=200).stdout
    red = re.findall(r'test \S*rows::(\w+) ... FAILED', r)
    ok = 'test result' in r
    print(name, '->', ('RED ' + ' '.join(red)) if red else ('GREEN' if ok else 'BUILD? ' + r[-300:]), flush=True)
