"""Broad controls for the original fictional chain and frozen closed selector."""
from pathlib import Path
from itertools import combinations

PROGRAMS=['compensation','pension_and_burial','education','insurance','home_loan_guaranty','veteran_readiness_and_employment']
HEADER='stage\tentered\tcompleted\tmedian_days\trural_access_bps\tcontinuity_bps\tappeal_protected\tclinical_safety_pass'

def generate(root):
    root=Path(root);base=(root/'fixtures/cedar-veteran-continuity.tsv').read_text(encoding='utf8');out=[]
    def add(name,text,expected=None):
        r=dict(name=name,input=text)
        if expected is not None:r['expected']=expected
        out.append(r)
    for preset in ['cedar-veteran-continuity','browser-adverse','browser-edited']:add('original-'+preset,(root/'fixtures'/(preset+'.tsv')).read_text(encoding='utf8'),'ok')
    lines=base.splitlines();indices=[i for i,line in enumerate(lines)if line and not line.startswith('#')and line!=HEADER]
    for row,index in enumerate(indices):
        for column in range(8):
            values=['','safe-id','a'*64,'a'*65,'has space','unsafe"name','café']if column==0 else ['true','false','TRUE','1','0','missing','']if column>=6 else ['0','1','6799','6800','6801','9999','10000','10001','1000000000','1000000001','18446744073709551615','18446744073709551616','-1','1.5','missing','true','false','+1','01']
            for value in values:
                changed=lines.copy();fields=changed[index].split('\t');fields[column]=value;changed[index]='\t'.join(fields);add(f'row-{row}-column-{column}-value-{value}', '\n'.join(changed)+'\n')
    for count in [1,2,3,4,10,100,101]:
        for start,step in [(1,0),(10000,0),(10000,1),(1000000000,1)]:
            rows=[HEADER];entered=start
            for i in range(count):
                completed=max(0,entered-step);rows.append(f'stage-{i}\t{entered}\t{completed}\t{i}\t{10000-i}\t{9999-i}\ttrue\ttrue');entered=completed
            add(f'chain-{count}-{start}-{step}','\n'.join(rows)+'\n','error'if count>100 else 'ok')
    for label,text,expected in [('empty','','error'),('comment','# comment\n','error'),('header',HEADER+'\n','error'),('crlf',base.replace('\n','\r\n'),'ok'),('unicode-comment','# café 😀\n'+base,'ok'),('blank-lines','\n'+base+'\n','ok'),('bad-header',base.replace(HEADER,'person_name'),'error'),('header-extra',base.replace(HEADER,HEADER+'\textra'),'error'),('extra-column',base.replace('referral\t10000','referral\textra\t10000'),'error'),('nul',base+'\x00\n','error'),('above-limit','x'*65537,'error'),('exact-limit',base+'#'+'x'*(65536-len(base.encode())-1),'ok')]:add(label,text,expected)
    for index in indices:add('missing-row-'+str(index),'\n'.join(x for i,x in enumerate(lines)if i!=index)+'\n')
    for size in range(7):
        for ids in combinations(PROGRAMS,size):
            add('source-'+str(len(out)),'abr-source:'+','.join(ids),'ok')
            if size>1:add('source-reordered-'+str(len(out)),'abr-source:'+','.join(reversed(ids)),'ok')
    for query in ['all','compensation,compensation',',',','.join(PROGRAMS+[PROGRAMS[0]]),'insurance:0','compensation\n','compensation ',' compensation','<script>','person_name','COMPENSATION','compensation\x00','x'*65525,'x'*65526]:add('source-invalid-'+str(len(out)),'abr-source:'+query,'error')
    assert len({r['name']for r in out})==len(out)and all(len(r['input'].encode())<=70000 for r in out)
    return out
