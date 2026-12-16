"""Record the public Pages output after the project's custody checks pass."""

import argparse
import hashlib
import json
from pathlib import Path


def write_receipt(site, output, host_revision, tree, staged_revision):
    provenance = json.loads((site / "provenance.json").read_text(encoding="utf-8"))
    if provenance.get("commit") != staged_revision or provenance.get("dirty") is not False:
        raise ValueError("Project provenance must identify the clean staged revision")

    files = {}
    for path in sorted(site.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"Unexpected symbolic link in the public runtime: {path}")
        if path.is_file() and path.name != ".nojekyll":
            data = path.read_bytes()
            files[path.relative_to(site).as_posix()] = {
                "bytes": len(data),
                "sha256": hashlib.sha256(data).hexdigest(),
            }
    if "index.html" not in files or not any(name.endswith(".wasm") for name in files):
        raise ValueError("The staged runtime must contain an entry page and WASM")

    receipt = {
        "schema": "taxlane.fiscal-runtime.v1",
        "workbench": site.name,
        "host_revision": host_revision,
        "source_tree": tree,
        "staged_revision": staged_revision,
        "files": files,
    }
    output.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("site", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("host_revision")
    parser.add_argument("tree")
    parser.add_argument("staged_revision")
    args = parser.parse_args()
    write_receipt(args.site, args.output, args.host_revision, args.tree, args.staged_revision)
