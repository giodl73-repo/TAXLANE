"""Original bounded household/SNAP corpus; no policy or native algorithm replacement."""
import itertools
from pathlib import Path

def generate(root):
    w=Path(root)
    header='earnings_dollars\tbenefits_dollars\tadmin_hours\teligible_households\tserved_households\tnotice_protected\tappeal_protected'
    controls=[]
    def add(name,text,kind='path'):
     controls.append(dict(name=name,input=text,kind=kind))
    def tsv(rows):return header+'\n'+'\n'.join('\t'.join(str(x).lower()for x in row)for row in rows)+'\n'
    for i,(earnings,b1,b2,cohort,admin,rights) in enumerate(itertools.product([(0,1),(20000,30000),(999999999,1000000000)],[0,6000,18000,1000000000],[0,6000,18000,1000000000],[(0,0),(1000,750),(1000000000,999999999)],[0,18,8760],[(True,True),(False,True),(True,False),(False,False)])):
     rows=[(earnings[0],b1,0,cohort[0],cohort[1],True,True),(earnings[1],b2,admin,cohort[0],cohort[1],*rights)]
     add('two-step-'+str(i),tsv(rows))
     if i%17==0:add('unsorted-'+str(i),tsv(rows[::-1]))
    for n in [2,3,5,100,101]:
     rows=[(i*100,10000-i*150,(i*7)%8761,0 if i%3==0 else 1000,0 if i%3==0 else (i*17)%1001,i%5!=0,i%7!=0)for i in range(n)]
     add('multi-step-'+str(n),tsv(rows));add('multi-unsorted-'+str(n),tsv(rows[::-1]))
    cedar=(w/'fixtures/cedar-benefit-path.tsv').read_text(encoding='utf8');add('original-cedar',cedar)
    for name,text in [('empty',''),('header-only',header+'\n'),('wrong-header','earnings\n0\t0\n'),('one-row',tsv([(0,0,0,0,0,True,True)])),('duplicate-earning',tsv([(1,1,0,1,1,True,True),(1,2,0,1,1,True,True)])),('signed-overflow',tsv([(0,0,0,1,1,True,True),(9223372036854775808,0,0,1,1,True,True)])),('sum-overflow',tsv([(0,0,0,1,1,True,True),(9223372036854775807,1,0,1,1,True,True)])),('served-too-many',tsv([(0,0,0,1,2,True,True),(1,0,0,1,1,True,True)])),('signed-negative',cedar.replace('30000\t6000','-1\t6000')),('bad-boolean',cedar.replace('true','TRUE')),('max-bytes','x'*65536),('embedded-nul',cedar+'\x00\n'),('unicode-comment','# café 😀\n'+cedar),('source-looking-comment','# source_id=USDA\n# evidence_label=official\n'+cedar),('crlf',cedar.replace('\n','\r\n')),('trailing-space',cedar+' '),('blank-lines','\n'+cedar+'\n'),('missing-cell',cedar.replace('30000\t6000','30000')),('limit-exceeds',tsv([(0,0,0,1,1,True,True),(1000000001,0,0,1,1,True,True)])),('burden-exceeds',tsv([(0,0,8761,1,1,True,True),(1,0,0,1,1,True,True)]))]:add(name,text)
    for start,end in itertools.product([2024,2025],repeat=2):add(f'snap-{start}-{end}',f'snap-source:{start}:{end}','snap')
    for text in ['',':','2023:2025','2026:2024','2024:2025\n','2024:2025:0','2024','02024:2025','+2024:2025','2024: 2025','2024:2025\x00','<script>','2024:2025\r','２０２４:2025']:
     add('snap-invalid-'+str(len(controls)),'snap-source:'+text,'snap')
    assert all(len(r['input'].encode())<=65536 for r in controls)
    return controls
