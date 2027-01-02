import json,sys
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.ttLib import TTFont
from shapely import unary_union, polygonize, LineString, Point
OUT='fonts/'
def g(*cs,comp=()):
    p=TTGlyphPen(dict.fromkeys(n for n,_ in comp))
    for c in cs:
        p.moveTo(c[0]); [p.lineTo(q) for q in c[1:]]; p.closePath()
    for n,t in comp: p.addComponent(n,t)
    return p.glyph()
def b(x0,y0,x1,y1,cw=True):
    c=[(x0,y0),(x0,y1),(x1,y1),(x1,y0)]
    return c if cw else c[::-1]
glyphs={
 '.notdef':g(b(0,0,400,700)),
 'H':g(b(50,0,450,700)),
 # reversed letter with a hole
 'A':g(b(50,0,550,700,False),b(150,100,450,600)),
 # hole, island, hole, island
 'B':g(b(0,0,900,900),b(100,100,800,800,False),b(200,200,700,700),b(300,300,600,600,False),b(400,400,500,500)),
 # listed inner first
 'C':g(b(400,400,500,500),b(300,300,600,600,False),b(200,200,700,700),b(100,100,800,800,False),b(0,0,900,900)),
 'D':g(b(0,0,300,300),b(300,300,600,600)),     # touch at point
 'E':g(b(0,0,300,300),b(300,0,600,300)),       # along side
 'F':g(b(0,0,300,300),[(500,0),(500,200),(500,400)]), # a line
 'G':g(b(0,0,300,300),[(500,500)]*3),
 'I':g([(0,0),(0,300),(150,300),(150,500),(150,300),(300,300),(300,0)]), # spike
 'J':g([(0,0),(0,100),(0,100),(0,300),(100,300),(300,300),(300,150),(300,0),(120,0)]), # collinear/repeated
 'K':g(b(0,0,600,600),b(100,100,500,500)), # same way
 # hole touching the outer at a point
 'L':g(b(0,0,600,600),[(0,300),(200,200),(200,400)]),
 # big block, no advance, cw; and a small one run the other way
 'M':g(b(0,0,600,600)), 'N':g(b(200,200,400,400,False)),
 'O':g(b(0,0,600,600)), 'P':g(b(200,200,400,400)),
 # ring then a ccw block inside the ring's hole
 'Q':g(b(0,0,600,600),b(100,100,500,500,False)), 'R':g(b(200,200,400,400,False)),
 'f':g(b(0,0,200,700)),'i':g(b(0,0,100,500),b(0,600,100,700)),
 'f_i':g(b(0,0,200,700),b(300,0,400,500),b(300,600,400,700)),
 'e':g(b(0,0,400,500),b(100,100,300,400,False)),
 'acute':g(b(100,600,300,700)),
 'S':g(b(0,0,300,300)), 'S.alt':g(b(0,400,300,700),b(0,0,300,300)),
 'T':g(b(0,0,300,300)),
 'U':g(comp=[('H',(0.7,0,0,0.7,3,5))]),
 'space':g(),
}
adv={k:1000 for k in glyphs}; adv['M']=adv['O']=adv['Q']=0; adv['acute']=0
def font(name,glyphs,adv,capitals=700,fea=''):
    fb=FontBuilder(1000,isTTF=True); order=list(glyphs)
    fb.setupGlyphOrder(order)
    cm={ord(k):k for k in order if len(k)==1}; cm[0x301]='acute'; cm[32]='space'
    fb.setupCharacterMap({k:v for k,v in cm.items() if v in glyphs})
    fb.setupGlyf(glyphs)
    gl=fb.font['glyf']
    fb.setupHorizontalMetrics({k:(adv[k],getattr(gl[k],'xMin',0) or 0) for k in order})
    fb.setupHorizontalHeader(ascent=900,descent=-200)
    fb.setupNameTable({'familyName':name,'styleName':'Regular'})
    kw=dict(sCapHeight=capitals,version=4) if capitals else dict(version=1)
    fb.setupOS2(**kw); fb.setupPost()
    if fea: addOpenTypeFeaturesFromString(fb.font,fea)
    fb.save(OUT+name+'.ttf')
FEA="languagesystem DFLT dflt; languagesystem latn dflt; feature liga { sub f i by f_i; } liga; feature calt { sub S' T by S.alt; } calt;"
font('odd',glyphs,adv,fea=FEA)
g2={k:v for k,v in glyphs.items() if k in('.notdef','A','B','space')}
font('nocap',g2,adv,capitals=None)
