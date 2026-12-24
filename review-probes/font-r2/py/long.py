import glob
from lib import ask
import sys
fs=[f for f in glob.glob('/usr/share/fonts/**/*.?tf',recursive=True)+glob.glob('ext/**/*.?tf',recursive=True) if any(x in f for x in('DejaVu','FreeS','FreeM','Lato-Regular','Carlito-R','Liberation','EBGaramond12-Reg','Cascadia','FiraCode-Reg','NotoSans-Regular','NotoSerif-Regular','C059','Symbola'))]
import collections
for f in fs:
    r=ask([(f,'Größe ñandú é ½ Ångström %‰ '*n) for n in (1,40,100,300)],900)
    k=[a.get('err','ok')[:60] for a in r]
    if any(x!='ok' for x in k): print(f.split('/')[-1],k)
print(len(fs),'fonts')
