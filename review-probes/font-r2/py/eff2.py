import subprocess,page
from lib import ask
R='/home/user/review-font-r2-target/release/'
def raw(w,f,t):
    open('req.bin','wb').write(page.encode(open(f,'rb').read(),t)); subprocess.run([R+'hostile','raw',f,'x','req.bin',w,'ans.bin'],check=True)
for k in (1,2,3):
    f=f'fonts/naskh_dmg{k}.ttf'; open('req.bin','wb').write(page.encode(open(f,'rb').read(),'سلام'))
    subprocess.run([R+'hostile','raw',f,'-','req.bin','w/R-none.wasm','ans.bin'],check=True); d=page.decode(open('ans.bin','rb').read()); print('old reader on emptied form',k,d if isinstance(d,tuple) else 'served')
