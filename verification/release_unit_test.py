"""Check merge decisions, identity, resumable publishing and archive validation locally."""
import io
import json
from pathlib import Path
from subprocess import check_output
import tarfile
import tempfile
import unittest
from unittest.mock import patch
from urllib.error import HTTPError

import distribution as dist
from release import (
    CRATES, FIRST, MAIN, REPOSITORY, State, authorize, docs_ready, merged, publication_plan,
    registry, release_change, wait_for_registry,
)

FULL = "0123456789abcdef" * 4
REVISION = dict(algorithm="sha256", commit=FULL)
OLDER = {"version": FIRST, "ready": False}
ARMED = {"version": FIRST, "ready": True}
ACTION = {
    "GITHUB_REPOSITORY": REPOSITORY, "GITHUB_REF": MAIN, "GITHUB_REF_PROTECTED": "true",
    "GITHUB_EVENT_NAME": "push", "GITHUB_SHA": FULL,
}
BASE = dict(ref="main", repo=dict(full_name=REPOSITORY))
PR = dict(merged_at="2026-12-20T00:00:00Z", merge_commit_sha=FULL, base=BASE)
CORE, BINDGEN, TESTKIT, VERIFY = CRATES


class MergeTests(unittest.TestCase):
    def test_ordinary_bootstrap_stays_unpublished(self):
        self.assertFalse(release_change(None, OLDER))

    def test_marking_the_first_version_ready_authorizes_a_review(self):
        self.assertTrue(release_change(OLDER, ARMED))

    def test_documentation_change_on_a_released_version_skips_review(self):
        self.assertFalse(release_change(ARMED, ARMED))

    def test_version_bump_while_ready_reopens_review(self):
        self.assertTrue(release_change(ARMED, dict(ARMED, version="1.1.0")))

    def test_optional_draft_version_skips_review(self):
        self.assertFalse(release_change(ARMED, dict(OLDER, version="1.1.0")))

    def test_a_decreased_version_fails(self):
        with self.assertRaisesRegex(ValueError, "decrease"):
            release_change(ARMED, dict(ARMED, version="0.9.9"))

    def test_ready_must_be_a_boolean(self):
        with self.assertRaisesRegex(ValueError, "boolean"):
            release_change(OLDER, dict(ARMED, ready="false"))

    def test_prerelease_is_not_accepted_for_a_stable_release(self):
        with self.assertRaisesRegex(ValueError, "stable"):
            release_change(OLDER, dict(ARMED, version="1.0.0-dev"))

    def test_exact_pull_request_commit_on_the_protected_branch(self):
        self.assertTrue(merged([PR], FULL))
        self.assertEqual(authorize(ACTION, "sha256", FULL, FULL, None), FULL)

    def test_unmerged_pull_request(self):
        self.assertFalse(merged([dict(PR, merged_at=None)], FULL))

    def test_no_pull_request_is_no_approval(self):
        self.assertFalse(merged([], FULL))

    def test_different_merge_commit(self):
        self.assertFalse(merged([dict(PR, merge_commit_sha=FULL[:-1] + "e")], FULL))

    def test_a_fork_cannot_arm_the_upstream_workflow(self):
        alternate = dict(BASE, repo=dict(full_name="other/colibri-rust"))
        self.assertFalse(merged([dict(PR, base=alternate)], FULL))

    def test_different_destination(self):
        self.assertFalse(merged([dict(PR, base=dict(BASE, ref="next"))], FULL))

    def test_moved_head(self):
        with self.assertRaisesRegex(ValueError, "moved"):
            authorize(ACTION, "sha256", FULL, "e" * 64, None)

    def test_unprotected_ref(self):
        with self.assertRaisesRegex(ValueError, "protection"):
            authorize(dict(ACTION, GITHUB_REF_PROTECTED="false"), "sha256", FULL, FULL, None)

    def test_tag_reuse(self):
        with self.assertRaisesRegex(ValueError, "already exists"):
            authorize(ACTION, "sha256", FULL, FULL, FULL)

    def test_manual_event(self):
        with self.assertRaisesRegex(ValueError, "push"):
            authorize(dict(ACTION, GITHUB_EVENT_NAME="workflow_dispatch"), "sha256", FULL, FULL, None)

    def test_cannot_truncate_an_object_id(self):
        short = FULL[:40]
        with self.assertRaisesRegex(ValueError, "full sha256"):
            authorize(dict(ACTION, GITHUB_SHA=short), "sha256", short, short, None)

    def test_supports_a_sha1_repository_with_full_sha1_ids(self):
        commit = "e" * 40
        self.assertEqual(authorize(dict(ACTION, GITHUB_SHA=commit), "sha1", commit, commit, None), commit)

    def test_missing_before_commit(self):
        with self.assertRaisesRegex(ValueError, "full sha256"):
            dist.object_id("sha256", "0" * 64)

    def test_no_guesses_about_future_formats(self):
        with self.assertRaisesRegex(ValueError, "format"):
            dist.object_id("unknown", FULL)

    def test_current_repository_object_format_matches_git(self):
        oid = dist.git("rev-parse", "HEAD")
        algorithm = dist.git("rev-parse", "--show-object-format")
        self.assertEqual(dist.object_id(algorithm, oid), oid)
        content = b"colibri\n"
        actual = check_output(["git", "hash-object", "--stdin"], cwd=dist.ROOT, input=content)
        self.assertEqual(dist.blob_id(algorithm, content), actual.decode().strip())

    def test_provenance_matches_raw_committed_bytes(self):
        data = b"[workspace]\n"
        oid = dist.blob_id("sha256", data)
        row = f"100644 blob {oid}\tCargo.toml\0"
        with patch.object(dist, "git", side_effect=["sha256", FULL, "", row]):
            self.assertEqual(dist.checked_commit({"Cargo.toml": data}), REVISION)

    def test_ignored_modified_source_is_rejected_even_in_a_clean_status(self):
        row = f"100644 blob {FULL}\tCargo.toml\0"
        with patch.object(dist, "git", side_effect=["sha256", FULL, "", row]):
            with self.assertRaisesRegex(ValueError, "Uncommitted"):
                dist.checked_commit({"Cargo.toml": b"[workspace]\n"})

    def test_dirty_checkout_is_never_exported_for_release(self):
        with patch.object(dist, "git", side_effect=["sha256", FULL, " M Cargo.toml"]):
            with self.assertRaisesRegex(ValueError, "clean"):
                dist.checked_commit({"Cargo.toml": b"changed"})


