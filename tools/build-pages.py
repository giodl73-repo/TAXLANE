"""Build the bounded ANCHOR browser surface and native parity reference."""
import json
import shutil
import subprocess
from ssa_source import verify
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def output(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True, encoding="utf-8")


def main():
    verify()
    version = output("wasm-bindgen", "--version").strip()
    if version != "wasm-bindgen 0.2.127":
        raise ValueError(f"Unexpected binding generator: {version}")
    dest = ROOT / "dist/ANCHOR"
    dest.mkdir(parents=True, exist_ok=True)
    reference = {}
    for name, package, arguments in (
        ("service", "anchor-service-slice", ["assess", "fixtures/synthetic/cohort-service-path.fixture"]),
        ("adequacy", "anchor-adequacy-slice", ["compare", "fixtures/synthetic/cohort-adequacy-distribution.fixture"]),
    ):
        reference[name] = output("cargo", "run", "--locked", "--quiet", "-p", package, "--", *arguments)
    cache = ROOT / ".cache"
    cache.mkdir(exist_ok=True)
    (cache / "native-results.json").write_text(json.dumps(reference), encoding="utf-8")
    source_refs=[]
    for view in ['beneficiaries','payments','monthly-benefits']:
        query='ssa-source:'+view
        path=cache/'source-query.txt';path.write_bytes(query.encode())
        source_refs.append({'input':query,'canonical':output('cargo','run','--locked','--quiet','-p','anchor-program','--','ssa-source',str(path))})
    (cache/'source-results.json').write_text(json.dumps(source_refs),encoding='utf-8')
    shutil.copytree(ROOT/'data/ssa',dest/'ssa',dirs_exist_ok=True)
    shutil.copy2(ROOT/'fixtures/public/ssa-2025-highlights.fixture',dest/'ssa/admitted.fixture')
    subprocess.run(["cargo", "build", "--locked", "--release", "--target", "wasm32-unknown-unknown", "-p", "anchor-web"], cwd=ROOT, check=True)
    metadata = json.loads(output("cargo", "metadata", "--no-deps", "--format-version", "1"))
    wasm = Path(metadata["target_directory"]) / "wasm32-unknown-unknown/release/anchor_web.wasm"
    subprocess.run(["wasm-bindgen", str(wasm), "--target", "web", "--out-dir", str(dest / "pkg")], cwd=ROOT, check=True)
    for path in (ROOT / "web").iterdir():
        if path.is_file():
            shutil.copy2(path, dest / path.name)
    for name in ("cohort-service-path.fixture", "cohort-adequacy-distribution.fixture"):
        shutil.copy2(ROOT / "fixtures/synthetic" / name, dest / name)
    for name in ("LICENSE", "THIRD-PARTY-LICENSES.txt"):
        shutil.copy2(ROOT / name, dest / name)
    provenance = {
        "commit": output("git", "rev-parse", "HEAD").strip(),
        "dirty": bool(output("git", "status", "--porcelain").strip()),
        "rust": output("rustc", "--version").strip(), "bindings": version,
        "source": "https://github.com/giodl73-repo/ANCHOR", "synthetic_task": True, "official_source": "ssa-annual-statistical-supplement-2025-highlights", "source_custody": "ssa/custody.json",
    }
    (dest / "provenance.json").write_text(json.dumps(provenance, indent=2), encoding="utf-8")
    (dest / ".nojekyll").touch()
    size = sum(path.stat().st_size for path in dest.rglob("*") if path.is_file())
    if size >= 5_000_000:
        raise ValueError("Browser surface exceeds the 5 MB delivery budget")
    print(f"ANCHOR Pages: {size:,} bytes at {dest}")


if __name__ == "__main__":
    main()
