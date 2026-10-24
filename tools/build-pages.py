"""Build the synthetic aggregate browser task with the same Rust library as the CLI."""
import json
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    subprocess.run(["cargo", "build", "--locked", "--release", "--target", "wasm32-unknown-unknown", "--lib"], cwd=ROOT, check=True)
    metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT))
    output = ROOT / "dist/LIFELINE"
    (output / "pkg").mkdir(parents=True, exist_ok=True)
    shutil.copy2(Path(metadata["target_directory"]) / "wasm32-unknown-unknown/release/lifeline.wasm", output / "pkg/lifeline.wasm")
    for name in ("index.html", "style.css", "app.js", "worker.js"):
        shutil.copy2(ROOT / "web" / name, output / name)
    shutil.copy2(ROOT / "fixtures/cedar-benefit-path.tsv", output / "cedar.tsv")
    shutil.copy2(ROOT / "LICENSE", output / "LICENSE")
    def capture(*args):
        return subprocess.check_output(args, cwd=ROOT, text=True, encoding="utf-8").strip()
    provenance = {"commit": capture("git", "rev-parse", "HEAD"), "dirty": bool(capture("git", "status", "--porcelain")), "rust": capture("rustc", "--version"), "source": "https://github.com/giodl73-repo/LIFELINE", "synthetic": True}
    (output / "provenance.json").write_text(json.dumps(provenance, indent=2), encoding="utf-8")
    (output / ".nojekyll").touch()
    size = sum(p.stat().st_size for p in output.rglob("*") if p.is_file())
    if size >= 5_000_000:
        raise ValueError("LIFELINE exceeds the 5 MB delivery budget")
    print(f"LIFELINE Pages artifact: {size:,} bytes")


if __name__ == "__main__":
    main()
