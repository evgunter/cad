import glob,collections,sys,unicodedata
from lib import ask
from fontTools.ttLib import TTFont
fs=sorted(glob.glob('ext/**/*Regular*.?tf',recursive=True)+glob.glob('ext/**/*mbola*.?tf',recursive=True)+glob.glob('/usr/share/fonts/**/*Regular*.?tf',recursive=True)+glob.glob('/usr/share/fonts/**/DejaVuSans.ttf',recursive=True)+glob.glob('/usr/share/fonts/**/Free*[a-z].ttf',recursive=True)+glob.glob('/root/.local/share/cad-work/review-font-r2/cad/crates/text-outlines/tests/fonts/*.?tf'))
B=600;tot=collections.Counter();left=collections.defaultdict(set)
from concurrent.futures import ThreadPoolExecutor
def one(f):
    cm=TTFont(f,lazy=True).getBestCmap() or {}
    ch=[c for c in cm if not 0xd800<=c<0xe000]
    if len(ch)>B:
        import random; random.seed(1); ch=random.sample(ch,B)
    return f,ch,ask([(f,chr(c)) for c in ch],1200)
with ThreadPoolExecutor(3) as ex:
    for f,ch,an in ex.map(one,fs):
        for c,a in zip(ch,an):
            k=a['err'].split(' ')[0].split('(')[0] if 'err' in a else 'ok'
            tot[k]+=1
            if k not in('ok','LineBreak'): left[(k,'%04X %s %s'%(c,unicodedata.category(chr(c)),unicodedata.name(chr(c),'?')))].add(f.split('/')[-1])
            if k=='ok' and not a['glyphs']: tot['ok, no glyph']+=1
print(len(fs),'fonts',tot)
for k,v in sorted(left.items()): print(k,len(v),sorted(v)[:3])
