import sys
src=open('craft.py').read().split("abc={ord")[0]; exec(src)
from fontTools.ttLib import TTFont
from fontTools.pens.recordingPen import RecordingPen
import glob
def multi(*cs):
    p=TTGlyphPen(None)
    for l in cs: p.moveTo(l[0]);[p.lineTo(q) for q in l[1:]];p.closePath()
    return p.glyph()
S=E()
base={'a':B,'b':B,'d':E(),'space':E()}
cm={97:'a',98:'b',100:'d',32:'space'}
font('spacedel',base,cm,"feature ccmp { sub b by NULL; sub d by NULL; } ccmp;")
font('precomp',{'e':B,'acute':E(),'space':E()},{101:'e',0x301:'acute',32:'space'})
font('jamo',{'L':B,'V':B,'T':E()},{0x1100:'L',0x1161:'V',0x11a8:'T'})
sq=[(50,0),(50,700),(450,700),(450,0)]; rv=[(50,0),(450,0),(450,350),(450,700),(50,700)]
font('cancel',{'a':B,'b':multi(sq,rv)},{97:'a',98:'b'})
font('spurs',{'a':B,'b':multi([(0,0),(300,0),(300,300),(300,150),(300,0),(150,0)],)},{97:'a',98:'b'})
font('spurs2',{'a':B,'b':multi([(0,0),(300,0),(300,300),(300,0)],[(500,0),(500,10),(500,20)])},{97:'a',98:'b'})
# seac and matrices
exec(open('cffdef.py').read()); cff('cff_mix',[1/2048,0,0,1/2048,0,0],1000)
# damaged Naskh: every medial/initial/final form of one letter emptied (loca pair equal), nominal glyph kept
p='/root/.local/share/cad-work/review-font-r2/cad/crates/text-outlines/tests/fonts/NotoNaskhArabic-Regular.ttf'
from lib import ask
a=ask([(p,'سلام')])[0]; print([(g[0],g[1],len(g[4])) for g in a['glyphs']])
t=TTFont(p); names=t.getGlyphOrder(); cm=t.getBestCmap()
print('nominal',[names.index(cm[ord(c)]) for c in 'سلام'])
g=[x for x in a['glyphs']]
for k,x in enumerate(g):
    t=TTFont(p); n=names[x[0]]
    raw=bytearray(open(p,'rb').read()); e=t.reader.tables['loca']; gl=t['loca']; lf=t['head'].indexToLocFormat
    i=x[0]; 
    # collapse: end := start for this glyph, by giving next glyph's start... shift only this one's header: set numberOfContours=0
    off=t.reader.tables['glyf'].offset+gl[i]
    raw[off:off+2]=b'\0\0'; open(f'fonts/naskh_dmg{k}.ttf','wb').write(raw)
    r=ask([(f'fonts/naskh_dmg{k}.ttf','سلام')])[0]
    print('emptied glyph',i,n,'of bytes',x[1],'->',r.get('err') or [(q[0],q[1],len(q[4])) for q in r['glyphs']])
def s(f,t):
    r=ask([(f'fonts/{f}.ttf',t)])[0]; print(f,ascii(t),r.get('err') or [(q[0],q[1],len(q[4])) for q in r['glyphs']])
for t in ['ad','d',' d','a d','abb',' bb','a bb',' b','bb','b d']: s('spacedel',t)
for t in ['e\u0301','\u00e9','\u00e9e']: s('precomp',t)
for t in ['\u1100\u1161\u11a8','\uac01']: s('jamo',t)
for f in('cancel','spurs','spurs2'): s(f,'ab')
