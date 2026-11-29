import json
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


class ServiceContractTest(unittest.TestCase):
    def run_service(self, operation, config=ROOT / "examples/config.json"):
        return subprocess.run(
            [str(ROOT / "bin/service"), operation, "--config", str(config), "--format", "json"],
            capture_output=True,
            text=True,
        )

    def changed(self, change):
        config = json.loads((ROOT / "examples/config.json").read_text())
        change(config)
        path = Path(tempfile.mkdtemp()) / "config.json"
        path.write_text(json.dumps(config))
        return path

    def test_validate_status_and_plan(self):
        for operation, result in (("validate", "valid"), ("status", "planner-only"), ("plan", "planned")):
            done = self.run_service(operation)
            self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
            self.assertEqual(json.loads(done.stdout)["result"], result)

    def test_the_example_plan_keeps_small_nodes_out_and_survives_a_place(self):
        plan = json.loads(self.run_service("plan").stdout)["plan"]
        roles = {n["name"]: n["role"] for n in plan["nodes"]}
        self.assertEqual(roles["nuc-a"], "gateway")
        self.assertTrue(plan["survives_losing_any_place"])
        self.assertEqual(plan["places_per_data"], 2)
        self.assertEqual(plan["usable_gb"], 900)

    def test_nothing_else_pretends_to_work(self):
        for operation in ("apply", "health", "backup", "restore", "upgrade", "destroy"):
            done = self.run_service(operation)
            self.assertEqual(done.returncode, 3)
            self.assertEqual(json.loads(done.stdout)["result"], "not_implemented")

    def test_invalid_configuration_exits_2(self):
        for change in (
            lambda c: c["policy"].update(copies=9),
            lambda c: c.update(extra=1),
            lambda c: c["nodes"][0].update(unknown=True),
            lambda c: c.update(service="other"),
        ):
            self.assertEqual(self.run_service("plan", self.changed(change)).returncode, 2)
        self.assertEqual(self.run_service("validate", "missing.json").returncode, 2)


if __name__ == "__main__":
    unittest.main()
