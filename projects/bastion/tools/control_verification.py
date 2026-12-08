"""Independent integer/hold/authority expectations for the original controls."""
import json
from control_cases import FACETS,fields

def observation(raw):
    if raw=='missing':return dict(state='missing',value=None)
    state,value=raw.split(':');return dict(state=state,value=int(value))
def readiness(values):
    held=[name for (name,threshold),value in zip(FACETS,values) if value['state']!='current']
    if held:return dict(posture='held',readiness_floor_bps=None,bottlenecks=[],concern_count=0,held_facets=held)
    floor=min(v['value'] for v in values);concerns=sum(v['value']<threshold for v,(name,threshold) in zip(values,FACETS))
    return dict(posture='needs-attention' if concerns else 'assessable',readiness_floor_bps=floor,bottlenecks=[name for (name,threshold),v in zip(FACETS,values) if v['value']==floor],concern_count=concerns,held_facets=[])
def verify(cases,responses):
    assert len(cases)==len(responses);counts=dict(remedy=0,nato=0,errors=0)
    for case,response in zip(cases,responses):
        assert isinstance(response['value'],str)
        if not response['ok']:counts['errors']+=1;continue
        r=json.loads(response['value']);counts[case['kind']]+=1
        if case['kind']=='remedy':
            f=fields(case['input']);assert r['schema']=='bastion.readiness-remedy-comparison.v1'
            assert r['source_label']=='safe-synthetic-bastion-v2' and r['package_id']=='cedar-support-package' and r['mission_label']=='disaster-relief-support'
            assert r['comparison_rule']=='no-remedy-selected' and len(r['authority'])==8 and all(v is False for v in r['authority'].values())
            def facets(prefix,actual):
                assert len(actual)==9;values=[]
                for (name,threshold),a in zip(FACETS,actual):
                    value=observation(f[prefix+'.'+name]);assert a==dict(id=name,observation=value,threshold_bps=threshold);values.append(value)
                return values
            baseline=facets('baseline',r['baseline']['facets']);expected=readiness(baseline)
            for k,v in expected.items():assert r['baseline'][k]==v,(case['name'],k)
            assert [a['id'] for a in r['remedies']]==f['remedy_ids'].split(',')
            for remedy in r['remedies']:
                prefix='remedy.'+remedy['id'];values=facets(prefix,remedy['facets']);expected=readiness(values);metadata=[]
                for key in ['resource-index','lead-time-days','transition-burden-bps']:
                    value=observation(f[prefix+'.'+key]);assert remedy[key.replace('-','_')]==value;metadata.append(value)
                regression=baseline[-1]['state']=='current' and values[-1]['state']=='current' and values[-1]['value']<baseline[-1]['value'];assert remedy['safety_regression']==regression
                held=expected['posture']=='held' or any(v['state']!='current' for v in metadata) or regression
                floor=None if held else expected['readiness_floor_bps'];assert remedy['readiness_floor_bps']==floor
                assert remedy['floor_change_bps']==(floor-r['baseline']['readiness_floor_bps'] if floor is not None and r['baseline']['readiness_floor_bps'] is not None else None)
                assert remedy['posture']==('held' if held else expected['posture']) and remedy['bottlenecks']==([] if held else expected['bottlenecks'])
                assert remedy['concern_count']==expected['concern_count'] and remedy['held_facets']==expected['held_facets']
        else:
            assert r['schema']=='bastion.nato-source-browser.v1' and r['information_cutoff']=='2025-06-03' and r['fixture_publication_date']=='2025-08-28' and r['fixture_publication_date_verified_by_pdf'] is False
            assert r['table_pages']==[9,14,15] and r['gdp_denominator']=='GDP' and r['gdp_price_basis']=='2021 prices (Table 3)' and r['category_denominator']=='US defence expenditure' and r['overlapping_groups_additive'] is False
            assert len(r['observations'])==8 and all(v is None for v in r['observations'].values()) and len(r['authority'])==9 and all(v is False for v in r['authority'].values())
            full=r['full'];assert full['us_gdp_bps']==322 and full['estimate_state']=='2025-estimate' and full['peer_use']=='diagnostic-not-target' and all(v is False for v in full['authority'].values())
            expected=[dict(id=name,gdp_bps=value,us_gap_bps=322-value) for name,value in [('france',205),('united-kingdom',240),('canada',201),('nato-europe-canada',227),('nato-total',276)]]
            assert full['peers']==expected and full['us_category_distribution']==dict(equipment_bps=2969,personnel_bps=2731,infrastructure_bps=187,other_bps=4112,rounding_residual_bps=2969+2731+187+4112-10000)
            selection=case['input'].split(':')[1];assert r['empty_selection']==(selection=='none') and r['selected']==(None if selection=='none' else next(x for x in expected if x['id']==selection))
    return dict(successful=counts,scope='Every successful fictional facet/threshold/observation, readiness minimum/holds/concerns/bottleneck, original metadata/safety/relative change and false authority; all frozen source cells/gaps/denominators/rounding/selection/nulls/authorities. Error strings separately anchored; no real-world or operational validation.')
