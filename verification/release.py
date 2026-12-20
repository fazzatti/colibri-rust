#!/usr/bin/env python3
"""Read-only merge, registry and documentation checks for the release workflow.

Only the guarded workflow can publish, tag or issue a release. The checks
never read a registry credential or invoke a write command.
"""
import argparse
from enum import Enum, auto
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen

from distribution import (
    CRATES, INTERNAL, MAX_SIZE, REPOSITORY, ROOT, URL, build_archives, checked_contents,
    configuration, consumer, git, object_id, release_record, require, sha, snapshot, version_tuple,
)

FIRST = "1.0.0"
MAIN = "refs/heads/main"
MARKER = "verification/release.json"


def release_change(previous, current):
    """A release is intentional only when armed by a merge for this version."""
    current = release_record(current)
    if previous is None:
        return current["ready"]
    previous = release_record(previous)
    old, new = previous["version"], current["version"]
    require(version_tuple(new) >= version_tuple(old), f"Refusing decrease from {old} to {new}")
    return current["ready"] and (old != new or not previous["ready"])


def merged(pulls, commit):
    for pr in pulls:
        base = pr.get("base") or {}
        if (pr.get("merged_at") and pr.get("merge_commit_sha") == commit and
                base.get("ref") == "main" and (base.get("repo") or {}).get("full_name") == REPOSITORY):
            return True
    return False


def previous_commit(sha, before, algorithm):
    object_id(algorithm, before)
    require(sha != before, "Missing distinct previous main commit")
    subprocess.run(["git", "merge-base", "--is-ancestor", before, sha], cwd=ROOT, check=True)
    if git("ls-tree", "--name-only", before, "--", MARKER):
        return json.loads(git("show", f"{before}:{MARKER}"))
    return None


def authorize(environment, algorithm, head, remote, tag):
    require(environment.get("GITHUB_REPOSITORY") == REPOSITORY, "Unexpected source repository")
    require(environment.get("GITHUB_EVENT_NAME") == "push" and environment.get("GITHUB_REF") == MAIN,
            "Expected a push to main")
    require(environment.get("GITHUB_REF_PROTECTED") == "true", "Enable branch protection for main")
    commit = object_id(algorithm, environment.get("GITHUB_SHA"))
    require(commit == head == remote, "Main moved before release verification")
    require(not tag, "The version tag already exists")
    return commit


def authorize_head(source):
    require(source.revision, "Preview archives cannot be released")
    tag = f"refs/tags/v{source.version}"
    # gh provides ephemeral repository credentials, also for private origins.
    refs = git("-c", "credential.helper=", "-c", "credential.helper=!gh auth git-credential",
               "ls-remote", "--refs", URL + ".git", MAIN, tag)
    values = {name: value for value, name in (line.split() for line in refs.splitlines())}
    return authorize(os.environ, source.revision["algorithm"], source.revision["commit"],
                     values.get(MAIN), values.get(tag))


def review(info, source):
    previous = previous_commit(source.revision["commit"], os.environ["BEFORE_SHA"],
                               source.revision["algorithm"])
    if not release_change(previous, info):
        print("No new release requested by this merge.")
        return False
    commit = authorize_head(source)
    pulls = json.loads(subprocess.check_output(
        ["gh", "api", f"repos/{REPOSITORY}/commits/{commit}/pulls"], cwd=ROOT,
    ))
    if not merged(pulls, commit):
        print("No matching pull request merged into main. Skipping publication.")
        return False
    return True


def fetch(url, missing=False):
    request = Request(url, headers={"User-Agent": f"stellar-colibri-release ({URL})", "Accept": "*/*"})
    try:
        with urlopen(request, timeout=40) as response:
            require(response.url.startswith("https://"), "Unexpected redirect")
            data = response.read(MAX_SIZE + 1)
            require(len(data) <= MAX_SIZE, "Unexpectedly large registry response")
            return data
    except HTTPError as error:
        if missing and error.code == 404:
            return None
        raise


class State(Enum):
    AVAILABLE = auto()
    UPDATE = auto()
    MATCH = auto()


def registry(crate, source, archive, get=fetch):
    """Distinguish the first upload, an update, and a byte-identical partial release."""
    require(crate in CRATES, "Unexpected package")
    require(source.revision, "Expected a committed snapshot")
    data = get(f"https://index.crates.io/st/el/{crate}", missing=True)
    version = source.version
    if data is None:
        require(version == FIRST, f"No existing crate found for update to {crate} {version}")
        return State.AVAILABLE
    rows = [json.loads(s) for s in data.splitlines() if s.strip()]
    require(rows and all(row["name"] == crate for row in rows), f"Unexpected registry result for {crate}")
    exact = [row for row in rows if row["vers"] == version]
    if not exact:
        require(version != FIRST, f"The name {crate} is already registered")
        require(all(version_tuple(row["vers"]) < version_tuple(version) for row in rows),
                f"A newer version of {crate} already exists")
        return State.UPDATE
    require(len(exact) == 1 and exact[0]["yanked"] is False, f"Unavailable or duplicate {crate} {version}")
    require(exact[0]["cksum"] == sha(archive), f"Indexed bytes differ from this commit for {crate}")
    published = get(f"https://static.crates.io/crates/{crate}/{source.filename(crate)}")
    require(published == archive, f"Downloaded package differs for {crate}")
    checked_contents(published, crate, source)
    print(f"Verified registry bytes and revision for {crate} {version}", flush=True)
    return State.MATCH


