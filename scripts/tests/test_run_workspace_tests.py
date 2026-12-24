import importlib.util
import json
from pathlib import Path
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "run-workspace-tests.py"
spec = importlib.util.spec_from_file_location("run_workspace_tests", SCRIPT)
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


def artifact(package, kind, name, executable, test=True):
    return json.dumps({
        "reason": "compiler-artifact",
        "manifest_path": f"/repo/crates/{package}/Cargo.toml",
        "target": {"kind": [kind], "name": name},
        "profile": {"test": test},
        "executable": executable,
    })


class RunWorkspaceTests(unittest.TestCase):
    def test_keeps_every_test_binary_and_starts_with_unit_tests(self):
        found = runner.suites([
            "bruit de compilation",
            json.dumps({"reason": "build-script-executed"}),
            artifact("app", "test", "automatic", "/t/automatic-1"),
            artifact("core", "test", "automatic", "/t/automatic-2"),
            artifact("app", "lib", "fabstep_app", "/t/app-3"),
            artifact("app", "lib", "fabstep_app", None),
            artifact("cli", "bin", "fabstep", "/t/fabstep", test=False),
        ])
        self.assertEqual(
            [(package.name, kind, binary) for package, kind, _, binary in found],
            [("app", "lib", "/t/app-3"), ("app", "test", "/t/automatic-1"), ("core", "test", "/t/automatic-2")],
        )

    def test_requires_a_complete_successful_verdict(self):
        ok = "test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out"
        self.assertEqual(runner.counts(ok), (3, 1))
        self.assertIsNone(runner.counts(ok.replace("ok. 3 passed; 0 failed", "FAILED. 2 passed; 1 failed")))
        self.assertIsNone(runner.counts("running 3 tests\n"))


if __name__ == "__main__":
    unittest.main()
