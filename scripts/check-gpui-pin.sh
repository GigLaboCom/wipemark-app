#!/usr/bin/env bash
# The GPUI pin gate: exactly one GPUI, the official one, at exactly the
# version gpui-component is built against, and the two upstream fixes this
# product's X11 windows depend on still in it.
#
# What it is for, and who asked
#   The owner, through the coordinator, on 2026-10-07 (Watchword
#   `wipemark-task-gpui-bump-2026-10-07`, G2 and G4; step 4 re-aimed the
#   same day, when the owner dropped our own X11 patch). GPUI and
#   gpui-component come from crates.io, both at an exact version: since
#   2026-12-24 the official `gpui` crates (the `gpui-pre` snapshots before)
#   and gpui-kit's own release (a submodule before; D891). Two copies of
#   `gpui` in one graph do not link, and a caret requirement lets a fresh
#   lock move onto a version the component does not compile with (gpui-kit
#   issue #3156). gpui-component asks for `gpui` at an exact version itself,
#   so one `gpui` in the lock is the component's. The two X11 bugs the old
#   zed pin needed a fork for are fixed upstream, and step 4 is what notices
#   a version that loses either fix.
#   Since 2026-10-12 one GPUI crate is carried in this repository (the
#   owner, acceptance F9; D620–D623): `vendor/gpui_platform_linux`, the
#   published crate plus `vendor/gpui_platform_linux.patch`, for a file drop
#   lost on the first try on X11 and on Wayland, and what D653–D659,
#   D696–D701, D764 and D850 added. Step 3 is what keeps that copy honest:
#   the published crate and the patch, nothing else. See
#   dev/architecture/gpui-pin.md.
#
# What it does, step by step
#   1. Reads the root Cargo.toml's [workspace.dependencies]: `gpui`,
#      `gpui_platform` and `gpui_platform_apple` (whose text system the
#      app's headless frames build on macOS off the main thread,
#      apps/wipemark-app/src/footage.rs) must be `=x.y.z`, all on one
#      version; `gpui-component` and `gpui-base` the same, on theirs; any
#      other `gpui*` crate named there is a problem, and so is one taken
#      from a path or from git. The one `[patch]` entry on a `gpui*` crate
#      allowed is the carried one, `[patch.crates-io] gpui_platform_linux =
#      { path = "vendor/gpui_platform_linux" }`. Every workspace member's
#      manifest takes a `gpui*` package through `workspace = true` only, so
#      each requirement is one of those exact pins.
#   2. Reads Cargo.lock: every `gpui*` package exactly once, from crates.io
#      — the carried crate from its path, which the lock writes as no
#      source — gpui-kit's crates at gpui-component's version, every other
#      one at gpui's (but `gpui-pre-macros`, which gpui-kit 1.1.0 still
#      takes for its test macro and which has a version line of its own),
#      and no package at all from a zed or gpui-kit git repository.
#   3. The carried crate: its Cargo.toml names gpui_platform_linux at the
#      pinned version and that version is the one the sha256 below was taken
#      for; the published `.crate` is taken from cargo's cache
#      ($CARGO_HOME/registry/cache) or from static.crates.io, its sha256
#      checked against the one pinned here, unpacked into a temporary
#      directory, the patch applied there with `patch -p1`; and that tree
#      must equal vendor/gpui_platform_linux file for file and byte for
#      byte. A file edited, added or removed other than through the patch
#      fails, naming the file.
#   4. Asks `cargo metadata --locked` where the resolved sources of
#      `gpui_platform_linux`, `gpui`, `gpui-component` and `gpui-base` are,
#      and reads them for what protects the X11 windows
#      (dev/architecture/gpui-pin.md §2):
#        A. the stale first frame (zed #62081): after each foreground
#           runnable the idle callback calls the `after_runnable` hook, and
#           the X11 client sets that hook to `process_x11_events`;
#        B. the portal panic (zed #61789): `Window::new` hangs a handler on
#           `on_appearance_changed` that defers `appearance_changed` through
#           `foreground_executor.spawn`. gpui_platform_linux's X11 client
#           still walks its windows under `borrow_mut()` when the desktop
#           portal reports an appearance (x11/client.rs, the XDP arms); only
#           the deferral keeps that from drawing — and borrowing the client
#           again — inside the borrow. A version that drops it brings
#           `RefCell already mutably borrowed` back;
#        C. the other arm of that loop, the button layout, calls the
#           windows back synchronously. It is safe when the resolved
#           gpui_platform_linux hands the layout to the windows outside the
#           client's borrow, in its X11 and its Wayland client (the carried
#           patch does, since 2026-11-18: gpui-kit's TitleBar observes it,
#           #4018), or while nothing observes it: no
#           `observe_button_layout_changed` in apps/, crates/ or gpui-kit's
#           crates.
#      A bump that drops any of the three fails here. With the carried crate
#      the resolved gpui_platform_linux is vendor/gpui_platform_linux, so A
#      and C read the carried copy, which is the one that is built.
#
# How to run
#   scripts/check-gpui-pin.sh            (from anywhere; a few seconds)
#   ROOT_MANIFEST and LOCKFILE override the paths steps 1–2 read, and
#   CARRIED_DIR, CARRIED_PATCH the two step 3 reads — how a scratch copy is
#   checked when the gate is seen red on purpose. SKIP_SOURCES=1 skips step
#   4, the only step that runs cargo (which fetches the sources once if they
#   are not on disk).
#
# What it needs
#   python3 (3.11 or newer, for tomllib); `patch`; for step 3, the published
#   .crate in cargo's cache or the network (curl is not needed: Python
#   fetches it); for step 4, cargo, and the network or a filled ~/.cargo.
#
# What its output means
#   "gpui pin ok: gpui =x.y.z …", "carried ok: gpui_platform_linux …" and
#   "x11 fixes ok in gpui … " and exit 0, or one line per problem and
#   exit 1. A problem names the file, the package, and for step 4 the fix
#   (A, B or C).
set -euo pipefail

