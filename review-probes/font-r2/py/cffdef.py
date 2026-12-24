def cff(name,fm,upem):
    fb=FontBuilder(upem,isTTF=False);fb.setupGlyphOrder(['.notdef','a']);fb.setupCharacterMap({97:'a',72:'a'})
    def cs():
        p=T2CharStringPen(500,None);p.moveTo((51,0));p.lineTo((51,701));p.curveTo((101,701),(203,503),(451,1));p.closePath();return p.getCharString()
    fb.setupCFF(name,{'FontMatrix':fm,'FullName':name},{'.notdef':cs(),'a':cs()},{})
    fb.setupHorizontalMetrics({n:(500,0) for n in ['.notdef','a']});fb.setupHorizontalHeader();fb.setupNameTable({'familyName':name});fb.setupOS2(version=4);fb.setupPost();fb.save(D+name+'.otf')
