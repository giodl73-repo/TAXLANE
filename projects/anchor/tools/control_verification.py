"""Independent integer/facet checks in addition to full native-byte parity."""
import json
from control_cases import SERVICE,ADEQUACY,fields

def observation(raw,threshold,at_most=False):
    if raw in ['missing','not-applicable']:state=raw;value=None
    else:state,number=raw.split(':');value=int(number)
    posture=('held' if state in ['missing','stale'] else 'not-applicable' if state=='not-applicable' else 'pass' if (value<=threshold if at_most else value>=threshold) else 'concern')
    return state,value,posture

def verify(cases,responses):
    assert len(cases)==len(responses);counts=dict(service=0,adequacy=0,source=0,errors=0)
    for case,response in zip(cases,responses):
        if not response['ok']:counts['errors']+=1;assert isinstance(response['value'],str);continue
        r=json.loads(response['value']);f=fields(case['input']) if case['kind']!='source' else {};counts[case['kind']]+=1
        if case['kind']=='service':
            assert r['population']==int(f['population']) and r['cohort_id']==f['cohort_id'] and r['source_label']==f['source_label']
            postures={}
            for side in ['baseline','alternative']:
                s=r[side];assert len(s['facets'])==11;postures[side]=[]
                for (facet,threshold),actual in zip(SERVICE,s['facets']):
                    state,value,posture=observation(f[side+'.'+facet],threshold,facet.endswith('_days'));postures[side].append(posture)
                    assert actual['evidence_state']==state and actual['observed']==value and actual['threshold']==threshold and actual['posture']==posture
                for key,value in [('pass_count',postures[side].count('pass')),('held_count',postures[side].count('held')),('concern_count',postures[side].count('concern'))]:assert s[key]==value
            rank={'pass':0,'not-applicable':0,'concern':1,'held':2};ids=[x['id'] for x in r['baseline']['facets']]
            for key,condition in [('improved_facets',lambda a,b:rank[b]<rank[a]),('worsened_facets',lambda a,b:rank[b]>rank[a]),('held_resolved_facets',lambda a,b:a=='held' and b in ['pass','concern'])]:assert r['comparison'][key]==[i for i,a,b in zip(ids,postures['baseline'],postures['alternative']) if condition(a,b)]
        elif case['kind']=='adequacy':
            ids=f['cohort_ids'].split(',');assert [c['id'] for c in r['cohorts']]==ids
            assert r['total_population']==sum(int(f['cohort.'+i+'.population']) for i in ids);assert r['adequacy_observations_changed']==0
            affected=[0]*6;held=[0]*6
            for cohort in r['cohorts']:
                prefix='cohort.'+cohort['id']+'.';population=int(f[prefix+'population']);assert cohort['population']==population;postures=[]
                for index,((facet,threshold),actual) in enumerate(zip(ADEQUACY,cohort['facets'])):
                    raw=f[prefix+'baseline.'+facet];assert f[prefix+'service_only.'+facet]==raw
                    state,value,posture=observation(raw,threshold);postures.append(posture)
                    assert actual['id']==facet and actual['evidence_state']==state and actual['observed_bps']==value and actual['threshold_bps']==threshold and actual['posture']==posture
                    if posture=='concern':affected[index]+=population
                    if posture=='held':held[index]+=population
                assert len(cohort['facets'])==6 and cohort['held_count']==postures.count('held') and cohort['concern_count']==postures.count('concern')
            assert [x['affected_population'] for x in r['facet_distribution']]==affected and [x['held_population'] for x in r['facet_distribution']]==held
        else:
            assert r['view']==case['input'].split(':')[1] and r['source_page_certified']=='2026-04-01'
            assert len(r['unobserved'])==9 and all(x is None for x in r['unobserved'].values())
            assert len(r['authority'])==9 and all(x is False for x in r['authority'].values())
            a=r['native']['aggregates'];assert a['oasdi_beneficiaries']==68500000 and a['retired_workers']==51800000 and a['disabled_workers']==7200000
            assert r['administration_millions']==dict(oasi=4900,di=2500)
            assert a['benefit_payments_millions']==1471400 and a['administrative_expenses_millions']==7400 and a['administrative_share_bps']==7400*10000//1471400
            assert a['average_retired_monthly_dollars']==1975 and a['average_disabled_monthly_dollars']==1581
            assert r['native']['publication_date']=='2026-03-30' and r['native']['evidence_state']=='current'
    return dict(successful=counts,scope='All successful service facets/thresholds/postures/counts/transitions, adequacy cohort populations/invariance/facet distribution and SSA eight quantities/ratio/time metadata/unknowns/false authorities independently checked. Full errors preserved by separate byte comparison; not a policy/source freshness qualification.')
