# Compte les exécutables qui importent AVIFIL32/MSVFW32/VFW32/QUARTZ et les codecs des AVI, dans les zip du corpus (zip imbriqués compris).
# Usage : python3 -I tools/scan-avi.py DOSSIER_dos-demos SORTIE.jsonl   (les rar/arj/7z sont signalés, pas ouverts ; un exécutable compressé cache ses imports)
import os,sys,zipfile,io,re,struct,json
root=sys.argv[1]; out=open(sys.argv[2],'w')
def codec(d):
    # find strh vids handler and strf compression
    i=d.find(b'vids')
    res=set()
    for m in re.finditer(rb'strh.{4}vids(.{4})',d[:4096],re.S): res.add(m.group(1))
    m=re.search(rb'strf.{4}.{16}(.{4})',d[d.find(b'vids'):d.find(b'vids')+400],re.S) if i>=0 else None
    if m: res.add(m.group(1))
    return sorted(x.decode('latin1').strip('\0 ') for x in res if x.strip(b'\0'))
def scan_bytes(arch,name,d,depth):
    low=name.lower()
    if low.endswith('.zip') and depth<3:
        try: z=zipfile.ZipFile(io.BytesIO(d))
        except Exception: return
        scan_zip(arch,z,depth+1,name); return
    if low.endswith(('.exe','.dll','.scr')) and d[:2]==b'MZ':
        l=d.lower()
        f=[k for k in (b'avifil32',b'msvfw32',b'quartz',b'amstream',b'vfw32') if k in l]
        if f: out.write(json.dumps({'a':arch,'m':name,'imp':[x.decode() for x in f]})+'\n')
    elif low.endswith('.avi') and d[:4]==b'RIFF':
        out.write(json.dumps({'a':arch,'m':name,'avi':codec(d),'size':len(d)})+'\n')
def scan_zip(arch,z,depth,prefix=''):
    for i in z.infolist():
        if i.is_dir(): continue
        low=i.filename.lower()
        if low.endswith(('.exe','.dll','.scr','.avi','.zip')) and i.file_size<400_000_000:
            try: d=z.read(i)
            except Exception: continue
            scan_bytes(arch,prefix+'!'+i.filename if prefix else i.filename,d,depth)
for dp,dn,fn in os.walk(root):
    for f in fn:
        p=os.path.join(dp,f); low=f.lower(); rel=os.path.relpath(p,root)
        if low.endswith('.zip'):
            try: z=zipfile.ZipFile(p)
            except Exception: out.write(json.dumps({'a':rel,'err':'badzip'})+'\n'); continue
            scan_zip(rel,z,1)
        elif low.endswith(('.rar','.7z','.arj','.lzh','.ace')):
            out.write(json.dumps({'a':rel,'skipped':low[-4:]})+'\n')
        elif low.endswith(('.exe','.avi')):
            d=open(p,'rb').read()
            scan_bytes(rel,f,d,1)
    out.flush()
out.close(); print('done')
