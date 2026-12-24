import glob
from lib import ask
f=glob.glob('ext/**/EBGaramond08-Italic.otf',recursive=True)[0]
for t in ['Ё','ё','Ё 5','ЁЁ','Е','Е\u0308','Ӓ','Ѐ','Ἀ']:
    r=ask([(f,t)])[0]; print(ascii(t),t,r.get('err') or [(g[0],g[1],g[2],len(g[4])) for g in r['glyphs']])
