"""Prove that reference-only dependency findings cannot silently enter a shipped crate."""
import hashlib
import unittest
from unittest.mock import patch

import advisories

GUEST = "examples/contract/contract/Cargo.lock"
ENTRY = {"advisory": {"id": "RUSTSEC-2026-0387"},
         "package": {"name": "crypto-bigint", "version": "0.5.5"}}


def report():
    return {
        "lockfile": {"dependency-count": 2},
        "database": {"advisory-count": 1},
        "settings": {"target_arch": [], "target_os": [], "severity": None, "ignore": [],
                     "informational_warnings": ["unmaintained", "unsound"]},
        "vulnerabilities": {"count": 1, "found": True, "list": [ENTRY]},
        "warnings": {},
    }


class AuditTests(unittest.TestCase):
    def test_execution_host_is_a_maintained_input(self):
        host = "stellar-colibri-testkit/enforcing-host/Cargo.lock"
        self.assertIn(host, advisories.ACTIVE)
        self.assertIn(host, advisories.files())
        self.assertFalse(advisories.guest(host, b"", {}))

    def test_sdk_cannot_receive_a_historical_exemption(self):
        self.assertFalse(advisories.guest("Cargo.lock", b"reference bytes", {}))
        blocked, known = advisories.review(report())
        self.assertEqual(blocked, [("RUSTSEC-2026-0387", "crypto-bigint", "0.5.5")])
        self.assertFalse(known)

    def test_guest_must_match_original_file(self):
        pinned = {"commit": advisories.REFERENCE, "files": {GUEST: hashlib.sha256(b"original").hexdigest()}}
        with self.assertRaisesRegex(ValueError, "Guest source changed"):
            advisories.guest(GUEST, b"modified", pinned)

    def test_guest_baseline_is_pinned_to_the_source_revision(self):
        pinned = {"commit": "unreviewed", "files": {GUEST: hashlib.sha256(b"original").hexdigest()}}
        with self.assertRaisesRegex(ValueError, "Guest source changed"):
            advisories.guest(GUEST, b"original", pinned)

    def test_known_guest_finding_remains_visible(self):
        pinned = {"commit": advisories.REFERENCE, "files": {GUEST: hashlib.sha256(b"original").hexdigest()}}
        frozen = advisories.guest(GUEST, b"original", pinned)
        blocked, known = advisories.review(report(), frozen)
        self.assertFalse(blocked)
        self.assertEqual(known, [("RUSTSEC-2026-0387", "crypto-bigint", "0.5.5")])

    def test_new_advisory_on_same_package_stops_reproduction(self):
        data = report()
        data["vulnerabilities"]["list"] = [dict(ENTRY, advisory={"id": "new finding"})]
        blocked, known = advisories.review(data, frozen=True)
        self.assertEqual(blocked, [("new finding", "crypto-bigint", "0.5.5")])
        self.assertFalse(known)

    def test_different_version_cannot_inherit_approval(self):
        data = report()
        data["vulnerabilities"]["list"] = [dict(ENTRY, package={"name": "crypto-bigint", "version": "0.5.4"})]
        blocked, known = advisories.review(data, frozen=True)
        self.assertEqual(blocked, [("RUSTSEC-2026-0387", "crypto-bigint", "0.5.4")])
        self.assertFalse(known)

    def test_yanked_release_blocks_an_active_lock(self):
        data = report()
        data["warnings"]["yanked"] = [{"package": {"name": "serde", "version": "1.0.229"}}]
        blocked, _ = advisories.review(data)
        self.assertIn(("yanked", "serde", "1.0.229"), blocked)

    def test_unreviewed_unsound_warning_fails_even_a_frozen_guest(self):
        data = report()
        data["warnings"]["unsound"] = [{"advisory": {"id": "new"}, "package": ENTRY["package"]}]
        blocked, _ = advisories.review(data, frozen=True)
        self.assertEqual(blocked, [("new", "crypto-bigint", "0.5.5")])

    def test_empty_database_fails(self):
        data = report()
        data["database"]["advisory-count"] = 0
        with self.assertRaisesRegex(ValueError, "Incomplete"):
            advisories.review(data)

    def test_skipped_advisories_fail(self):
        data = report()
        data["settings"]["ignore"] = ["RUSTSEC-2026-0387"]
        with self.assertRaisesRegex(ValueError, "Incomplete"):
            advisories.review(data)

    def test_truncated_report_fails(self):
        data = report()
        data["vulnerabilities"]["list"] = []
        with self.assertRaisesRegex(ValueError, "Incomplete"):
            advisories.review(data)


