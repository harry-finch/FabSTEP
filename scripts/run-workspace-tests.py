#!/usr/bin/env python3
"""Compile puis exécute toutes les suites Rust du workspace, plusieurs à la fois.

Cargo exécute les binaires de test l'un après l'autre. Chacun a son propre
processus et son propre noyau OCCT : ils peuvent donc tourner en parallèle.
La liste vient de Cargo, aucune suite n'est nommée ici.
"""

import argparse
import json
import os
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
import re
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parent.parent
CARGO = ["cargo", "test", "--workspace", "--offline", "--locked"]
RESULT = re.compile(r"^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;", re.M)


def suites(messages):
    """Binaires de test annoncés par Cargo, tests unitaires des bibliothèques d'abord."""
    found = {}
    for line in messages:
        if not line.startswith("{"):
            continue
        message = json.loads(line)
        if message.get("reason") != "compiler-artifact" or not message.get("executable"):
            continue
        if not message["profile"]["test"]:
            continue
        package = Path(message["manifest_path"]).parent
        kind, name = message["target"]["kind"][0], message["target"]["name"]
        found[message["executable"]] = (package, kind, name)
    return sorted(
        ((package, kind, name, binary) for binary, (package, kind, name) in found.items()),
        key=lambda suite: (suite[1] not in ("lib", "rlib"), suite[0].name, suite[2]),
    )


def counts(output):
    """Tests réussis et ignorés, ou None sans verdict complet de la suite."""
    verdict = RESULT.search(output)
    return (int(verdict[1]), int(verdict[2])) if verdict else None


def run(suite):
    package, _, _, binary = suite
    started = time.monotonic()
    done = subprocess.run(
        [binary],
        cwd=package,
        env={**os.environ, "CARGO_MANIFEST_DIR": str(package)},
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        errors="replace",
    )
    return done.returncode, done.stdout, time.monotonic() - started


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--jobs", type=int, default=min(4, os.cpu_count() or 1))
    jobs = parser.parse_args().jobs
    if jobs < 1:
        parser.error("--jobs doit valoir au moins 1")

    build = subprocess.run(
        [*CARGO, "--no-run", "--message-format=json-render-diagnostics"],
        cwd=ROOT,
        stdout=subprocess.PIPE,
        text=True,
    )
    if build.returncode:
        return build.returncode
    found = suites(build.stdout.splitlines())
    if not found:
        print("Aucune suite de tests trouvée.", file=sys.stderr)
        return 1

    passed = ignored = 0
    failed = []
    with ThreadPoolExecutor(jobs) as pool:
        pending = {pool.submit(run, suite): suite for suite in found}
        for future in as_completed(pending):
            package, kind, name, _ = pending[future]
            label = f"{package.name} {kind} {name}"
            code, output, seconds = future.result()
            verdict = counts(output)
            if code or verdict is None:
                failed.append(label)
                print(f"ÉCHEC {label} (code {code}, {seconds:.1f} s)\n{output}", flush=True)
                continue
            passed += verdict[0]
            ignored += verdict[1]
            print(f"ok {label} : {verdict[0]} réussis, {verdict[1]} ignorés, {seconds:.1f} s", flush=True)
    print(f"{len(found)} suites, {passed} tests réussis, {ignored} ignorés, {len(failed)} suite(s) en échec.", flush=True)
    if failed:
        print("En échec : " + ", ".join(sorted(failed)), file=sys.stderr)
        return 1
    return subprocess.run([*CARGO, "--doc"], cwd=ROOT).returncode


if __name__ == "__main__":
    sys.exit(main())
