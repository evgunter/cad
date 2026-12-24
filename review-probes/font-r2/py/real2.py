import sys; src=open('real.py').read().split("def one(f)")[0]; exec(src)
# which decomposed letters are served with a blank part, in the real fonts that have one
f=[x for x in fs if 'EBGaramond08-Italic' in x][0]
cm=TTFont(f).getBestCmap()
dec=[c for c in allc if ord(c) not in cm and all(ord(x) in cm for x in U.normalize('NFD',c))]
r=ask([(f,c) for c in dec]); n=0
for c,a in zip(dec,r):
    if 'glyphs' in a and any(not g[4] for g in a['glyphs']):
        d=U.normalize('NFD',c); x=ask([(f,d)])[0]
        n+=1
        if n<8: print(ascii(c),U.name(c),[(g[0],len(g[4])) for g in a['glyphs']],'| decomposed:',x.get('err') or 'served', '| parts',[(ascii(q),(ask([(f,q)])[0]).get('err')) for q in d])
print(n,'of',len(dec),'decomposed letters are served with a blank part')
# words
import itertools
def w(name,ts):
    f=[x for x in glob.glob('ext/**/'+name,recursive=True)][0]
    c=collections.Counter()
    for t,a in zip(ts,ask([(f,t) for t in ts],900)):
        k=a['err'].split(' ')[0] if 'err' in a else ('blank' if any(not g[4] for g in a['glyphs']) else 'ok'); c[k]+=1
        if k not in('ok',) and c[k]<4: print('   ',name,ascii(t),a.get('err') or [(g[0],g[1],len(g[4])) for g in a['glyphs']])
    print(name,c)
g1=[chr(c) for c in range(0x11d0c,0x11d31)]; w('NotoSansMasaramGondi-Regular.ttf',[a+'\U00011d45'+b for a in g1 for b in g1[::4]])
g2=[chr(c) for c in range(0x11d6c,0x11d8a)]; w('NotoSansGunjalaGondi-Regular.ttf',[a+'\U00011d97'+b for a in g2 for b in g2[::4]])
ar=[chr(c) for c in (*range(0x628,0x63b),*range(0x641,0x64b),0x6a9,0x6cc)]
w('NotoNastaliqUrdu-Regular.ttf',[a+'\u0640'+b for a in ar for b in ar[::3]]+['مـحمد','ســلام','کـ','هـ'])
w('NotoNastaliqUrdu-Regular.ttf',[a+b+c for a in ar for b in ar[::4] for c in ar[::5]])