def publication_plan(states):
    require(set(states) == set(CRATES), "Review all release packages together")
    done = {crate for crate in CRATES if states[crate] == State.MATCH}
    for name in done:
        require(INTERNAL[name] <= done, f"Published dependency missing for {name}")
    todo = [name for name in CRATES if name not in done]
    remaining = {states[c] for c in todo}
    require(remaining <= {State.AVAILABLE} or remaining <= {State.UPDATE},
            "Refusing to mix first uploads with updates")
    return todo, State.AVAILABLE in remaining


def check_registry(source, archives):
    return publication_plan({k: registry(k, source, archives[k]) for k in CRATES})


def wait_for_registry(source, archives, budget=300):
    """Allow the index and download mirrors to catch up after a successful upload.

    Only lag and transport errors are retryable. A conflict, yanked version or
    unexpected archive must fail immediately, even if another mirror is stale.
    """
    deadline = time.monotonic() + budget
    pending = set(CRATES)
    while pending:
        for crate in sorted(pending):
            try:
                if registry(crate, source, archives[crate]) == State.MATCH:
                    pending.remove(crate)
            except HTTPError as error:
                if error.code not in {404, 408, 429, 500, 502, 503, 504}:
                    raise
            except (TimeoutError, URLError):
                pass
        if pending:
            require(time.monotonic() < deadline,
                    f"These exact archives have yet to reach crates.io: {sorted(pending)}")
            print(f"Waiting for the published index and downloads for {sorted(pending)}", flush=True)
            time.sleep(10)


def docs_ready(crate, version, get=fetch):
    raw = get(f"https://docs.rs/crate/{crate}/{version}/status.json", missing=True)
    if not raw:
        return False
    item = json.loads(raw)
    require((item["name"], item["version"]) == (crate, version), "Unexpected docs.rs response")
    if item["doc_status"] is not True:
        return False
    module = crate.replace("-", "_")
    page = get(f"https://docs.rs/{crate}/{version}/{module}/index.html", missing=True)
    return bool(page and b"rustdoc" in page and module.encode() in page)


def wait_for_docs(version, budget=1200):
    deadline = time.monotonic() + budget
    pending = set(CRATES)
    while pending:
        for name in sorted(pending):
            try:
                if docs_ready(name, version):
                    pending.remove(name)
                    print(f"Rendered API at https://docs.rs/{name}/{version}/", flush=True)
            except (TimeoutError, URLError) as error:
                print(f"Waiting for {name} docs: {error}", flush=True)
        if pending:
            require(time.monotonic() < deadline, f"Check docs.rs logs for {sorted(pending)}")
            time.sleep(20)


def outputs(**values):
    with open(os.environ["GITHUB_OUTPUT"], "a") as output:
        for name, value in values.items():
            if isinstance(value, bool):
                value = str(value).lower()
            require(re.fullmatch(r"[-. a-z0-9]*", value), "Unexpected output")
            print(f"{name}={value}", file=output)


def prepare(source, workspace):
    """Export the already checked commit. Only a separate, guarded step can upload."""
    archives = build_archives(source, workspace)
    todo, initial = check_registry(source, archives)
    source.check(workspace)
    authorize_head(source)
    outputs(packages=" ".join(todo), initial=initial, tag=f"v{source.version}")


def confirm(source, notes, run_consumer):
    with tempfile.TemporaryDirectory() as temp:
        # Recompute the same checksums, including the Cargo-generated manifest and lock.
        archives = build_archives(source, Path(temp) / "workspace", verify=False)
        wait_for_registry(source, archives)
        if run_consumer:
            consumer(source, archives, public=True)
        authorize_head(source)
        (Path(os.environ["RUNNER_TEMP"]) / "colibri-notes.md").write_text(notes + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["check", "review", "plan", "verify", "docs", "confirm"])
    mode = parser.parse_args().mode
    info, notes = configuration()
    if mode == "check":
        print(f"Matched all {len(CRATES)} manifests and release notes for {info['version']}. "
              f"Release ready: {info['ready']}")
        return
    source = snapshot(committed=True)
    if mode in ("review", "plan"):
        enabled = review(info, source)
        if mode == "review":
            if enabled:
                outputs(publish=True)
            return
        require(enabled, "A reviewed release merge is required")
        prepare(source, Path(os.environ["RUNNER_TEMP"]) / "colibri-publish")
        return
    require(info["ready"], "This version is not marked for release")
    authorize_head(source)
    if mode == "docs":
        wait_for_docs(source.version)
    else:
        confirm(source, notes, mode == "verify")


if __name__ == "__main__":
    main()
