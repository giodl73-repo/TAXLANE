"""Independent integer expectations for original household/SNAP browser controls."""
import json

def verify(controls,raw):
    results=[json.loads(x)for x in raw.splitlines()]
    assert len(controls)==len(results)==1879
    def ratio(n,d):return (1 if n>=0 else -1)*(abs(n)*10000//d)
    snap={2024:dict(average_monthly_participation_thousands=41709,average_monthly_benefit_cents_per_person=18676,benefits_thousand_dollars=93475890,other_costs_thousand_dollars=6604920,total_costs_thousand_dollars=100080800),2025:dict(average_monthly_participation_thousands=42382,average_monthly_benefit_cents_per_person=18833,benefits_thousand_dollars=95782100,other_costs_thousand_dollars=6808270,total_costs_thousand_dollars=102590370)}
    path_count=snap_count=0
    for c,r in zip(controls,results):
     if not r['ok']:
      assert set(r)=={'ok','error'} and isinstance(r['error'],str) and r['error'];continue
     assert set(r)=={'ok','canonical','result'} and json.loads(r['canonical'])==r['result'];out=r['result']
     if c['kind']=='path':
      rows=[x.split('\t')for x in c['input'].splitlines()if x and not x.startswith(('#','earnings_dollars'))];rows=sorted(rows,key=lambda x:int(x[0]));expected=[]
      for i,row in enumerate(rows):
       e,b,a,n,s=map(int,row[:5]);notice,appeal=(x=='true'for x in row[5:]);resources=e+b
       expected.append(dict(earnings=e,benefits=b,resources=resources,resource_change=None if not i else resources-expected[-1]['resources'],admin_hours=a,eligible=n,served=s,notice=notice,appeal=appeal))
      assert out['rows']==expected
      deltas=[r['resource_change']for r in expected[1:]];shares=[int(r['served'])*10000//r['eligible']for r in expected if r['eligible']]
      assert out['analysis']==dict(schema='lifeline.benefit-continuity.v1',steps=len(rows),cliff_count=sum(v<0 for v in deltas),largest_cliff_dollars=max([0,*[-v for v in deltas if v<0]]),minimum_takeup_bps=min(shares,default=0),maximum_admin_hours=max(r['admin_hours']for r in expected),rights_floor_pass=all(r['notice']and r['appeal']for r in expected),reduced_participation_is_savings=False)
      assert out['takeup_assessed']==bool(shares) and out['evidence']=='user-editable synthetic aggregate scenario' and all(out[k]is False for k in ['savings_allowed','allocation_allowed','rate_change_allowed']);path_count+=1
     else:
      start,end=map(int,c['input'].removeprefix('snap-source:').split(':'));a,b=snap[start],snap[end]
      for name,year in [('start',start),('end',end)]:
       row=dict(fiscal_year=year,**snap[year]);row['accounting_residual_thousand_dollars']=row['total_costs_thousand_dollars']-row['benefits_thousand_dollars']-row['other_costs_thousand_dollars'];assert out[name]==row
      x=out['comparison']
      for field,key,label in [('average_monthly_participation_thousands','participation_change','end_average_monthly_participation_thousands'),('average_monthly_benefit_cents_per_person','average_benefit_change','end_average_monthly_benefit_cents_per_person'),('total_costs_thousand_dollars','total_cost_change','end_total_costs_thousand_dollars')]:
       assert x[label]==b[field] and x[key+'_bps']==ratio(b[field]-a[field],a[field])
      assert x['participation_change_thousands']==b['average_monthly_participation_thousands']-a['average_monthly_participation_thousands']
      assert x['average_benefit_change_cents']==b['average_monthly_benefit_cents_per_person']-a['average_monthly_benefit_cents_per_person']
      assert x['total_cost_change_thousand_dollars']==b['total_costs_thousand_dollars']-a['total_costs_thousand_dollars']
      assert x['end_benefit_share_bps']==ratio(b['benefits_thousand_dollars'],b['total_costs_thousand_dollars']) and x['end_other_cost_share_bps']==ratio(b['other_costs_thousand_dollars'],b['total_costs_thousand_dollars'])
      assert x['participation_is_takeup']is False and x['cost_change_is_savings']is False
      assert list(out['not_assessed'].values())==[None]*9 and list(out['authority'].values())==[False]*8 and out['source_data_as_of']=='2026-07-10' and out['subject_to_revision']is True;snap_count+=1
    receipt=dict(controls=len(controls),successful_path_accounting_checked=path_count,successful_source_comparisons_checked=snap_count,typed_errors=sum(not r['ok']for r in results),independent_integer_accounting_and_authority_checks=True,scope='Original complete response byte equality is separately verified against raw WASM. These checks independently validate chosen successful quantities/units/rights/unknowns, not source freshness, eligibility, causal effects, savings or fiscal admission.')
    return receipt
