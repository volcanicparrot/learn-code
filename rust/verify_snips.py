#!/usr/bin/env python3
"""Verify every ```rust block in the roadmap docs.
Blocks are classified by an HTML comment marker placed before the fence:
  <!-- SNIP:OK -->     must compile (verbatim lib, else wrapped in fn _v() {})
  <!-- SNIP:ERR -->   must FAIL to compile (intentional-error examples)
  <!-- SNIP:FRAG -->   syntax illustration only, not compiled
Unmarked blocks default to OK.
Usage: python verify_snips.py [file ...]   (defaults to the 3 docs)
"""
import pathlib, re, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).parent
FILES = sys.argv[1:] or ["SYNTAX.md", "ROADMAP.md", "STACKOVERFLOW.md"]
BLOCK_RE = re.compile(r"(?:<!--\s*SNIP:(OK|ERR|FRAG)[^\n]*-->\s*)?```rust\n(.*?)```", re.S)

def try_compile(src: str, work: pathlib.Path) -> tuple[bool, str]:
    f = work / "snippet.rs"
    f.write_text(src, encoding="utf-8")
    r = subprocess.run(
        ["rustc", "--edition", "2024", "--crate-type", "lib", "--emit=metadata",
         "-A", "warnings", str(f), "-o", str(work / "out.rmeta")],
        capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=120,
    )
    return r.returncode == 0, r.stderr

def compiles(src: str, work: pathlib.Path) -> tuple[bool, str]:
    good, err = try_compile(src, work)
    if good:
        return True, ""
    wrapped = "fn __verify() {\n" + src + "\n}\n"
    good2, err2 = try_compile(wrapped, work)
    if good2:
        return True, ""
    return False, err2

def main() -> int:
    work = pathlib.Path(tempfile.mkdtemp(prefix="rustsnips"))
    ok = err_ok = frag = total = 0
    problems = []
    for name in FILES:
        p = pathlib.Path(name)
        text = (p if p.exists() else ROOT / p).read_text(encoding="utf-8")
        for i, (marker, block) in enumerate(BLOCK_RE.findall(text), 1):
            total += 1
            mode = marker or "OK"
            if mode == "FRAG":
                frag += 1
                continue
            good, err = compiles(block, work)
            first = err.strip().splitlines()[0] if err.strip() else ""
            if mode == "OK" and good:
                ok += 1
            elif mode == "ERR" and not good:
                err_ok += 1
            else:
                expect = "compile" if mode == "OK" else "FAIL to compile"
                problems.append(f"{name} block #{i} [{mode}] expected {expect}: {first}")
    print(f"compiled-OK {ok} | correctly-failing {err_ok} | fragments skipped {frag} | total {total}")
    if problems:
        print("\nPROBLEMS:")
        for p in problems:
            print(" -", p)
        return 1
    print("ALL SNIPPETS VERIFIED")
    return 0

if __name__ == "__main__":
    sys.exit(main())
