"""Independent expected quantities for every successful complete response."""
import json
from control_cases import HEADER,PROGRAMS

AMOUNTS=[199720,3424,14051,137,5556,2653]

def verify(cases,rows):
    assert len(cases)==len(rows);counts=dict(synthetic=0,source=0,errors=0)
    for case,response in zip(cases,rows):
        if 'expected'in case:assert response['ok']==(case['expected']=='ok'),case['name']
        if not response['ok']:assert isinstance(response['value'],str)and response['value'];counts['errors']+=1;continue
        value=json.loads(response['value']);text=case['input']
        if text.startswith('abr-source:'):
            ids=text[len('abr-source:'):].split(',')if text[len('abr-source:'):]else [];selected=sum(amount for name,amount in zip(PROGRAMS,AMOUNTS)if name in ids);s=value['selection']
            assert value['schema']=='covenant.abr-source.v1'and value['fiscal_year']==2025 and value['source_page']==7 and value['cash_outlays']is False
            assert value['unit']=='millions of dollars obligated'and value['price_basis']=='FY2025 nominal dollars'and value['table_basis_changed_in']==2023
            assert value['insurance_scope']=='VI&I only'and value['home_loan_scope']=='Housing, Liquidating and NADL'
            assert s==dict(programs=len(ids),obligations_millions=selected,unselected_obligations_millions=225541-selected,share_bps=selected*10000//225541,empty=not ids)
            assert value['rows']==[dict(program=name,obligations_millions=amount,share_bps=amount*10000//225541,selected=name in ids)for name,amount in zip(PROGRAMS,AMOUNTS)]
            b=value['source_baseline'];assert b==dict(schema='covenant.official-program-scale.v1',source_id='VA-VBA-ABR-2025',evidence_label='official_aggregate',programs=6,calculated_total_obligations_millions=225541,published_total_obligations_millions=225541,reconciliation_difference_millions=0,largest_program='compensation',largest_program_obligations_millions=199720,largest_program_share_bps=8855,remaining_programs_obligations_millions=25821,obligations_prove_continuity=False,concentration_proves_overfunding=False)
            assert len(value['unobserved'])==9 and all(x is None for x in value['unobserved'].values())and len(value['authority'])==9 and all(x is False for x in value['authority'].values());counts['source']+=1
        else:
            raw=[line.split('\t')for line in text.splitlines()if line and not line.startswith('#')and not line.startswith('stage\t')]
            expected=[dict(name=r[0],entered=int(r[1]),completed=int(r[2]),median_days=int(r[3]),rural_access_bps=int(r[4]),continuity_bps=int(r[5]),appeal=r[6]=='true',clinical_safety=r[7]=='true')for r in raw]
            assert value['rows']==expected and value['schema']=='covenant.browser.v1'and value['evidence']=='editable synthetic aggregate scenario'
            # Rust max_by_key chooses the LAST row on equal loss; preserve that behavior.
            largest=max(enumerate(expected),key=lambda pair:(pair[1]['entered']-pair[1]['completed'],pair[0]))[1]
            assert value['analysis']==dict(schema='covenant.continuity-chain.v1',stages=len(expected),end_to_end_realization_bps=expected[-1]['completed']*10000//expected[0]['entered'],largest_loss_stage=largest['name'],largest_loss_people=largest['entered']-largest['completed'],longest_median_wait_days=max(r['median_days']for r in expected),rural_access_floor_bps=min(r['rural_access_bps']for r in expected),continuity_floor_bps=min(r['continuity_bps']for r in expected),rights_and_safety_pass=all(r['appeal']and r['clinical_safety']for r in expected),throughput_alone_is_success=False)
            assert value['authority']==dict(individual_decision=False,official_outcome=False,savings=False,allocation=False,rate_change=False);counts['synthetic']+=1
    return counts
