"""Deterministic controls for the original three ANCHOR browser adapters."""
from pathlib import Path

SERVICE = [('retirement.replacement_bps',5000),('retirement.notice_access_bps',8500),('retirement.claim_completion_bps',9000),('retirement.decision_days',60),('retirement.payment_accuracy_bps',9800),('retirement.appeal_access_bps',8000),('disability.notice_access_bps',8500),('disability.accommodation_bps',8500),('disability.decision_days',120),('disability.payment_continuity_bps',9500),('disability.appeal_access_bps',8000)]
ADEQUACY=[('poverty-protection',8000),('income-replacement',7500),('housing-affordability',7000),('health-cost-protection',7000),('caregiving-support',6500),('longevity-resilience',7500)]
COHORTS=['near-retirement-renters','retired-fixed-income','disabled-worker-caregivers']

def fields(text):return dict(line.split('=',1) for line in text.splitlines() if line and not line.startswith('#'))
def change(text,key,value):
    rows=text.splitlines();assert sum(r.startswith(key+'=') for r in rows)==1
    return '\n'.join(key+'='+str(value) if r.startswith(key+'=') else r for r in rows)+'\n'

def generate(root):
    root=Path(root);service=(root/'fixtures/synthetic/cohort-service-path.fixture').read_text(encoding='utf8');adequacy=(root/'fixtures/synthetic/cohort-adequacy-distribution.fixture').read_text(encoding='utf8');out=[]
    def add(name,kind,text):out.append(dict(name=name,kind=kind,input=text))
    add('original-service','service',service);add('original-adequacy','adequacy',adequacy)
    for side in ['baseline','alternative']:
        for facet,threshold in SERVICE:
            for value in ['missing','not-applicable','stale:0','stale:'+str(threshold),'current:0','current:'+str(threshold-1),'current:'+str(threshold),'current:'+str(threshold+1),'current:10000','current:10001','current:4294967295','current:4294967296','current:-1','current:1.5','CURRENT:8500']:
                add(side+'-'+facet+'-'+value,'service',change(service,side+'.'+facet,value))
    for cohort in COHORTS:
        for facet,threshold in ADEQUACY:
            for value in ['missing','not-applicable','stale:0','stale:'+str(threshold),'current:0','current:'+str(threshold-1),'current:'+str(threshold),'current:'+str(threshold+1),'current:10000','current:10001','current:65535','current:65536','current:-1','current:1.5']:
                text=change(adequacy,'cohort.'+cohort+'.baseline.'+facet,value);text=change(text,'cohort.'+cohort+'.service_only.'+facet,value);add(cohort+'-'+facet+'-'+value,'adequacy',text)
            add('invariance-'+cohort+'-'+facet,'adequacy',change(adequacy,'cohort.'+cohort+'.service_only.'+facet,'current:'+str(threshold)))
    for kind,text,key in [('service',service,'population'),('adequacy',adequacy,'cohort.'+COHORTS[0]+'.population')]:
        for value in [0,1,100000000,100000001,18446744073709551615,18446744073709551616,-1,'abc']:
            add(kind+'-population-'+str(value),kind,change(text,key,value))
        for field in ['source_label','cohort_id' if kind=='service' else 'scenario_id']:
            for value in ['', 'a', 'a'*64,'a'*65,'A','has space','<script>','café','safe-synthetic-anchor-v1']:
                add(kind+'-'+field+'-'+value,kind,change(text,field,value))
        for label,value in [('empty',''),('comment','# comment\n'),('crlf',text.replace('\n','\r\n')),('reversed','\n'.join(text.splitlines()[::-1])+'\n'),('blank-lines','\n'+text+'\n'),('unicode-comment','# café 😀\n'+text),('nul',text+'\x00\n'),('person',text+'person_name=example\n'),('unknown',text+'unknown=0\n'),('duplicate',text+'schema='+fields(text)['schema']+'\n'),('bad-schema',change(text,'schema','unknown')),('exact-limit',text+'#'+'x'*(65536-len(text.encode())-1)),('above-limit','x'*65537)]:add(kind+'-'+label,kind,value)
        for line in text.splitlines():
            if line and not line.startswith('#'):add(kind+'-missing-'+line.split('=',1)[0],kind,text.replace(line+'\n','',1))
    for value in [0,1,10,100,101,65535,65536,-1]:add('horizon-'+str(value),'adequacy',change(adequacy,'horizon_years',value))
    for ids in [','.join(COHORTS[:2]),','.join(COHORTS+[COHORTS[0]]),','.join(COHORTS[::-1])]:add('cohort-list-'+ids,'adequacy',change(adequacy,'cohort_ids',ids))
    # Three through sixteen admitted cohort tails, then the original rejection at17.
    for count in [3,4,16,17]:
        names=['cohort-'+str(i) for i in range(count)];text='schema=anchor.synthetic-adequacy-distribution.v1\nsource_label=safe-synthetic-control\nscenario_id=tail-boundary\nhorizon_years=10\ncohort_ids='+','.join(names)+'\n'
        for i,name in enumerate(names):
            text+='cohort.'+name+'.population='+str(1+i)+'\n'
            for facet,threshold in ADEQUACY:
                state=['missing','not-applicable','stale:'+str(threshold),'current:'+str(threshold-1),'current:'+str(threshold)][i%5]
                for side in ['baseline','service_only']:text+='cohort.'+name+'.'+side+'.'+facet+'='+state+'\n'
        add('cohort-count-'+str(count),'adequacy',text)
    for query in ['ssa-source:beneficiaries','ssa-source:payments','ssa-source:monthly-benefits','','ssa-source:all','ssa-source:payments\n','ssa-source:payments\r\n','ssa-source:payments:0','ssa-source:beneficiaries ',' ssa-source:payments','SSA-SOURCE:payments','person_name=example','ssa-source:<script>','ssa-source:payments\x00','x'*65536,'x'*65537]:add('source-'+str(len(out)),'source',query)
    assert len({r['name'] for r in out})==len(out)
    assert all(len(r['input'].encode())<=70000 for r in out)
    return out
