"""Catch native paths interpolated into MEL in Rust host tests, including on Linux."""
from pathlib import Path
import re
import sys

# Match format strings containing MEL statements, including multiline calls.
FORMAT = re.compile(r'format!\s*\(\s*(?:r#+"(.*?)"#+|"((?:[^"\\]|\\.)*)")([^;]*);', re.S)
NATIVE = re.compile(r'\.(?:display|to_string_lossy|to_str)\(\)(?:\.\w+\(\))*\s*(?=[,);])')
BINDING = re.compile(r'\blet\s+(?:mut\s+)?(\w+)\s*=\s*([^;]+;)')


def violations(source):
    # Keep local bindings within their test instead of matching names in unrelated tests.
    for block in re.finditer(r'^[ \t]*fn\s+.*?(?=^[ \t]*fn\s+|\Z)', source, re.M | re.S):
        body = block.group()
        for call in FORMAT.finditer(body):
            template = call[1] or call[2]
            if ';' not in template or '{' not in template or '"' not in template:
                continue
            args = call[3]
            if NATIVE.search(args):
                yield block.start() + call.start()
                continue
            for binding in BINDING.finditer(body, 0, call.start()):
                name = binding[1]
                if NATIVE.search(binding[2]) and (
                    '{' + name + '}' in template or re.search(r',\s*&?' + name + r'\s*[,)]', args)
                ):
                    yield block.start() + call.start()
                    break


if __name__ == "__main__":
    assert list(violations(r'fn test() { format!("source \"{}\";", file.display()); }'))
    assert list(violations(r'fn test() { let p = file.to_string_lossy(); format!("source \"{p}\";"); }'))
    assert not list(violations(r'fn test() { format!("source {};", mel_path(&file)); }'))

    failed = False
    tests = Path(__file__).resolve().parents[2] / "crates/aztek_host/tests"
    for path in sorted(tests.rglob("*.rs")):
        source = path.read_text(encoding="utf-8")
        for offset in violations(source):
            line = source.count("\n", 0, offset) + 1
            print(f"{path}:{line}: use support::mel_path(&path) for a quoted MEL path")
            failed = True
    sys.exit(failed)