class TestkitScopeTests(unittest.TestCase):
    affected = ("crypto-bigint", "v0.5.5")
    default = {("stellar-colibri", "v1.1.0"), ("stellar-colibri-testkit", "v1.1.0")}
    env = default | {affected, ("soroban-env-host", "v30.0.1")}
    example = env | {("colibri-examples-environment", "v1.0.0")}
    host = {affected, ("colibri-protocol30-host", "v0.0.0"), ("soroban-env-host", "v30.0.0")}

    def setUp(self):
        self.report = report()
        self.package = dict(ENTRY["package"], checksum=advisories.TESTKIT_CHECKSUM,
                            source="registry+https://github.com/rust-lang/crates.io-index")
        self.rows = self.report["vulnerabilities"]["list"]
        self.rows[0] = dict(ENTRY, package=self.package)

    def check(self, path="Cargo.lock", extra=b""):
        findings, _ = advisories.review(self.report)
        content = (advisories.ROOT / path).read_bytes() + extra
        advisories.apply_testkit_exception(path, content, self.report, findings, offline=True)
        return findings

    def test_reviewed_paths_only_and_raw_finding_preserved(self):
        for path, graphs in [
            ("Cargo.lock", [self.env, self.default, self.default]),
            ("examples/Cargo.lock", [self.example, self.default]),
            ("stellar-colibri-testkit/enforcing-host/Cargo.lock", [self.host]),
        ]:
            with self.subTest(path=path), patch.object(advisories, "packages", side_effect=graphs) as trees:
                self.assertEqual(self.check(path), [])
                self.assertEqual(trees.call_count, len(graphs))
                self.assertEqual(self.report["vulnerabilities"]["count"], 1)
                self.assertEqual(self.rows[0]["package"], self.package)

    def test_changed_lock_or_consumer_is_blocked(self):
        self.assertEqual(self.check(extra=b" "), [advisories.TESTKIT_FINDING])
        self.assertEqual(self.check("verification/consumers/Cargo.lock"), [advisories.TESTKIT_FINDING])

    def test_package_identity_and_provenance_are_pinned(self):
        for key, value in [("name", "other"), ("version", "0.5.4"), ("checksum", "changed"),
                           ("source", "other"), ("replace", "replacement")]:
            with self.subTest(key=key), patch.dict(self.package, {key: value}):
                self.assertTrue(self.check())

    def test_duplicate_or_incomplete_rows_stay_blocked(self):
        self.package.pop("checksum")
        self.assertTrue(self.check())
        self.rows.append(self.rows[0])
        self.package["checksum"] = advisories.TESTKIT_CHECKSUM
        self.report["vulnerabilities"]["count"] = 2
        self.assertEqual(len(self.check()), 2)

    def test_other_advisories_and_yanks_remain_blocking(self):
        self.rows.append(dict(ENTRY, advisory={"id": "OTHER"}))
        self.report["vulnerabilities"]["count"] = 2
        self.report["warnings"]["yanked"] = [{"package": self.package}]
        with patch.object(advisories, "packages", side_effect=[self.env, self.default, self.default]):
            self.assertEqual(self.check(), [("OTHER", "crypto-bigint", "0.5.5"),
                                            ("yanked", "crypto-bigint", "0.5.5")])

    def test_no_exception_for_warning_without_matching_vulnerability(self):
        self.rows[0] = dict(ENTRY, advisory={"id": "OTHER"})
        self.report["warnings"]["unsound"] = [ENTRY]
        self.assertIn(advisories.TESTKIT_FINDING, self.check())

    def test_default_sdk_other_features_and_examples_must_stay_clean(self):
        for path, graphs in [
            ("Cargo.lock", [self.env, self.env, self.default]),
            ("Cargo.lock", [self.env, self.default, self.env]),
            ("examples/Cargo.lock", [self.example, self.env]),
            ("Cargo.lock", [self.env, set(), self.default]),
            ("Cargo.lock", [self.default, self.default, self.default]),
            ("stellar-colibri-testkit/enforcing-host/Cargo.lock", [self.env]),
        ]:
            with self.subTest(path=path), patch.object(advisories, "packages", side_effect=graphs):
                with self.assertRaises(ValueError):
                    self.check(path)

    def test_cargo_selection_checks_all_targets_and_excludes_only_env_consumers(self):
        with patch.object(advisories.subprocess, "check_output", return_value="") as cargo:
            with self.assertRaises(ValueError):
                self.check()
            commands = [call.args[0] for call in cargo.call_args_list]
            self.assertEqual(len(commands), 3)
            for cmd in commands:
                self.assertIn("--locked", cmd)
                self.assertEqual(cmd[cmd.index("--target")+1], "all")
            self.assertIn("env", commands[0])
            self.assertIn("--workspace", commands[1])
            self.assertNotIn("--features", commands[1])
            self.assertEqual(commands[2][-4:], ["--exclude", "stellar-colibri-testkit",
                                                "--all-features", "--offline"])