cd "$(dirname "$0")/.."

ROOT_MANIFEST=${ROOT_MANIFEST:-Cargo.toml} \
LOCKFILE=${LOCKFILE:-Cargo.lock} \
python3 - <<'PY'
import os
import re
import sys
import tomllib

ROOT = os.environ["ROOT_MANIFEST"]
LOCK = os.environ["LOCKFILE"]

# The GPUI crates this workspace names itself: GPUI and its platform, and
# gpui_platform_apple, whose `AppleTextSystem` the headless frames build on
# macOS, where `MacPlatform` refuses any thread but the main one (footage.rs).
# Every other one comes in through these, at their version.
GPUI = {"gpui", "gpui_platform", "gpui_platform_apple"}
# gpui-kit's crates, on one version of their own, and the two named here.
KIT = {"gpui-base", "gpui-component", "gpui-component-macros", "gpui-kit-assets"}
KIT_DIRECT = {"gpui-component", "gpui-base"}
# What gpui-kit 1.1.0 still takes of the snapshots: the test macro alone.
OWN_LINE = {"gpui-pre-macros"}
# The one GPUI crate carried in this repository, and where (D620–D623).
CARRIED = {"gpui_platform_linux": "vendor/gpui_platform_linux"}
EXACT = re.compile(r"^=(\d+\.\d+\.\d+)$")
GIT = re.compile(r"github\.com[/:][^/]+/(zed|gpui|gpui-kit|gpui-component)(\.git)?/?([?#]|$)")

problems = []


def load(path):
    with open(path, "rb") as f:
        return tomllib.load(f)


def named(key, spec):
    return spec.get("package", key) if isinstance(spec, dict) else key


root = load(ROOT)
deps = root.get("workspace", {}).get("dependencies", {})
required = {}
for key, spec in deps.items():
    package = named(key, spec)
    if isinstance(spec, dict) and GIT.search(spec.get("git", "")):
        problems.append(f"{ROOT}: {package} is taken from git ({spec['git']}), not as published")
    elif package.startswith("gpui"):
        if isinstance(spec, dict) and "path" in spec:
            problems.append(f"{ROOT}: {package} is taken from {spec['path']}, not as published")
        required[package] = spec.get("version", "") if isinstance(spec, dict) else spec
for package in sorted(required.keys() - GPUI - KIT_DIRECT):
    problems.append(
        f"{ROOT}: {package} is named in [workspace.dependencies]; this workspace names "
        f"{', '.join(sorted(GPUI | KIT_DIRECT))} and takes the rest through them"
    )


def one_version(names):
    """The version all of `names` are pinned to."""
    versions = {}
    for name in sorted(names):
        exact = EXACT.match(required.get(name, ""))
        if exact:
            versions[name] = exact[1]
        else:
            problems.append(
                f"{ROOT}: {name} is required as {required.get(name)!r}, not as =x.y.z"
            )
    if len(set(versions.values())) > 1:
        problems.append(f"{ROOT}: one version, not {versions}")
    return next(iter(versions.values()), "?")


