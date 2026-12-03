import sys
p='crates/topo/src/injective.rs'
s=open(sys.argv[2]).read()
m=sys.argv[1]
def rep(old,new,count=1):
    global s
    n=s.count(old)
    assert n==count, (m, old, n)
    s=s.replace(old,new)
FIRST='match corner_beside(piece, &reach, &[c.read, c.other], &[c.vertex, far_o], band) {'
if m=='OFF':
    rep('fn far_corner(piece: &Piece<\'_>, c: Corner, band: Band) -> Option<FarCorner> {\n', 'fn far_corner(piece: &Piece<\'_>, c: Corner, band: Band) -> Option<FarCorner> {\n    if true { return None; }\n')
elif m=='M6':
    rep('let (Some((other, rim)), None) = (at.next(), at.next()) else {','let (Some((other, rim)), _) = (at.next(), at.next()) else {')
elif m=='M7':
    rep('.filter(|&v| v != c.vertex)?;','?;')
elif m=='MV1':
    rep(FIRST,'match corner_beside(piece, &reach, &[c.read, c.other], &[c.vertex, far_o, far_end(e, c.vertex).unwrap_or(c.vertex)], band) {',2)
elif m=='MV2':
    rep(FIRST,'match false.then(|| corner_beside(piece, &reach, &[c.read, c.other], &[c.vertex, far_o], band)).flatten() {',2)
elif m=='MV3':
    # admit V' in the far reading without reading O' from it
    rep('        f.leaves(&reach, false, (held, sigma), point(vm_far), band)?;\n','')
elif m=='WU':
    rep('lo > line.hi()\n','lo > line.hi().next_down()\n'); rep('hi < line.lo()\n','hi < line.lo().next_up()\n')
elif m=='WS':
    rep('lo > line.hi()\n','lo > line.hi().next_up()\n'); rep('hi < line.lo()\n','hi < line.lo().next_down()\n')
elif m=='MR':
    # the far reading's R not widened to V' (line corner)
    rep('let (reach, along) = rect(&[vm, vm_far])?;','let (reach, along) = rect(&[vm])?;')
open(p,'w').write(s)
