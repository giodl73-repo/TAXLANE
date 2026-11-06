# Original source-verifier input

This directory preserves the exact pure Python wheel already pinned by
`tools/requirements-source.txt`, with its complete sixty-file inventory and
original BSD license. No dependency is upgraded. CPython3.12+ needs no mandatory
transitive package for this wheel; optional extras are not enabled. Rust has no
external dependency packages in the original workspace.

From an authorized complete private checkout or received source tree:

```powershell
python tools/build_inputs.py --inputs ../new-lifeline-python-inputs --verify-pdf
```

Use a new destination outside source and build outputs. Reception verifies the
original wheel, every wheel RECORD hash/size, original requirement, complete
grant and manifest before writing. It executes no received code. `--verify-pdf`
is the explicit separate build operation: a `python -I -S` subprocess reads the
verified pure wheel directly, without pip, installation, PYTHONPATH, user/system
site packages or dependency network access. It runs the unchanged verifier over
the unchanged original frozen SNAP PDF/derived rows. Repeat with `--readback`
to verify an existing owned input folder rather than overwrite it.

The interpreter/stdlib, Rust toolchain/target/linker and optional browser-test
tools remain separately installed prerequisites. Wheel/hash identity establishes
content identity, not source freshness, eligibility, savings or fiscal authority.
This is private source/build custody, not permission to add private inputs to Pages.
