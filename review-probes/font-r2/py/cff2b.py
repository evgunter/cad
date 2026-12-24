from fontTools.ttLib import TTFont
from fontTools.cffLib.CFFToCFF2 import convertCFFToCFF2
from lib import ask
D='/root/.local/share/cad-work/review-font-r2/cad/crates/text-outlines/tests/fonts/'
for p in (D+'Cantarell-Regular.otf',D+'made/fractions.otf'):
    t=TTFont(p); convertCFFToCFF2(t); t.save('fonts/cff2.otf')
    for x in ('a','aHa') if 'made' in p else ('fix','R2 Größe','&@g'):
        a,b=ask([(p,x),('fonts/cff2.otf',x)]); print(x,'same as CFF:',a.get('glyphs')==b.get('glyphs'),b.get('err'), len(a.get('glyphs',[])))