def sample(revision=REVISION):
    files = {name: name.encode() for name in dist.WORKSPACE}
    for crate in CRATES:
        files.update({f"{crate}/{key}": key.encode() for key in (*dist.BASICS, "src/lib.rs")})
        files.update({f"{crate}/{key}": key.encode() for key in dist.AUXILIARY.get(crate, ())})
    return dist.Snapshot(FIRST, files, revision)


def package_files(source):
    items = source.package(CORE)
    items["Cargo.toml.orig"] = items.pop("Cargo.toml")
    items.update({"Cargo.toml": b"normalized", "Cargo.lock": b"locked"})
    return items


def tar_bytes(items, link=None):
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode="w:gz") as archive:
        for key, body in items:
            info = tarfile.TarInfo(f"{CORE}-{FIRST}/{key}")
            if key == link:
                info.type = tarfile.SYMTYPE
                info.linkname = "other"
            info.size = len(body)
            archive.addfile(info, io.BytesIO(body))
    return data.getvalue()


class ArchiveTests(unittest.TestCase):
    def test_preview_has_no_revision(self):
        files = sample(None).package(CORE)
        info = json.loads(files[dist.PROVENANCE])
        self.assertEqual(info["distribution"], "preview")
        self.assertIsNone(info["git"])

    def test_distribution_has_full_revision_and_digests(self):
        source = sample()
        files = package_files(source)
        contents = dist.checked_contents(tar_bytes(files.items()), CORE, source)
        info = json.loads(contents[dist.PROVENANCE])
        self.assertEqual(info["git"], REVISION)
        self.assertEqual(info["workspaceSha256"]["Cargo.lock"], dist.sha(b"Cargo.lock"))
        self.assertEqual(info["sourceSha256"]["src/lib.rs"], dist.sha(b"src/lib.rs"))

    def test_changed_source_bytes(self):
        source = sample()
        files = package_files(source)
        files["src/lib.rs"] = b"Xrc/lib.rs"
        with self.assertRaisesRegex(ValueError, "bytes"):
            dist.checked_contents(tar_bytes(files.items()), CORE, source)

    def test_omitted_provenance(self):
        source = sample()
        files = package_files(source)
        del files[dist.PROVENANCE]
        with self.assertRaisesRegex(ValueError, "Missing"):
            dist.checked_contents(tar_bytes(files.items()), CORE, source)

    def test_foreign_commit(self):
        source = sample()
        other = sample(dict(REVISION, commit="e" * 64))
        with self.assertRaisesRegex(ValueError, "bytes"):
            dist.checked_contents(tar_bytes(package_files(other).items()), CORE, source)

    def test_path_outside_package(self):
        source = sample()
        files = package_files(source)
        files["../other"] = b"no"
        with self.assertRaisesRegex(ValueError, "Unexpected package"):
            dist.checked_contents(tar_bytes(files.items()), CORE, source)

    def test_archive_symlink(self):
        source = sample()
        data = tar_bytes(package_files(source).items(), link="src/lib.rs")
        with self.assertRaisesRegex(ValueError, "Unexpected package"):
            dist.checked_contents(data, CORE, source)

    def test_repeated_file(self):
        source = sample()
        items = list(package_files(source).items())
        with self.assertRaisesRegex(ValueError, "Unexpected package"):
            dist.checked_contents(tar_bytes(items + [items[0]]), CORE, source)

    def test_preview_does_not_reuse_the_previous_registry_extraction(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp) / "workspace"
            public = Path(temp) / "outputs"
            public.mkdir()
            marker = public / "stale.crate"
            marker.write_bytes(b"previous unpublished preview")
            with patch.object(dist, "metadata", return_value=[]), \
                    patch.object(dist, "cargo", side_effect=RuntimeError("stop before build")) as cargo:
                with self.assertRaisesRegex(RuntimeError, "stop before build"):
                    dist.build_archives(sample(None), root, target=public)
            args, source, stage, _ = cargo.call_args.args
            self.assertEqual(source, root)
            self.assertNotEqual(stage, public)
            self.assertEqual(list(stage.iterdir()), [])
            self.assertNotIn("--no-verify", args)
            self.assertEqual(marker.read_bytes(), b"previous unpublished preview")

    def test_an_existing_staging_directory_fails_before_any_build(self):
        with tempfile.TemporaryDirectory() as temp:
            (Path(temp) / "workspace-artifacts").mkdir()
            with patch.object(dist, "metadata", return_value=[]), patch.object(dist, "cargo") as cargo:
                with self.assertRaises(FileExistsError):
                    dist.build_archives(sample(), Path(temp) / "workspace")
            cargo.assert_not_called()

    def test_local_workspace_rechecks_content_after_packaging(self):
        source = sample()
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp) / "release"
            source.export(root)
            (root / TESTKIT / "src/lib.rs").write_text("changed")
            with self.assertRaisesRegex(ValueError, "changed"):
                source.check(root)

    def test_local_workspace_does_not_follow_symlinks(self):
        source = sample()
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp) / "release"
            source.export(root)
            (root / CORE / "src/link.rs").symlink_to("lib.rs")
            with self.assertRaisesRegex(ValueError, "Symlink"):
                dist.source_files(root)

