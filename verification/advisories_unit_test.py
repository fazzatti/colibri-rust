"""Prove that reference-only dependency findings cannot silently enter a shipped crate."""
import hashlib
import unittest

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
