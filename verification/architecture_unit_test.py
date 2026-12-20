"""Tests for the crate boundaries and documentation gates."""
from pathlib import Path
import sys
import tempfile
import unittest

import architecture

sys.path.insert(0, str(Path(__file__).resolve().parent / "book"))
import rust_api  # noqa: E402


class ReviewTests(unittest.TestCase):
    def test_facade_names_resolve_to_their_module(self):
        modules, owners = architecture.owner_map(
            "pub mod ledger;\npub use ledger::{Ledger as Book, Index};\nmod parser;"
        )
        self.assertEqual(modules, {"ledger", "parser"})
        self.assertEqual(owners["Book"], "ledger")
        self.assertEqual(owners["Index"], "ledger")

    def test_renamed_module_is_not_a_new_dependency(self):
        _, owners = architecture.owner_map("pub mod balances;\npub use balances as funds;")
        self.assertEqual(owners["funds"], "balances")

    def test_ambiguous_module_names_stop_review(self):
        with self.assertRaisesRegex(ValueError, "Ambiguous"):
            architecture.owner_map("pub mod a;\npub mod b;\npub use a::Item;\npub use b::Item;")

    def test_wildcard_facade_must_be_reviewed(self):
        with self.assertRaisesRegex(ValueError, "named re-exports"):
            architecture.owner_map("pub mod a;\npub use a::*;")

    def test_internal_relative_import_may_stay_in_a_module(self):
        lib = "mod x;\npub mod y;\npub use y::Service;"
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            file = Path("stellar-colibri/src/x/unit.rs")
            (root / file).parent.mkdir(parents=True)
            (root / file).write_text("use super::builder;\nuse crate::Service;")
            graph = architecture.layers(lib, [file], {str(file): {"Service"}}, root)
            self.assertEqual(graph, {"x": "y", "y": ""})

    def test_parent_path_cannot_hide_a_cross_module_reference(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            file = Path("stellar-colibri/src/x/mod.rs")
            (root / file).parent.mkdir(parents=True)
            (root / file).write_text("use super::other;")
            with self.assertRaisesRegex(ValueError, "crate-qualified"):
                architecture.layers("mod x;", [file], {}, root)

    def test_export_snapshot_ignores_file_positions(self):
        item = dict(kind="function", documented=True, location="a.rs:1")
        baseline = rust_api.public_paths({"c::T::new": item})
        item["location"] = "b.rs:33"
        self.assertEqual(rust_api.public_paths({"c::T::new": item}), baseline)

    def test_export_snapshot_detects_changed_kind(self):
        before = rust_api.public_paths({"c::Token": dict(kind="struct", documented=True)})
        after = rust_api.public_paths({"c::Token": dict(kind="type_alias", documented=True)})
        self.assertNotEqual(before, after)

    def test_undocumented_public_api_fails(self):
        with self.assertRaisesRegex(ValueError, "Missing public documentation"):
            rust_api.public_paths({"c::call": dict(kind="function", documented=False)})
