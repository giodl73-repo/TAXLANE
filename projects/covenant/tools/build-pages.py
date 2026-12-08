"""Build a small browser task and native parity references from shared Rust."""
import json
import shutil
import subprocess
import hashlib
from abr_source import verify
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]

def output(*args):
    return subprocess.check_output(args,cwd=ROOT,text=True,encoding='utf-8')

def main():
    verify()
    config=json.loads((ROOT/'browser-build.json').read_text())
    name=config['name'];brand=name.upper()
    refs=[]
    for filename in [config['fixture'],'browser-adverse.tsv','browser-edited.tsv']:
        path='fixtures/'+filename
        refs.append({'input':(ROOT/path).read_text(),'canonical':output('cargo','run','--locked','--quiet','--','browser',path).strip()})
    cache=ROOT/'.cache';cache.mkdir(exist_ok=True)
    (cache/'native-results.json').write_text(json.dumps(refs),encoding='utf-8')
    source_refs=[]
    for query in ['compensation,pension_and_burial,education,insurance,home_loan_guaranty,veteran_readiness_and_employment','compensation','education,insurance','']:
        source_input='abr-source:'+query
        query_path=cache/'source-query.txt';query_path.write_bytes(source_input.encode())
        source_refs.append({'input':source_input,'canonical':output('cargo','run','--locked','--quiet','--','browser',str(query_path)).strip()})
    (cache/'source-results.json').write_text(json.dumps(source_refs),encoding='utf-8')
    subprocess.run(['cargo','build','--locked','--release','--target','wasm32-unknown-unknown','--lib'],cwd=ROOT,check=True)
    metadata=json.loads(output('cargo','metadata','--no-deps','--format-version','1'))
    dest=ROOT/'dist'/brand;(dest/'pkg').mkdir(parents=True,exist_ok=True)
    shutil.copy2(Path(metadata['target_directory'])/'wasm32-unknown-unknown/release'/f'{name}.wasm',dest/'pkg'/f'{name}.wasm')
    for path in (ROOT/'web').iterdir():
        if path.is_file():shutil.copy2(path,dest/path.name)
    for filename,target in [(config['fixture'],'example.tsv'),('browser-adverse.tsv','adverse.tsv')]:shutil.copy2(ROOT/'fixtures'/filename,dest/target)
    (dest/'abr').mkdir(exist_ok=True)
    for file in ['custody.json','page-7.png','SOURCE-NOTICE.txt']:
        shutil.copy2(ROOT/'data/abr'/file,dest/'abr'/file)
    shutil.copy2(ROOT/'fixtures/official/va-vba-abr-2025-program-scale.tsv',dest/'abr/programs.tsv')
    original_name='2025-abr-'+hashlib.sha256((ROOT/'data/abr/2025-abr.pdf').read_bytes()).hexdigest()[:12]+'.pdf'
    shutil.copy2(ROOT/'data/abr/2025-abr.pdf',dest/'abr'/original_name)
    shutil.copy2(ROOT/'LICENSE',dest/'LICENSE')
    provenance={'commit':output('git','rev-parse','HEAD').strip(),'dirty':bool(output('git','status','--porcelain').strip()),'rust':output('rustc','--version').strip(),'source':f'https://github.com/giodl73-repo/{brand}','synthetic_task':True,'official_source':'VA-VBA-ABR-2025','source_custody':'abr/custody.json','original_report_url':f'https://giodl73-repo.github.io/{brand}/abr/{original_name}','runtime_dependencies_added':[]}
    (dest/'provenance.json').write_text(json.dumps(provenance,indent=2),encoding='utf-8');(dest/'.nojekyll').touch()
    size=sum(p.stat().st_size for p in dest.rglob('*') if p.is_file())
    original_bytes=(dest/'abr'/original_name).stat().st_size
    if size-original_bytes>=5_000_000 or original_bytes>=15_000_000 or size>=20_000_000:raise ValueError('Interactive/original/complete artifact exceeds separate 5/15/20 MB budgets')
    print(f'{brand} Pages: {size:,} bytes; interactive {size-original_bytes:,}; optional original {original_bytes:,}')

if __name__=='__main__':main()
