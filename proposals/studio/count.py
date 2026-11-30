#!/usr/bin/env python3
"""Count Rust lines the same way every time, old Studio and new.

    python3 count.py <dir> [<dir> ...]        one row per crate under each dir
    python3 count.py --total <dir> [...]      one row per dir given

Columns (tab separated):
    code    non-test code lines: not blank, not a comment-only line, not in a test
    test    code lines in tests (see below)
    tests   how many test functions (#[test], #[tokio::test], ... )
    total   every physical line of every .rs file
    path    the crate (the nearest folder with a Cargo.toml), or the dir given

What counts as a test: a file under tests/, benches/ or examples/; a file named
tests.rs, test.rs, *_test.rs or *_tests.rs; a folder named tests inside src; and
the body of any `#[cfg(test)] mod name { ... }`.

`target/`, `.git/` and `node_modules/` are skipped. Braces inside strings are not
understood, so a test module containing an unbalanced brace in a string is
miscounted by a few lines. That is the same on both sides of a comparison.

"Fewer lines" in the report always means the `code` column.
"""
import os
import re
import sys

SKIP_DIRS = {"target", ".git", "node_modules", ".direnv", ".devenv"}
TEST_DIRS = {"tests", "benches", "examples"}
TEST_FILE = re.compile(r"(^|_)tests?\.rs$")
TEST_FN = re.compile(r"^\s*#\[\s*(\w+::)*test\b")
CFG_TEST = re.compile(r"^\s*#\[\s*cfg\s*\(\s*(all\s*\(\s*)?test\b")
MOD_OPEN = re.compile(r"^\s*(pub(\([^)]*\))?\s+)?mod\s+\w+\s*\{")


def is_code(line, state):
    """True when the line holds code. `state` tracks a /* */ comment."""
    s = line.strip()
    if state["block"]:
        if "*/" in s:
            state["block"] = False
            s = s.split("*/", 1)[1].strip()
        else:
            return False
    if not s or s.startswith("//"):
        return False
    if s.startswith("/*"):
        if "*/" not in s:
            state["block"] = True
            return False
        s = s.split("*/", 1)[1].strip()
        return bool(s)
    return True


def count_file(path, whole_file_is_test):
    code = test = tests = total = 0
    state = {"block": False}
    pending_cfg_test = False
    depth = None  # brace depth inside a #[cfg(test)] mod, or None
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            lines = f.readlines()
    except OSError:
        return 0, 0, 0, 0
    for line in lines:
        total += 1
        if TEST_FN.match(line):
            tests += 1
        real = is_code(line, state)
        in_test = whole_file_is_test or depth is not None
        if depth is None and not whole_file_is_test:
            if CFG_TEST.match(line):
                pending_cfg_test = True
                in_test = True
            elif pending_cfg_test and MOD_OPEN.match(line):
                depth = 0
                in_test = True
                pending_cfg_test = False
            elif pending_cfg_test and real and not line.strip().startswith("#["):
                pending_cfg_test = False  # #[cfg(test)] on something that isn't a mod { }
        if depth is not None:
            depth += line.count("{") - line.count("}")
            if depth <= 0:
                depth = None
        if real:
            if in_test:
                test += 1
            else:
                code += 1
    return code, test, tests, total


def crate_of(path, root):
    d = os.path.dirname(path)
    while True:
        if os.path.exists(os.path.join(d, "Cargo.toml")):
            return d
        if os.path.abspath(d) == os.path.abspath(root) or os.path.dirname(d) == d:
            return root
        d = os.path.dirname(d)


def is_test_path(path, crate):
    rel = os.path.relpath(path, crate).split(os.sep)
    if any(part in TEST_DIRS for part in rel[:-1]):
        return True
    return bool(TEST_FILE.search(rel[-1]))


def walk(root):
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for name in sorted(filenames):
            if name.endswith(".rs"):
                yield os.path.join(dirpath, name)


def main(argv):
    total_only = "--total" in argv
    roots = [a for a in argv if not a.startswith("--")]
    if not roots:
        print(__doc__)
        return 2
    print("code\ttest\ttests\ttotal\tpath")
    grand = [0, 0, 0, 0]
    for root in roots:
        rows = {}
        for path in walk(root):
            crate = crate_of(path, root)
            key = root if total_only else crate
            c = count_file(path, is_test_path(path, crate))
            row = rows.setdefault(key, [0, 0, 0, 0])
            for i in range(4):
                row[i] += c[i]
        for key in sorted(rows):
            r = rows[key]
            print(f"{r[0]}\t{r[1]}\t{r[2]}\t{r[3]}\t{key}")
            for i in range(4):
                grand[i] += r[i]
    print(f"{grand[0]}\t{grand[1]}\t{grand[2]}\t{grand[3]}\tTOTAL")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
