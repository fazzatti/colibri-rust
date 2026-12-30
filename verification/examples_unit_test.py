"""Exercise the executable lesson inventory, network guards and result evidence."""
from collections import Counter
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import examples


class ExampleTests(unittest.TestCase):
    def setUp(self):
        self.rows = examples.catalog()["lessons"]

    def test_all_exercises_every_executable_and_restarts_the_ledger(self):
        plan = examples.planned(self.rows, "all")
        self.assertEqual(len(plan), 85)
        self.assertEqual(sum(plan.values()), 87)
        self.assertEqual(plan["start-quickstart"], 2)
        self.assertEqual(plan["stop-quickstart"], 2)
        self.assertEqual(plan["test-quickstart"], 1)

    def test_missing_group_cannot_silently_skip_an_example(self):
        data = [dict(row, group="other") if row.get("name") == "fees-base" else row for row in self.rows]
        with self.assertRaisesRegex(ValueError, "execution group"):
            examples.planned(data, "all")

    def test_build_deployments_always_require_the_standalone_lifecycle(self):
        plan = examples.planned(self.rows, "builds")
        self.assertEqual(plan, Counter({"start-quickstart": 1, "stop-quickstart": 1,
                                        "verify-from-github": 1, "verify-sep58-testnet": 1,
                                        "generate-package": 1}))

    def test_public_profile_has_no_transaction_writes(self):
        plan = examples.planned(self.rows, "public")
        self.assertEqual(plan, Counter({"generate-package": 1, "inspect": 1,
                                        "ingest-archive": 1, "ingest-live": 1}))

    def test_no_pass_is_recorded_for_a_failed_command(self):
        outcomes = Counter()
        with patch.object(examples, "run", side_effect=RuntimeError("startup failed")):
            with self.assertRaisesRegex(RuntimeError, "startup failed"):
                examples.binary(outcomes, {"CARGO_TARGET_DIR": "."}, "start-quickstart")
        self.assertEqual(outcomes, {})

    def test_missing_final_destroy_rejects_the_evidence(self):
        plan = examples.planned(self.rows, "local")
        plan["stop-quickstart"] -= 1
        with tempfile.TemporaryDirectory() as folder:
            report = Path(folder, "local.json")
            with self.assertRaisesRegex(ValueError, "stop-quickstart"):
                examples.save_results(report, "local", plan, self.rows, "before")
            self.assertFalse(report.exists())

    def test_a_changed_source_invalidates_the_run(self):
        plan = examples.planned(self.rows, "offline")
        with tempfile.TemporaryDirectory() as folder, patch.object(examples, "source_digest", return_value="after"):
            report = Path(folder, "offline.json")
            with self.assertRaisesRegex(ValueError, "sources changed"):
                examples.save_results(report, "offline", plan, self.rows, "before")
            self.assertFalse(report.exists())

    def test_recorded_results_include_named_executions(self):
        plan = examples.planned(self.rows, "offline")
        with tempfile.TemporaryDirectory() as folder, patch.object(examples, "source_digest", return_value="abc"):
            report = Path(folder, "results/trace.json")
            examples.save_results(report, "offline", plan, self.rows, "abc")
            data = json.loads(report.read_text())
        self.assertEqual(data["binaries"], 31)
        for lesson in (
            "env-accounts", "env-archive", "env-asset", "env-counter",
            "env-events", "env-extend", "env-fees", "env-fork",
            "env-history", "env-ledgers", "env-payment", "env-presets",
            "env-queue", "env-recovery", "env-restore", "env-rollback",
            "env-server", "env-settings", "env-simulation", "env-snapshot",
            "env-surge", "env-time", "env-timer",
        ):
            self.assertEqual(data["passed"][lesson], 1)
        self.assertEqual(data["passed"]["generate-package"], 1)
        self.assertEqual(data["passed"]["sign-and-verify"], 1)
        self.assertEqual(data["inputs"], "abc")

    def test_accepts_loopback_ports_and_private_passphrase(self):
        examples.check_network(dict(networkPassphrase=examples.STANDALONE, rpcUrl="http://127.0.0.1:3141/rpc",
                                    friendbotUrl="http://127.0.0.1:3141/friendbot"))

    def test_rejects_an_unexpected_network_identity_before_submitting(self):
        with self.assertRaisesRegex(ValueError, "standalone"):
            examples.check_network(dict(networkPassphrase="Test SDF Network ; September 2015"))

    def test_nonlocal_rpc_prevents_all_writes(self):
        with self.assertRaisesRegex(ValueError, "loopback"):
            examples.check_network(dict(networkPassphrase=examples.STANDALONE,
                                        rpcUrl="https://rpc.example.org/"))

    def test_nonlocal_funding_prevents_all_writes(self):
        with self.assertRaisesRegex(ValueError, "loopback"):
            examples.check_network(dict(networkPassphrase=examples.STANDALONE, rpcUrl="http://127.0.0.1:12",
                                        friendbotUrl="http://example.org:80"))