def fake_registry(raw, name=CORE, version=FIRST, yanked=False, checksum=None):
    row = dict(name=name, vers=version, cksum=checksum or dist.sha(raw), yanked=yanked)

    def get(url, missing=False):
        if url == f"https://index.crates.io/st/el/{CORE}" and missing:
            return json.dumps(row).encode()
        if url == f"https://static.crates.io/crates/{CORE}/{CORE}-{FIRST}.crate":
            return raw
        raise AssertionError(url)
    return get


class RegistryTests(unittest.TestCase):
    def test_preview_cannot_be_published(self):
        with self.assertRaisesRegex(ValueError, "committed"):
            registry(CORE, sample(None), b"", lambda *args, **kwargs: None)

    def test_first_upload_requires_a_free_name(self):
        self.assertEqual(registry(CORE, sample(), b"", lambda *args, **kwargs: None), State.AVAILABLE)

    def test_first_version_not_taken_over_from_an_unrelated_owner(self):
        with self.assertRaisesRegex(ValueError, "already registered"):
            registry(CORE, sample(), b"", fake_registry(b"", version="0.1.0"))

    def test_update_cannot_create_a_new_crate(self):
        source = dist.Snapshot("1.1.0", sample().files, REVISION)
        with self.assertRaisesRegex(ValueError, "No existing"):
            registry(CORE, source, b"", lambda *args, **kwargs: None)

    def test_update_must_increase_the_registered_version(self):
        source = dist.Snapshot("1.1.0", sample().files, REVISION)
        self.assertEqual(registry(CORE, source, b"", fake_registry(b"")), State.UPDATE)

    def test_later_registry_version_prevents_replay(self):
        source = dist.Snapshot("1.1.0", sample().files, REVISION)
        with self.assertRaisesRegex(ValueError, "newer"):
            registry(CORE, source, b"", fake_registry(b"", version="1.2.0"))

    def test_yanked_entry_cannot_be_resumed(self):
        with self.assertRaisesRegex(ValueError, "Unavailable"):
            registry(CORE, sample(), b"", fake_registry(b"", yanked=True))

    def test_wrong_index_record(self):
        with self.assertRaisesRegex(ValueError, "Unexpected registry"):
            registry(CORE, sample(), b"", fake_registry(b"", name=BINDGEN))

    def test_different_archive_checksum(self):
        with self.assertRaisesRegex(ValueError, "Indexed bytes"):
            registry(CORE, sample(), b"left", fake_registry(b"right"))

    def test_different_downloaded_bytes(self):
        with self.assertRaisesRegex(ValueError, "Downloaded package"):
            registry(CORE, sample(), b"left", fake_registry(b"right", checksum=dist.sha(b"left")))

    def test_exact_build_can_be_resumed(self):
        source = sample()
        raw = tar_bytes(package_files(source).items())
        self.assertEqual(registry(CORE, source, raw, fake_registry(raw)), State.MATCH)

    def test_new_crates_use_the_initial_token(self):
        todo, initial = publication_plan(dict.fromkeys(CRATES, State.AVAILABLE))
        self.assertEqual(todo, list(CRATES))
        self.assertTrue(initial)

    def test_partial_upload_resumes_without_reusing_names(self):
        states = dict.fromkeys(CRATES, State.AVAILABLE)
        states[CORE] = states[TESTKIT] = State.MATCH
        todo, initial = publication_plan(states)
        self.assertEqual(todo, [BINDGEN, VERIFY])
        self.assertTrue(initial)

    def test_updates_use_only_trusted_publishing(self):
        todo, initial = publication_plan(dict.fromkeys(CRATES, State.UPDATE))
        self.assertEqual(todo, list(CRATES))
        self.assertFalse(initial)

    def test_no_publication_if_all_checksums_match(self):
        self.assertEqual(publication_plan(dict.fromkeys(CRATES, State.MATCH)), ([], False))

    def test_cannot_publish_verifier_before_testkit(self):
        states = dict.fromkeys(CRATES, State.MATCH)
        states[TESTKIT] = State.AVAILABLE
        with self.assertRaisesRegex(ValueError, "dependency missing"):
            publication_plan(states)

    def test_updates_must_not_reuse_the_initial_token(self):
        states = dict.fromkeys(CRATES, State.UPDATE)
        states[BINDGEN] = State.AVAILABLE
        with self.assertRaisesRegex(ValueError, "mix"):
            publication_plan(states)

    def test_after_upload_retries_only_the_stale_index(self):
        artifacts = dict.fromkeys(CRATES, b"contents")
        pending = [State.AVAILABLE, State.MATCH, State.MATCH, State.MATCH, State.MATCH]
        with patch("release.registry", side_effect=pending) as status, patch("release.time.sleep") as sleep:
            wait_for_registry(sample(), artifacts)
        self.assertEqual(status.call_count, 5)
        self.assertEqual(status.call_args_list[0], status.call_args_list[-1])
        sleep.assert_called_once_with(10)

    def test_download_mirror_not_ready_is_retried(self):
        artifacts = dict.fromkeys(CRATES, b"contents")
        missing = HTTPError("https://static.crates.io/", 404, "Not Found", {}, None)
        pending = [missing, State.MATCH, State.MATCH, State.MATCH, State.MATCH]
        with patch("release.registry", side_effect=pending), patch("release.time.sleep") as sleep:
            wait_for_registry(sample(), artifacts)
        sleep.assert_called_once_with(10)

    def test_post_publish_checksum_mismatch_stops_immediately(self):
        artifacts = dict.fromkeys(CRATES, b"contents")
        with patch("release.registry", side_effect=ValueError("checksum")), patch("release.time.sleep") as sleep:
            with self.assertRaisesRegex(ValueError, "checksum"):
                wait_for_registry(sample(), artifacts)
        sleep.assert_not_called()

    def test_post_publish_denial_stops_immediately(self):
        artifacts = dict.fromkeys(CRATES, b"contents")
        denied = HTTPError("https://static.crates.io/", 403, "Forbidden", {}, None)
        with patch("release.registry", side_effect=denied), patch("release.time.sleep") as sleep:
            with self.assertRaises(HTTPError):
                wait_for_registry(sample(), artifacts)
        sleep.assert_not_called()

    def test_registry_outage_cannot_authorize_a_release(self):
        artifacts = dict.fromkeys(CRATES, b"contents")
        with patch("release.registry", side_effect=TimeoutError()), patch("release.time.sleep") as sleep:
            with self.assertRaisesRegex(ValueError, "exact archives"):
                wait_for_registry(sample(), artifacts, budget=0)
        sleep.assert_not_called()

    def test_docs_need_the_versioned_rendered_library(self):
        def get(url, missing):
            self.assertTrue(missing)
            if url.endswith("/status.json"):
                return json.dumps(dict(name=CORE, version=FIRST, doc_status=True)).encode()
            self.assertEqual(url, f"https://docs.rs/{CORE}/{FIRST}/stellar_colibri/index.html")
            return b"rustdoc of stellar_colibri"
        self.assertTrue(docs_ready(CORE, FIRST, get))

    def test_an_empty_docs_build_is_not_ready(self):
        self.assertFalse(docs_ready(CORE, FIRST, lambda *args, **kwargs: None))


if __name__ == "__main__":
    unittest.main()
