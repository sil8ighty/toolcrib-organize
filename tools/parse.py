import re,html,sys,json
def rows(f):
    s=open(f,encoding='utf-8',errors='ignore').read()
    s=re.sub(r'<(script|style).*?</\1>',' ',s,flags=re.S)
    t=[' '.join(html.unescape(x).split()) for x in re.split('<[^>]*>',s)]; t=[x for x in t if x]
    out=[];cur=None;i=0
    while i<len(t):
        if t[i]=='Part Number' and i+1<len(t): cur={'pn':t[i+1]}; out.append(cur); i+=2; continue
        if cur is not None and i+1<len(t) and re.fullmatch(r'Drive Size|Finish|Points|UOM|Nom\. Size|Shape|[A-Z][a-z0-9]?|Thickness|Length|Size|Opening.*',t[i]): cur[t[i]]=t[i+1]; i+=2; continue
        i+=1
    return out
if __name__=='__main__':
    for f in sys.argv[1:]:
        r=rows(f); print('==',f,len(r))
        for x in r: print({k:v for k,v in x.items() if k not in('Finish','Shape')})