gpui, kit = one_version(GPUI), one_version(KIT_DIRECT)

# A member names a GPUI crate only through the workspace's exact pins.
TABLES = ("dependencies", "dev-dependencies", "build-dependencies")
for member in root.get("workspace", {}).get("members", []):
    path = os.path.join(os.path.dirname(ROOT), member, "Cargo.toml")
    manifest = load(path)
    tables = [manifest.get(table, {}) for table in TABLES]
    for target in manifest.get("target", {}).values():
        tables += [target.get(table, {}) for table in TABLES]
    for key, spec in (entry for table in tables for entry in table.items()):
        direct = not (isinstance(spec, dict) and spec.get("workspace") is True)
        if named(key, spec).startswith("gpui") and direct:
            problems.append(
                f"{path}: {key} names {named(key, spec)} itself; take it through "
                "[workspace.dependencies] (`workspace = true`)"
            )

# Nothing of GPUI is patched but the carried crate, from its path.
patched = set()
for table, entries in root.get("patch", {}).items():
    for name, spec in entries.items():
        if table == "crates-io" and name in CARRIED and spec == {"path": CARRIED[name]}:
            patched.add(name)
        elif named(name, spec).startswith("gpui"):
            problems.append(
                f"{ROOT}: [patch.{table}] {name}: GPUI is taken as published, "
                f"but for {', '.join(f'{c} from {d}' for c, d in CARRIED.items())}"
            )
        elif isinstance(spec, dict) and GIT.search(spec.get("git", "")):
            problems.append(f"{ROOT}: [patch.{table}] {name} is taken from git ({spec['git']})")

seen = {}
for package in load(LOCK).get("package", []):
    name, source = package["name"], package.get("source", "")
    if name.startswith("gpui"):
        seen.setdefault(name, []).append((package["version"], source))
    # Zed and gpui-kit from git are gone, forks included.
    if source.startswith("git+") and GIT.search(source):
        problems.append(f"{LOCK}: {name} comes from git ({source})")

for name, entries in sorted(seen.items()):
    if len(entries) > 1:
        problems.append(f"{LOCK}: {name} is in the lock {len(entries)} times: {entries}")
    pin = kit if name in KIT else gpui
    for version, source in entries:
        if name not in OWN_LINE and version != pin:
            problems.append(f"{LOCK}: {name} {version}, not the pinned {pin}")
        if name in patched:
            if source:
                problems.append(f"{LOCK}: {name} is carried, but the lock takes it from {source}")
        elif not source.startswith("registry+"):
            problems.append(f"{LOCK}: {name} is not from crates.io ({source or 'a path'})")
for name in sorted(GPUI | KIT_DIRECT | CARRIED.keys()):
    if name not in seen:
        problems.append(f"{LOCK}: no {name} package at all")

if problems:
    for problem in problems:
        print(f"error: {problem}", file=sys.stderr)
    sys.exit(1)
print(
    f"gpui pin ok: gpui ={gpui} and gpui-component ={kit}, "
    f"{len(seen)} gpui crates once each in the lock, all from crates.io"
    + (f" but the carried {', '.join(sorted(patched))}" if patched else "")
)
PY

# Step 3: the carried crate is the published one plus the patch, nothing else.
ROOT_MANIFEST=${ROOT_MANIFEST:-Cargo.toml} \
CARRIED_DIR=${CARRIED_DIR:-vendor/gpui_platform_linux} \
CARRIED_PATCH=${CARRIED_PATCH:-vendor/gpui_platform_linux.patch} \
python3 - <<'CARRIED'
import filecmp
import hashlib
import io
import os
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import urllib.request

NAME = "gpui_platform_linux"
# The sha256 of the published gpui_platform_linux-0.3.0.crate — what
# crates.io's index holds for it (D621, D891; until then the crate was
# gpui_platform_linux, 0.3.16's 19d6edad…e8d662 the last).
# A bump of GPUI moves the carried crate or drops it; it never moves alone.
PUBLISHED = {"0.3.0": "661f1ddbc3dd778f083f4bdffc931dfc13ad02c6d4c1b6b434c4b85dbcf12f51"}

