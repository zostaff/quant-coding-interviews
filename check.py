"""Compile each selected solution once, then check every input/output fixture."""
import argparse
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent
LANGUAGES = ("python", "cpp", "rust")


def matches(actual, expected, tolerance):
    words, reference = actual.split(), expected.split()
    if tolerance is None:
        return words == reference
    if len(words) != len(reference):
        return False
    try:
        return all(math.isclose(float(x), float(y), abs_tol=tolerance, rel_tol=0)
                   for x, y in zip(words, reference))
    except ValueError:
        return False


def command(folder, lang, binary):
    if lang == "python":
        return [sys.executable, str(folder / "solution.py")]
    if lang == "cpp":
        build = [os.environ.get("CXX", "c++"), "-std=c++17", str(folder / "solution.cpp")]
    else:
        build = ["rustc", "--edition=2021", str(folder / "solution.rs")]
    subprocess.run(build + ["-o", str(binary)], check=True, timeout=120)
    return [str(binary)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    folders = {p.name: p for p in (ROOT / "problems").iterdir() if p.is_dir() and (p / "tests.json").is_file()}
    parser.add_argument("problem", nargs="?", help="problem directory name")
    parser.add_argument("--lang", choices=LANGUAGES)
    args = parser.parse_args()
    if args.problem and args.problem not in folders:
        parser.error("unknown problem: " + args.problem)
    selected = [folders[args.problem]] if args.problem else sorted(folders.values())
    passed = 0
    failed = []
    with tempfile.TemporaryDirectory() as work:
        for folder in selected:
            fixture = json.loads((folder / "tests.json").read_text())
            for lang in ([args.lang] if args.lang else LANGUAGES):
                try:
                    run = command(folder, lang, Path(work) / "solution")
                    for i, case in enumerate(fixture["cases"], 1):
                        result = subprocess.run(run, input=case["input"], capture_output=True,
                                                text=True, timeout=5, check=True)
                        if not matches(result.stdout, case["output"], fixture["absolute_tolerance"]):
                            raise ValueError(f'case {i}: expected {case["output"]!r}, got {result.stdout!r}')
                        passed += 1
                except (ValueError, OSError, subprocess.SubprocessError) as error:
                    failed.append(f"{folder.name}/{lang}: {error}")
                    print(failed[-1], file=sys.stderr, flush=True)
    print(f"{passed} checks passed; {len(failed)} solutions failed.")
    return int(bool(failed))


if __name__ == "__main__":
    sys.exit(main())
