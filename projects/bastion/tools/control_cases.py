"""Original bounded fictional remedies and closed frozen expenditure controls."""
from pathlib import Path

FACETS=[('personnel-coverage',8500),('training-currency',8500),('asset-availability',8000),('maintenance-completion',8500),('spares-fill',8000),('logistics-reliability',8500),('supplier-resilience',7500),('interoperability',8500),('safety-compliance',9500)]
REMEDIES=['inventory-expansion','maintenance-spares','supplier-logistics']
def fields(text):return dict(line.split('=',1) for line in text.splitlines() if line and not line.startswith('#'))
def change(text,key,value):
    rows=text.splitlines();assert sum(r.startswith(key+'=') for r in rows)==1
    return '\n'.join(key+'='+str(value) if r.startswith(key+'=') else r for r in rows)+'\n'
def generate(root):
    root=Path(root);original=(root/'fixtures/synthetic/readiness-remedies.fixture').read_text(encoding='utf8');out=[]
    def add(name,text,kind='remedy'):out.append(dict(name=name,kind=kind,input=text))
    for preset in ['readiness-remedies','browser-missing','browser-safety']:add('original-'+preset,(root/'fixtures/synthetic'/(preset+'.fixture')).read_text(encoding='utf8'))
    for side in ['baseline',*['remedy.'+r for r in REMEDIES]]:
        for facet,threshold in FACETS:
            for state in ['missing','stale:0','stale:'+str(threshold),'current:0','current:'+str(threshold-1),'current:'+str(threshold),'current:'+str(threshold+1),'current:10000','current:10001','current:4294967295','current:4294967296','current:-1','current:1.5','not-applicable']:
                add(side+'-'+facet+'-'+state,change(original,side+'.'+facet,state))
    for remedy in REMEDIES:
        for key,maximum in [('resource-index',1000000),('lead-time-days',36500),('transition-burden-bps',10000)]:
            for state in ['missing','stale:0','stale:'+str(maximum),'current:0','current:1','current:'+str(maximum),'current:'+str(maximum+1),'current:4294967296','current:-1']:
                add(remedy+'-'+key+'-'+state,change(original,'remedy.'+remedy+'.'+key,state))
        for value in [0,9499,9500,9699,9700,9701,10000]:add('relative-safety-'+remedy+'-'+str(value),change(original,'remedy.'+remedy+'.safety-compliance','current:'+str(value)))
    for identity in ['source_label','package_id','mission_label']:
        for value in ['', 'another-example','A','has space','a'*65,'<script>','café']:add(identity+'-'+value,change(original,identity,value))
    for label,text in [('empty',''),('comment','# comment\n'),('crlf',original.replace('\n','\r\n')),('reversed','\n'.join(original.splitlines()[::-1])+'\n'),('blank-lines','\n'+original+'\n'),('unicode-comment','# café 😀\n'+original),('nul',original+'\x00\n'),('person-field',original+'person_name=example\n'),('unknown',original+'unknown=0\n'),('duplicate',original+'schema=bastion.synthetic-readiness-remedies.v1\n'),('bad-schema',change(original,'schema','unknown')),('exact-limit',original+'#'+'x'*(65536-len(original.encode())-1)),('above-limit','x'*65537)]:add(label,text)
    for line in original.splitlines():
        if line and not line.startswith('#'):add('missing-'+line.split('=',1)[0],original.replace(line+'\n','',1))
    for ids in [','.join(REMEDIES[:2]),','.join(REMEDIES+[REMEDIES[0]]),','.join(REMEDIES[::-1])]:add('ids-'+ids,change(original,'remedy_ids',ids))
    for count in [3,4,8,9]:
        names=['example-'+str(i) for i in range(count)];text='schema=bastion.synthetic-readiness-remedies.v1\nsource_label=safe-synthetic-bastion-v2\npackage_id=cedar-support-package\nmission_label=disaster-relief-support\nremedy_ids='+','.join(names)+'\n'
        for facet,threshold in FACETS:text+='baseline.'+facet+'=current:'+str(threshold)+'\n'
        for i,name in enumerate(names):
            for key in ['resource-index','lead-time-days','transition-burden-bps']:text+='remedy.'+name+'.'+key+'=current:'+str(i)+'\n'
            for facet,threshold in FACETS:text+='remedy.'+name+'.'+facet+'='+['missing','stale:'+str(threshold),'current:'+str(threshold-1),'current:'+str(threshold),'current:10000'][i%5]+'\n'
        add('remedy-count-'+str(count),text)
    for selected in ['france','united-kingdom','canada','nato-europe-canada','nato-total','none']:add('nato-'+selected,'nato-source:'+selected,'nato')
    for query in ['',':','nato-source:','nato-source:all','nato-source:us','nato-source:france\n','nato-source:france\r\n','nato-source:france:canada',' nato-source:france','nato-source:france ','NATO-SOURCE:france','nato-source:<script>','person_name=example','nato-source:france\x00','x'*65536,'x'*65537]:add('nato-invalid-'+str(len(out)),query,'nato')
    assert len({r['name'] for r in out})==len(out) and all(len(r['input'].encode())<=70000 for r in out)
    return out