ROOT = os.environ["ROOT_MANIFEST"]
DIR = os.environ["CARRIED_DIR"]
PATCH = os.environ["CARRIED_PATCH"]

with open(ROOT, "rb") as f:
    root = tomllib.load(f)
if NAME not in root.get("patch", {}).get("crates-io", {}):
    print(f"carried: nothing ({NAME} is taken as published)")
    sys.exit(0)


def fail(message):
    print(f"error: {message}", file=sys.stderr)
    sys.exit(1)


pin = root["workspace"]["dependencies"]["gpui"].lstrip("=")
with open(os.path.join(DIR, "Cargo.toml"), "rb") as f:
    package = tomllib.load(f)["package"]
if package["name"] != NAME:
    fail(f"{DIR}/Cargo.toml is {package['name']}, not {NAME}")
if package["version"] != pin:
    fail(f"{DIR} is {NAME} {package['version']}, gpui is {pin}: re-cut it or drop it")
if pin not in PUBLISHED:
    fail(f"no published sha256 pinned for {NAME} {pin} in scripts/check-gpui-pin.sh")

file_name = f"{NAME}-{pin}.crate"
cargo_home = os.environ.get("CARGO_HOME", os.path.expanduser("~/.cargo"))
cache = os.path.join(cargo_home, "registry", "cache")
data = None
where = "cargo's cache"
if os.path.isdir(cache):
    for index in sorted(os.listdir(cache)):
        candidate = os.path.join(cache, index, file_name)
        if os.path.isfile(candidate):
            with open(candidate, "rb") as f:
                found = f.read()
            if hashlib.sha256(found).hexdigest() == PUBLISHED[pin]:
                data = found
                break
if data is None:
    url = f"https://static.crates.io/crates/{NAME}/{file_name}"
    request = urllib.request.Request(url, headers={"User-Agent": "wipemark check-gpui-pin.sh"})
    with urllib.request.urlopen(request, timeout=60) as response:
        data = response.read()
    where = url
digest = hashlib.sha256(data).hexdigest()
if digest != PUBLISHED[pin]:
    fail(f"{where}: sha256 {digest}, not the published {PUBLISHED[pin]}")

with tempfile.TemporaryDirectory() as scratch:
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as crate:
        crate.extractall(scratch, filter="data")
    published = os.path.join(scratch, f"{NAME}-{pin}")
    applied = subprocess.run(
        ["patch", "-p1", "-s", "-f", "--no-backup-if-mismatch", "-d", published,
         "-i", os.path.abspath(PATCH)],
        capture_output=True,
        text=True,
    )
    if applied.returncode != 0:
        fail(
            f"{PATCH} does not apply to the published {NAME} {pin}: "
            f"{(applied.stdout + applied.stderr).strip()}"
        )

    def tree(top):
        return {
            os.path.relpath(os.path.join(directory, name), top)
            for directory, _, files in os.walk(top)
            for name in files
        }

    expected, carried = tree(published), tree(DIR)
    problems = [f"{DIR}/{name}: not in the published crate" for name in sorted(carried - expected)]
    problems += [f"{DIR}/{name}: missing" for name in sorted(expected - carried)]
    problems += [
        f"{DIR}/{name}: differs from the published crate with {PATCH} applied"
        for name in sorted(expected & carried)
        if not filecmp.cmp(os.path.join(published, name), os.path.join(DIR, name), shallow=False)
    ]
if problems:
    for problem in problems:
        print(f"error: {problem}", file=sys.stderr)
    sys.exit(1)
print(
    f"carried ok: {NAME} {pin} is the published crate (sha256 {PUBLISHED[pin][:12]}…, "
    f"from {where}) with {PATCH} applied, {len(expected)} files, nothing else"
)
CARRIED

[ "${SKIP_SOURCES:-}" = 1 ] && exit 0

# Step 4: the X11 fixes, in the sources Cargo actually resolved.
metadata=$(mktemp)
trap 'rm -f "$metadata"' EXIT
cargo metadata --locked --format-version 1 >"$metadata"
METADATA="$metadata" python3 - <<'X11'
import json
import os
import re
import sys

with open(os.environ["METADATA"]) as f:
    meta = json.load(f)
problems = []


def package(name):
    found = [p for p in meta["packages"] if p["name"] == name]
    if len(found) != 1:
        sys.exit(f"error: cargo metadata resolved {len(found)} {name} packages, not one")
    return found[0]


