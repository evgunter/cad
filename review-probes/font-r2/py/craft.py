from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.pens.t2CharStringPen import T2CharStringPen
import sys
D=sys.path[0]+'/fonts/'
def box(x0,y0,x1,y1):
    p=TTGlyphPen(None);p.moveTo((x0,y0));p.lineTo((x0,y1));p.lineTo((x1,y1));p.lineTo((x1,y0));p.closePath();return p.glyph()
def comp(parts,glyphs):
    glyphs={n:B for n,_ in parts}
    p=TTGlyphPen(glyphs)
    for n,t in parts:p.addComponent(n,t)
    return p.glyph()
def pts(l):
    p=TTGlyphPen(None);p.moveTo(l[0]);[p.lineTo(q) for q in l[1:]];p.closePath();return p.glyph()
def xm(g,n):
    g[n].recalcBounds(G(g)); return g[n].xMin
class G(dict): pass
def font(name,glyphs,cmap,fea=None,adv=None,cap=True,upem=1000):
    order=['.notdef']+list(glyphs)
    g={'.notdef':box(50,0,400,700),**glyphs}
    fb=FontBuilder(upem,isTTF=True);fb.setupGlyphOrder(order);fb.setupCharacterMap(cmap);fb.setupGlyf(g)
    fb.setupHorizontalMetrics({n:((adv or {}).get(n,500), getattr(g[n],'xMin',0) if not g[n].isComposite() else xm(g,n)) for n in order});fb.setupHorizontalHeader(ascent=800,descent=-200)
    fb.setupNameTable({'familyName':name});fb.setupOS2(sCapHeight=700 if cap else 0,version=4);fb.setupPost()
    if fea: fb.addOpenTypeFeatures(fea)
    fb.font['glyf'].glyphs
    fb.save(D+name+'.ttf')
E=TTGlyphPen(None).glyph
B=box(50,0,450,700)
abc={ord('a'):'a',ord('b'):'b',ord('c'):'c'}
font('deleted',{'a':B,'b':B,'c':B},abc,"feature ccmp { sub b by NULL; } ccmp;")
font('point',{'a':B,'b':pts([(100,100)]*4),'c':B},abc)
font('sliver',{'a':B,'b':pts([(100,100),(400,100),(200,100)]),'c':B},abc)
font('swapblank',{'a':B,'b':B,'c':B,'e':E()},abc,"feature calt { sub b' c by e; } calt;")
font('swapblank_wide',{'a':B,'b':B,'c':box(-140,0,450,700),'e':E()},abc,"feature calt { sub b' c by e; } calt;")
font('swapblank_one',{'a':B,'b':B,'c':B,'e':E()},abc,"feature calt { sub b by e; } calt;")
# half scale of odd, nested n deep
def nest(k):
    g={'a':pts([(1,1),(1,701),(401,703)])}
    prev='a'
    for i in range(k):
        n=f'n{i}'; g[n]=comp([(prev,(0.30001,0,0,0.70001,0,0))],{}) ; prev=n
    return g,prev
for k in(1,2,3):
    g,p=nest(k); font(f'nest{k}',g,{ord('a'):'a',ord('b'):p})
def bomb(k):
    g={'a':B};prev='a'
    for i in range(k):
        n=f'n{i}';g[n]=comp([(prev,(1,0,0,1,0,0))]*2,{});prev=n
    return g,prev
for k in(10,16,20,30):
    g,p=bomb(k); 
    try: font(f'bomb{k}',g,{ord('a'):'a',ord('b'):p})
    except (RecursionError,ValueError) as e: print('skip',k,e)
font('ring',{'a':B,'o':E(),'b':comp([('a',(1,0,0,1,0,0)),('o',(1,0,0,1,0,700))],{})},{ord('a'):'a',ord('b'):'b'})
font('nocap',{'a':B},{ord('a'):'a'},cap=False)
font('null',{'a':B,'e':E(),'sp':E()},{ord('a'):'a',0x1d159:'e',0x2800:'e',0x20:'sp',0x16fe4:'e',0xfffc:'e',9:'sp',0:'e'})
# deleted ignorable hangul
font('filler',{'a':B},{ord('a'):'a'})
# CFF with odd FontMatrix
def cff(name,fm,upem):
    fb=FontBuilder(upem,isTTF=False);fb.setupGlyphOrder(['.notdef','a']);fb.setupCharacterMap({97:'a',72:'a'})
    def cs():
        p=T2CharStringPen(500,None);p.moveTo((51,0));p.lineTo((51,701));p.curveTo((101,701),(203,503),(451,1));p.closePath();return p.getCharString()
    fb.setupCFF(name,{'FontMatrix':fm,'FullName':name},{'.notdef':cs(),'a':cs()},{})
    fb.setupHorizontalMetrics({n:(500,0) for n in ['.notdef','a']});fb.setupHorizontalHeader();fb.setupNameTable({'familyName':name});fb.setupOS2(version=4);fb.setupPost();fb.save(D+name+'.otf')
cff('cff1000',[.001,0,0,.001,0,0],1000)
cff('cff_mix',[1/2048,0,0,1/2048,0,0],1000)
cff('cff_mix2',[.001,0,0,.001,0,0],2048)
cff('cff_slant',[.001,0,.000212,.001,0,0],1000)
