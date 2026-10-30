"""Build the synthetic aggregate browser task with the same Rust library as the CLI."""
import json
import shutil
import subprocess
from snap_source import verify
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    verify()
    subprocess.run(["cargo", "build", "--locked", "--release", "--target", "wasm32-unknown-unknown", "--lib"], cwd=ROOT, check=True)
    metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT))
    output = ROOT / "dist/LIFELINE"
    (output / "pkg").mkdir(parents=True, exist_ok=True)
    shutil.copy2(Path(metadata["target_directory"]) / "wasm32-unknown-unknown/release/lifeline.wasm", output / "pkg/lifeline.wasm")
    for name in ("index.html", "style.css", "app.js", "worker.js", "source.js"):
        shutil.copy2(ROOT / "web" / name, output / name)
    shutil.copy2(ROOT / "fixtures/cedar-benefit-path.tsv", output / "cedar.tsv")
    shutil.copy2(ROOT / "LICENSE", output / "LICENSE")
    def capture(*args):
        return subprocess.check_output(args, cwd=ROOT, text=True, encoding="utf-8").strip()
    cache=ROOT/'.cache';cache.mkdir(exist_ok=True)
    cedar=(ROOT/'fixtures/cedar-benefit-path.tsv').read_text(encoding='utf-8')
    edited=cedar.replace('30000\t6000','30000\t10000').replace('true\ttrue','false\ttrue')
    if edited==cedar:raise ValueError('Recovery reference edit no longer matches Cedar')
    path_refs=[]
    for text in [cedar,edited]:
        query_path=cache/'path-query.tsv';query_path.write_bytes(text.encode('utf-8'))
        path_refs.append({'input':text,'canonical':capture('cargo','run','--locked','--quiet','--bin','lifeline','--','browser',str(query_path))})
    (cache/'path-native-results.json').write_text(json.dumps(path_refs),encoding='utf-8')
    refs=[]
    for query in ['2024:2025','2025:2024','2024:2024','2025:2025']:
        source_input='snap-source:'+query
        query_path=cache/'source-query.txt';query_path.write_bytes(source_input.encode())
        refs.append({'input':source_input,'canonical':capture('cargo','run','--locked','--quiet','--bin','lifeline','--','browser',str(query_path))})
    (cache/'source-results.json').write_text(json.dumps(refs),encoding='utf-8')
    shutil.copytree(ROOT/'data/snap',output/'snap',dirs_exist_ok=True)
    shutil.copy2(ROOT/'fixtures/official/usda-fns-snap-2024-2025.tsv',output/'snap/annual.tsv')
    provenance = {"commit": capture("git", "rev-parse", "HEAD"), "dirty": bool(capture("git", "status", "--porcelain")), "rust": capture("rustc", "--version"), "source": "https://github.com/giodl73-repo/LIFELINE", "synthetic_task": True, "official_source": "USDA-FNS-SNAP-ANNUAL-2025", "source_custody": "snap/custody.json", "runtime_dependencies_added": []}
    (output / "provenance.json").write_text(json.dumps(provenance, indent=2), encoding="utf-8")
    (output / ".nojekyll").touch()
    size = sum(p.stat().st_size for p in output.rglob("*") if p.is_file())
    if size >= 5_000_000:
        raise ValueError("LIFELINE exceeds the 5 MB delivery budget")
    print(f"LIFELINE Pages artifact: {size:,} bytes")


if __name__ == "__main__":
    main()
