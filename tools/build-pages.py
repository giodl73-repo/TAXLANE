"""Build the bounded BASTION browser surface and native parity reference."""
import json
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def output(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True, encoding="utf-8")


def main():
    subprocess.run(['python','tools/verify-nato-source.py'],cwd=ROOT,check=True)
    version = output("wasm-bindgen", "--version").strip()
    if version != "wasm-bindgen 0.2.127":
        raise ValueError(f"Unexpected binding generator: {version}")
    dest = ROOT / "dist/BASTION"
    dest.mkdir(parents=True, exist_ok=True)
    reference = {}
    for name in ("readiness-remedies", "browser-missing", "browser-safety"):
        path=f"fixtures/synthetic/{name}.fixture"
        reference[name] = {"input":(ROOT/path).read_text(encoding="utf-8"), "canonical":output("cargo", "run", "--locked", "--quiet", "-p", "bastion-remedy-slice", "--bin", "bastion-remedies", "--", "compare", path)}
    source_reference = []
    for selected in ['france','united-kingdom','canada','nato-europe-canada','nato-total','none']:
        query = 'nato-source:' + selected
        query_path = ROOT / '.cache-nato-query.tmp'
        try:
            query_path.write_text(query,encoding='utf-8')
            source_reference.append({'input':query,'canonical':output('cargo','run','--locked','--quiet','-p','bastion-program','--bin','bastion-program','--','nato-source',str(query_path.resolve()))})
        finally:
            query_path.unlink(missing_ok=True)
    cache = ROOT / ".cache"
    cache.mkdir(exist_ok=True)
    (cache / "nato-native-results.json").write_text(json.dumps(source_reference),encoding="utf-8")
    (cache / "native-results.json").write_text(json.dumps(reference), encoding="utf-8")
    subprocess.run(["cargo", "build", "--locked", "--release", "--target", "wasm32-unknown-unknown", "-p", "bastion-web"], cwd=ROOT, check=True)
    metadata = json.loads(output("cargo", "metadata", "--no-deps", "--format-version", "1"))
    wasm = Path(metadata["target_directory"]) / "wasm32-unknown-unknown/release/bastion_web.wasm"
    subprocess.run(["wasm-bindgen", str(wasm), "--target", "web", "--out-dir", str(dest / "pkg")], cwd=ROOT, check=True)
    for path in (ROOT / "web").iterdir():
        if path.is_file():
            shutil.copy2(path, dest / path.name)
    for name in ("readiness-remedies.fixture", "browser-missing.fixture", "browser-safety.fixture"):
        shutil.copy2(ROOT / "fixtures/synthetic" / name, dest / name)
    for name in ("LICENSE", "THIRD-PARTY-LICENSES.txt"):
        shutil.copy2(ROOT / name, dest / name)
    shutil.copytree(ROOT / 'data/nato', dest / 'nato',dirs_exist_ok=True)
    shutil.copy2(ROOT / 'fixtures/public/nato-defence-expenditure-2025.fixture',dest / 'nato/source.fixture')
    provenance = {
        "commit": output("git", "rev-parse", "HEAD").strip(),
        "dirty": bool(output("git", "status", "--porcelain").strip()),
        "rust": output("rustc", "--version").strip(), "bindings": version,
        "source": "https://github.com/giodl73-repo/BASTION", "synthetic_remedy_task": True, "nato_source_task": "frozen 2025 public estimates; not readiness or targets",
    }
    (dest / "provenance.json").write_text(json.dumps(provenance, indent=2), encoding="utf-8")
    (dest / ".nojekyll").touch()
    size = sum(path.stat().st_size for path in dest.rglob("*") if path.is_file())
    if size >= 5_000_000:
        raise ValueError("Browser surface exceeds the 5 MB delivery budget")
    print(f"BASTION Pages: {size:,} bytes at {dest}")


if __name__ == "__main__":
    main()
