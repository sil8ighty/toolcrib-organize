import re,html,json,sys
from parse import rows
B='https://www.wrighttool.com/products/sockets-ratchets-attachments/hand-sockets/'
def clean(x): return re.sub(r'[^0-9A-Za-z/. -]','',x).strip()  # the page mixes quote marks and stray bytes
def mm(x,sae):
    x=clean(x).replace('mm','').strip(); m=re.fullmatch(r'(?:(\d+)-)?(\d+)/(\d+)',x)
    v=int(m[1] or 0)+int(m[2])/int(m[3]) if m else float(x)
    return round(v*25.4 if sae else v,4)
sets=[]
def sock(f,name,url,drive,depth,pts):
    for uom in('Metric','SAE'):
        R=[]
        for r in rows(f+'.html'):
            if r.get('UOM')!=uom: continue
            sae=uom=='SAE'; size=clean(r['Nom. Size']).replace('mm','')
            dims={k:mm(r[c],sae) for k,c in(('od','Ds'),('drive_od','Dd'),('length','L'),('bolt','Bd')) if clean(r[c])}
            R.append(dict(size=size,pn=r['pn'],dims=dims,printed={k:clean(r[c]) for k,c in(('od','Ds'),('drive_od','Dd'),('length','L'),('bolt','Bd'))}))
        if R:
            R.sort(key=lambda r:mm(r['size'],uom=='SAE'))
            seen=set(); R=[r for r in R if not(r['size'] in seen or seen.add(r['size']))]
            sets.append(dict(id=f'wright-{f}-{uom.lower()}',kind='socket',name=f'{name}, {"metric" if uom=="Metric" else "inch"}',maker='Wright Tool',points=pts,drive=drive,system='mm' if uom=='Metric' else 'in',source=B+url,read='2026-12-23',rows=R))
sock('q14std','1/4 drive standard','1-4-drive-hand-sockets/1-4-drive-6-pt-standard-hand-sockets-sae-metric/',6.35,'std',6)
sock('q14deep','1/4 drive deep','1-4-drive-hand-sockets/1-4-drive-6-pt-deep-hand-sockets-sae-metric/',6.35,'deep',6)
sock('q38std','3/8 drive standard','3-8-drive-hand-sockets/3-8-drive-6-pt-standard-hand-sockets-sae-metric/',9.525,'std',6)
sock('q38deep','3/8 drive deep','3-8-drive-hand-sockets/3-8-drive-6-pt-deep-hand-sockets-sae-metric/',9.525,'deep',6)
sock('q12std','1/2 drive standard','1-2-drive-hand-sockets/1-2-drive-6-pt-standard-hand-sockets-sae/',12.7,'std',6)
sock('q12deep','1/2 drive deep','1-2-drive-hand-sockets/1-2-drive-6-pt-deep-hand-sockets-sae/',12.7,'deep',6)
sock('q12met','1/2 drive 12-point','1-2-drive-hand-sockets/1-2-drive-12-pt-standard-hand-sockets-sae-metric/',12.7,'std',12)
s=open('comb_sat.html',encoding='utf-8',errors='ignore').read(); s=re.sub(r'<(script|style).*?</\1>',' ',s,flags=re.S)
t=[' '.join(html.unescape(x).split()) for x in re.split('<[^>]*>',s)]; t=[x for x in t if x]; c=None; W=[]
for i,x in enumerate(t):
    if x=='Part Number': c={'pn':t[i+1]}; W.append(c)
    elif c is not None and x in('UOM','A Nom. Size','L','B','C','D','E') and x not in c: c[x]=t[i+1]
for uom in('Metric','SAE'):
    sae=uom=='SAE'; K=(('length','L'),('head_w','C'),('head_t','D'),('box_t','E'),('jaw_depth','B'))
    R=[dict(size=clean(r['A Nom. Size']).replace('mm',''),pn=r['pn'],dims={k:mm(r[c],sae) for k,c in K},printed={k:clean(r[c]) for k,c in K}) for r in W if r['UOM']==uom]
    R.sort(key=lambda r:mm(r['size'],sae))
    sets.append(dict(id='wright-comb-'+uom.lower(),kind='wrench',name=f'Combination, {"inch" if sae else "metric"}',maker='Wright Tool',points=12,drive=0,system='in' if sae else 'mm',source='https://www.wrighttool.com/products/wrenches/combination-wrenches-12-pt-flat-stem/12-pt-flat-stem-combination-wrenches-satin-finish',read='2026-12-23',rows=R))
import er_collets,cutters
sets+=er_collets.sets()
shown=len(sets)
sets+=cutters.sets()
json.dump(sets,open(sys.argv[1],'w'),indent=None,separators=(',',':'))
for x in sets[:shown]:
    v=[r['dims'] for r in x['rows']]; k='od' if 'od' in v[0] else 'length'
    odd=[x['rows'][i+1]['size'] for i in range(len(v)-1) if v[i+1][k]<v[i][k]]
    print(x['id'],len(x['rows']),x['rows'][0]['size'],'to',x['rows'][-1]['size'],'smaller than the size before:',odd)
