"""Build a small browser task and native parity references from shared Rust."""
import json
import shutil
import subprocess
from aousc_source import verify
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
    for segment in ['appeals','district_civil','district_criminal_defendants','bankruptcy']:
        query='aousc-source:'+segment
        query_path=cache/'source-query.txt';query_path.write_bytes(query.encode())
        source_refs.append({'input':query,'canonical':output('cargo','run','--locked','--quiet','--','browser',str(query_path)).strip()})
    (cache/'source-results.json').write_text(json.dumps(source_refs),encoding='utf-8')
    subprocess.run(['cargo','build','--locked','--release','--target','wasm32-unknown-unknown','--lib'],cwd=ROOT,check=True)
    metadata=json.loads(output('cargo','metadata','--no-deps','--format-version','1'))
    dest=ROOT/'dist'/brand;(dest/'pkg').mkdir(parents=True,exist_ok=True)
    shutil.copy2(Path(metadata['target_directory'])/'wasm32-unknown-unknown/release'/f'{name}.wasm',dest/'pkg'/f'{name}.wasm')
    for path in (ROOT/'web').iterdir():
        if path.is_file():shutil.copy2(path,dest/path.name)
    for filename,target in [(config['fixture'],'example.tsv'),('browser-adverse.tsv','adverse.tsv')]:shutil.copy2(ROOT/'fixtures'/filename,dest/target)
    shutil.copytree(ROOT/'data/aousc',dest/'aousc',dirs_exist_ok=True)
    shutil.copy2(ROOT/'fixtures/official/aousc-fjcs-2025-caseflow.tsv',dest/'aousc/caseflow.tsv')
    shutil.copy2(ROOT/'LICENSE',dest/'LICENSE')
    provenance={'commit':output('git','rev-parse','HEAD').strip(),'dirty':bool(output('git','status','--porcelain').strip()),'rust':output('rustc','--version').strip(),'source':f'https://github.com/giodl73-repo/{brand}','synthetic_task':True,'official_source':'AOUSC-FJCS-2025-TOPLINES','source_custody':'aousc/custody.json','runtime_dependencies_added':[]}
    (dest/'provenance.json').write_text(json.dumps(provenance,indent=2),encoding='utf-8');(dest/'.nojekyll').touch()
    size=sum(p.stat().st_size for p in dest.rglob('*') if p.is_file())
    if size>=5_000_000:raise ValueError('Browser artifact exceeds 5 MB')
    print(f'{brand} Pages: {size:,} bytes')

if __name__=='__main__':main()