def read(package, relative):
    with open(os.path.join(os.path.dirname(package["manifest_path"]), relative)) as f:
        return f.read()


linux = package("gpui_platform_linux")
gpui = package("gpui")
where = f"gpui {gpui['version']} ({gpui['source']})"

# A: the runnable, then the hook, inside one idle callback ...
platform = read(linux, "src/linux/platform.rs")
client = read(linux, "src/linux/x11/client.rs")
idle = re.search(r"insert_idle\(move \|_\| \{(.*?)\n\s*\}\);", platform, re.S)
body = idle.group(1) if idle else ""
run_at, hook_at = body.find("runnable.run();"), body.find("after_runnable();")
if not 0 <= run_at < hook_at:
    problems.append(
        "A: the idle callback in gpui_platform_linux src/linux/platform.rs does not call "
        "after_runnable() after runnable.run()"
    )
# ... and the X11 client hangs the drain of x11rb's queue on that hook.
if not re.search(r"after_runnable\s*=\s*Some\(.{0,300}?process_x11_events", client, re.S):
    problems.append(
        "A: gpui_platform_linux src/linux/x11/client.rs does not set after_runnable "
        "to process_x11_events"
    )

# B: the window's appearance handler defers its work to the executor, so
# the X11 client's borrow_mut() loop over its windows never reaches a draw.
window = read(gpui, "src/window.rs")
handler = re.search(r"\.on_appearance_changed\(Box::new\(\{(.*?)\n\s*\}\)\);", window, re.S)
body = handler.group(1) if handler else ""
spawn_at = body.find(".spawn(")
update_at = body.find("appearance_changed(cx)")
if not handler:
    problems.append("B: src/window.rs hangs no handler on on_appearance_changed")
elif "foreground_executor" not in body or not 0 <= spawn_at < update_at:
    loops = [
        str(number)
        for number, line in enumerate(client.splitlines(), 1)
        if "borrow_mut().windows.values_mut()" in line
    ]
    problems.append(
        "B: src/window.rs calls appearance_changed from on_appearance_changed "
        "without deferring it through foreground_executor.spawn"
        + (
            f" — and gpui_platform_linux src/linux/x11/client.rs:{','.join(loops)} still "
            "calls the windows under the client's borrow_mut(): RefCell already "
            "mutably borrowed"
            if loops
            else ""
        )
    )

# C: the button layout reaches the windows outside the client's borrow in
# both backends, or nothing of ours, or of the component's, observes it.
def button_layout_arm(relative):
    text = read(linux, relative)
    start = text.find("XDPEvent::ButtonLayout(")
    end = text.find("XDPEvent::", start + 1)
    return text[start:end] if start >= 0 and end > start else ""


inside_borrow = []
for relative in ("src/linux/x11/client.rs", "src/linux/wayland/client.rs"):
    arm = button_layout_arm(relative)
    calls_outside = (
        "set_button_layout()" in arm
        and "windows.values_mut()" not in arm
        and "client.borrow_mut()" not in arm
        and re.search(r"for window in windows \{\s*window\.set_button_layout\(\);", arm)
    )
    if not calls_outside:
        inside_borrow.append(relative)
root = meta["workspace_root"]
kit = [os.path.dirname(package(n)["manifest_path"]) for n in ("gpui-component", "gpui-base")]
for top in (os.path.join(root, "apps"), os.path.join(root, "crates"), *kit):
    for directory, subdirs, files in os.walk(top):
        subdirs[:] = [d for d in subdirs if d not in ("target", ".git")]
        for name in files:
            if not name.endswith(".rs"):
                continue
            path = os.path.join(directory, name)
            with open(path, encoding="utf-8", errors="replace") as f:
                for number, line in enumerate(f, 1):
                    if "observe_button_layout_changed" in line and inside_borrow:
                        problems.append(
                            f"C: {path}:{number} observes the button "
                            "layout, which gpui_platform_linux hands to the windows under the "
                            "client's borrow in " + " and ".join(inside_borrow)
                        )

if problems:
    for problem in problems:
        print(f"error: {where}: {problem}", file=sys.stderr)
    sys.exit(1)
print(
    f"x11 fixes ok in {where} and gpui_platform_linux {linux['version']}: x11rb's queue "
    "drained after each runnable (A), the appearance callback deferred (B), the "
    + (
        "button layout observed by nothing (C)"
        if inside_borrow
        else "button layout handed to the windows outside the client's borrow (C)"
    )
)
X11
