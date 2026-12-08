"""Build a small browser task and native parity references from shared Rust."""
import json
import shutil
import subprocess
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]

def output(*args):
    return subprocess.check_output(args,cwd=ROOT,text=True,encoding='utf-8')

def main():
    subprocess.run(['python','tools/verify-regional-source.py'],cwd=ROOT,check=True)
    config=json.loads((ROOT/'browser-build.json').read_text())
    name=config['name'];brand=name.upper()
    refs=[]
    for filename in [config['fixture'],'browser-adverse.tsv','browser-edited.tsv']:
        path='fixtures/'+filename
        refs.append({'input':(ROOT/path).read_text(),'canonical':output('cargo','run','--locked','--quiet','--','browser',path).strip()})
    all_ids='east_asia_and_oceania,europe_and_eurasia,middle_east_and_north_africa,south_and_central_asia,sub_saharan_africa,western_hemisphere,world'
    queries=[f'regional-source:{v}:{ids}' for v in ['historical','captured'] for ids in [all_ids,'world,south_and_central_asia','europe_and_eurasia,sub_saharan_africa','']]
    source_refs=[]
    for query in queries:
        query_path=ROOT/'.cache-regional-query.tmp'
        try:
            query_path.write_text(query,encoding='utf-8')
            source_refs.append({'input':query,'canonical':output('cargo','run','--locked','--quiet','--','regional-browser',str(query_path.resolve())).strip()})
        finally:
            query_path.unlink(missing_ok=True)
    cache=ROOT/'.cache';cache.mkdir(exist_ok=True)
    (cache/'regional-native-results.json').write_text(json.dumps(source_refs),encoding='utf-8')
    (cache/'native-results.json').write_text(json.dumps(refs),encoding='utf-8')
    subprocess.run(['cargo','build','--locked','--release','--target','wasm32-unknown-unknown','--lib'],cwd=ROOT,check=True)
    metadata=json.loads(output('cargo','metadata','--no-deps','--format-version','1'))
    dest=ROOT/'dist'/brand;(dest/'pkg').mkdir(parents=True,exist_ok=True)
    shutil.copy2(Path(metadata['target_directory'])/'wasm32-unknown-unknown/release'/f'{name}.wasm',dest/'pkg'/f'{name}.wasm')
    for path in (ROOT/'web').iterdir():
        if path.is_file():shutil.copy2(path,dest/path.name)
    for filename,target in [(config['fixture'],'example.tsv'),('browser-adverse.tsv','adverse.tsv')]:shutil.copy2(ROOT/'fixtures'/filename,dest/target)
    shutil.copytree(ROOT/'data/foreign-assistance',dest/'regional',dirs_exist_ok=True)
    for filename,target in [('foreignassistance-fy2024-regions.tsv','historical.tsv'),('foreignassistance-fy2024-regions-2026-10-26.tsv','captured.tsv')]:shutil.copy2(ROOT/'fixtures/official'/filename,dest/'regional'/target)
    shutil.copy2(ROOT/'LICENSE',dest/'LICENSE')
    provenance={'commit':output('git','rev-parse','HEAD').strip(),'dirty':bool(output('git','status','--porcelain').strip()),'rust':output('rustc','--version').strip(),'source':f'https://github.com/giodl73-repo/{brand}','synthetic_task':True,'regional_source_task':'two frozen FY2024 captures; historical original unavailable; captured raw verified offline','runtime_dependencies_added':[]}
    (dest/'provenance.json').write_text(json.dumps(provenance,indent=2),encoding='utf-8');(dest/'.nojekyll').touch()
    size=sum(p.stat().st_size for p in dest.rglob('*') if p.is_file())
    if size>=5_000_000:raise ValueError('Browser artifact exceeds 5 MB')
    print(f'{brand} Pages: {size:,} bytes')

if __name__=='__main__':main()
