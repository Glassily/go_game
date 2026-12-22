#!/usr/bin/env python3
"""Dependency-free helpers for Go Game CI and GitHub Release packaging."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tarfile
import tomllib
import zipfile

PLATFORM_ALIASES = ("linux", "windows", "macos")
TAG_RE = re.compile(r"^v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-rc\.([1-9]\d*))?$")


def project_dir() -> Path:
    return Path(__file__).resolve().parents[2]


def work_dir() -> Path:
    return Path.cwd()


def package() -> dict:
    manifest = tomllib.loads((project_dir() / "Cargo.toml").read_text(encoding="utf-8"))
    return manifest["package"]


def run(*args: str) -> str:
    return subprocess.check_output(args, cwd=project_dir(), text=True, encoding="utf-8").strip()


def release_matrix(version: str) -> dict[str, dict[str, str]]:
    path = project_dir() / ".github" / "release" / "platforms.json"
    entries = json.loads(path.read_text(encoding="utf-8"))["platforms"]
    matrix = {}
    for name in PLATFORM_ALIASES:
        raw = entries[name]
        archive = raw["archive"].replace("{version}", version)
        prefix = raw["prefix"].replace("{version}", version)
        if not archive.startswith(prefix) or "/" in archive or "\\" in archive or ".." in archive:
            raise ValueError(f"invalid archive name for {name}")
        if not raw.get("os") or not raw.get("runner") or not raw.get("target") or not raw.get("binary"):
            raise ValueError(f"incomplete matrix entry: {name}")
        matrix[name] = {**raw, "archive": archive, "prefix": prefix}
    return matrix


def github_tag(arguments: argparse.Namespace) -> dict[str, str]:
    tag = arguments.tag or os.environ.get("GITHUB_REF_NAME", "")
    version = package()["version"]
    match = TAG_RE.fullmatch(tag)
    if not match:
        raise ValueError(f"expected vX.Y.Z or vX.Y.Z-rc.N, got {tag!r}")
    if tag != f"v{version}":
        raise ValueError(f"tag {tag!r} does not match Cargo.toml version {version}")
    if not match.group(4):
        tag_commit = run("git", "rev-parse", f"refs/tags/{tag}^{{commit}}")
        if tag_commit != run("git", "rev-parse", "HEAD"):
            raise ValueError(f"tag {tag} does not point to the checked-out commit")
    outputs = {
        "tag": tag,
        "version": version,
        "prerelease": "true" if match.group(4) else "false",
        "matrix": json.dumps(list(release_matrix(version).values()), separators=(",", ":")),
    }
    target = os.environ.get("GITHUB_OUTPUT")
    if target:
        with Path(target).open("a", encoding="utf-8") as stream:
            for key, value in outputs.items():
                if "\n" in value or "\r" in value:
                    raise ValueError(f"unsafe multiline GitHub output: {key}")
                stream.write(f"{key}={value}\n")
    return outputs


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as file:
        for block in iter(lambda: file.read(1048576), b""):
            h.update(block)
    return h.hexdigest()


def software_digest(path: Path, member: str) -> str:
    """Hash archive contents, normalizing Windows COFF timestamp/checksum fields."""
    if ".zip" in path.name:
        with zipfile.ZipFile(path) as archive:
            if archive.namelist() != [member]:
                raise ValueError(f"{path.name} must contain only {member}")
            binary = bytearray(archive.read(member))
    elif ".tar.gz" in path.name:
        binary = bytearray(extract_single_file(path, member))
    else:
        raise ValueError(f"unsupported software archive: {path}")
    image_offset = int.from_bytes(binary[60:64], "little") if len(binary) >= 64 else 0
    if member.lower().endswith(".exe") and binary[:2] == b"MZ" and image_offset + 0x78 <= len(binary):
        if binary[image_offset:image_offset + 4] == b"PE\0\0":
            coff = image_offset + 4
            optional = coff + 20
            machine = int.from_bytes(binary[coff:coff + 2], "little")
            if machine not in (0x14C, 0x8664) or len(binary) < optional + 0x48:
                raise ValueError("unsupported PE format")
            if int.from_bytes(binary[optional:optional + 2], "little") == 0x20B:
                binary[coff + 4:coff + 8] = b"\0" * 4
                binary[optional + 0x40:optional + 0x44] = b"\0" * 4
                binary[:4] = b"MZ\0\0"
    return hashlib.sha256(binary).hexdigest()


def extract_single_file(path: Path, member: str) -> bytes:
    with tarfile.open(path, "r:*") as archive:
        members = archive.getmembers()
        if len(members) != 1 or not members[0].isfile() or members[0].name != member:
            raise ValueError(f"{path.name} must contain only {member}")
        if members[0].mode != 0o755:
            raise ValueError(f"{path.name}: executable mode must be 0755")
        binary = archive.extractfile(members[0])
        if binary is None:
            raise ValueError(f"cannot read {member} from {path.name}")
        return binary.read()


def smoke_test_binary(path: Path, cargo: dict) -> None:
    if not path.is_file():
        raise ValueError(f"missing executable: {path}")
    if path.stat().st_size < 1024:
        raise ValueError(f"executable is too small: {path.name}")
    completed = subprocess.run([str(path.resolve()), "--version"], capture_output=True, text=True, timeout=30)
    output = (completed.stdout or completed.stderr).strip()
    print(f"{path.name}: {output}")
    if completed.returncode or not re.fullmatch(rf"{re.escape(cargo['name'])}\s+v?{re.escape(cargo['version'])}", output):
        raise ValueError("unexpected --version result")


def smoke_test(path: Path, cargo: dict) -> None:
    binary_suffix = path.suffix.lower()
    if os.name == "nt" and binary_suffix not in (".exe", ".zip"):
        raise ValueError(f"expected Windows executable: {path.name}")
    if binary_suffix not in (".exe", ".zip", "") and not path.name.endswith(".tar.gz"):
        raise ValueError(f"unsupported executable/archive format: {path.name}")
    target = path.resolve()
    if binary_suffix == ".zip":
        with zipfile.ZipFile(target) as archive:
            program = work_dir() / ".local-release-tmp" / (cargo["name"] + ".exe")
            program.parent.mkdir(exist_ok=True)
            program.write_bytes(archive.read(program.name))
        target = program
    if os.name == "nt" or binary_suffix in (".exe", ""):
        smoke_test_binary(target, cargo)


def package_command(arguments: argparse.Namespace) -> None:
    cargo = package()
    source = arguments.binary
    smoke_test(source, cargo)
    if Path(arguments.archive).name != arguments.archive:
        raise ValueError("archive must be a file name")
    output = arguments.output_dir
    output.mkdir(parents=True, exist_ok=True)
    target = output / arguments.archive
    workspace = work_dir() / ".local-release-tmp"
    workspace.mkdir(exist_ok=True)
    staged = workspace / (arguments.archive + ".packing")
    if staged.exists():
        staged.unlink()
    if arguments.archive.endswith(".zip"):
        with zipfile.ZipFile(staged, "w", compression=zipfile.ZIP_DEFLATED) as archive:
            archive.write(source, arcname=source.name)
    elif arguments.archive.endswith(".tar.gz"):
        with tarfile.open(staged, "w:gz") as archive:
            metadata = tarfile.TarInfo(source.name)
            metadata.mode = 0o755
            metadata.size = source.stat().st_size
            metadata.uid = metadata.gid = 0
            metadata.uname = metadata.gname = ""
            with source.open("rb") as file:
                archive.addfile(metadata, file)
    else:
        raise ValueError("unsupported archive format")
    staged.replace(target)
    smoke_test(target, cargo)
    os_name = "windows" if os.name == "nt" else "macos" if sys.platform == "darwin" else "linux"
    record = {
        "os": os_name,
        "archive": target.name,
        "binary": source.name,
        "content_sha256": software_digest(target, cargo["name"] + ".exe" if os_name == "windows" else source.name),
    }
    print(f"Expected content hash: {record['content_sha256']}")
    record_path = workspace / "build-record.json"
    record_path.write_text(json.dumps(record), encoding="utf-8")
    if arguments.mirror:
        arguments.mirror.write_text(json.dumps(record), encoding="utf-8")


def validate_record(path: Path, archive: Path, expected: dict[str, str]) -> None:
    record = json.loads(path.read_text(encoding="utf-8"))
    os_name = {"windows-latest": "windows", "ubuntu-24.04": "linux", "macos-15": "macos"}[expected["os"]]
    if record.get("os") != os_name:
        raise ValueError(f"release record OS mismatch: {os_name} vs {record.get('os')!r}")
    for name in ("archive", "binary"):
        if record.get(name) != expected[name]:
            raise ValueError(f"release record mismatch for {os_name}/{name}: {record.get(name)!r}")
    package_filename = expected["archive"]
    package_path = archive.with_name(package_filename)
    if archive.is_file() and archive.name == package_filename:
        package_path = archive
    actual_digest = software_digest(package_path, expected["binary"])
    if actual_digest != record["content_sha256"]:
        raise ValueError(f"archive content differs from the tested build: {package_path}")
    expected_hash = sha256(package_path)
    checksum = archive.with_name(package_filename + ".sha256")
    lines = checksum.read_text(encoding="utf-8").strip().splitlines()
    actual_hash = lines[0].split() if len(lines) == 1 else []
    if len(actual_hash) != 2 or actual_hash != [expected_hash, package_filename]:
        raise ValueError(f"SHA-256 file mismatch for {checksum}: {actual_hash}")


def bundle_command(arguments: argparse.Namespace) -> None:
    output = arguments.output
    if output.suffix.lower() != ".zip":
        raise ValueError("publication bundle must be a zip")
    matrix = release_matrix(package()["version"])
    expected = matrix[arguments.platform]
    if arguments.binary.name != expected["binary"]:
        raise ValueError(f"input binary must be named {expected['binary']}")
    scratch = work_dir() / ".local-release-tmp"
    scratch.mkdir(exist_ok=True)
    binary = work_dir() / ".local-release-tmp" / expected["binary"]
    validate_record(arguments.record, arguments.binary, expected)
    with zipfile.ZipFile(output, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        archive.write(arguments.record, arcname="record.json")
        archive.write(binary, arcname=expected["binary"])


def verify_command(arguments: argparse.Namespace) -> None:
    output = arguments.directory
    matrix = release_matrix(package()["version"])
    scratch = work_dir() / ".local-release-tmp"
    scratch.mkdir(exist_ok=True)
    expected = matrix[arguments.platform]
    archive = output / expected["archive"]
    if any(entry.is_symlink() for entry in scratch.rglob("*") if entry.name != "go_game"):
        raise ValueError("bundle must not contain symlinks")
    if any(entry.is_symlink() for entry in scratch.rglob("*")):
        raise ValueError("bundle must not contain symlinks")
    with zipfile.ZipFile(arguments.record) as bundle:
        names = bundle.namelist()
        if len(names) != 2 or set(names) != {"record.json", expected["binary"]}:
            raise ValueError("unexpected entries in the build bundle")
        for name in names:
            target = scratch / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(bundle.read(name))
    record = scratch / "record.json"
    validate_record(record, archive, expected)
    binary = arguments.binary or output / expected["binary"]
    extracted = scratch / expected["binary"]
    if binary.exists() and extracted.exists() and binary.samefile(extracted):
        raise ValueError("pass the tested binary explicitly when it has the archive filename")
    smoke_test(binary, package())
    print(f"Verified {archive.name} ({archive.stat().st_size} bytes)")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    tag = sub.add_parser("tag")
    tag.add_argument("tag", nargs="?")
    package_parser = sub.add_parser("package")
    package_parser.add_argument("binary", type=Path)
    package_parser.add_argument("--output-dir", required=True, type=Path)
    package_parser.add_argument("--archive", required=True)
    package_parser.add_argument("--mirror", type=Path)
    bundle = sub.add_parser("bundle")
    bundle.add_argument("output", type=Path)
    bundle.add_argument("--platform", choices=PLATFORM_ALIASES, required=True)
    bundle.add_argument("--record", type=Path, required=True)
    bundle.add_argument("--binary", type=Path, required=True)
    verify = sub.add_parser("verify")
    verify.add_argument("directory", type=Path)
    verify.add_argument("--platform", choices=PLATFORM_ALIASES, required=True)
    verify.add_argument("--record", type=Path, required=True)
    verify.add_argument("--binary", type=Path)
    args = parser.parse_args()
    try:
        if args.command == "tag":
            print(github_tag(args))
        elif args.command == "package":
            package_command(args)
        elif args.command == "bundle":
            bundle_command(args)
        elif args.command == "verify":
            verify_command(args)
    except (ValueError, KeyError, OSError, subprocess.SubprocessError, tarfile.TarError, zipfile.BadZipFile) as error:
        parser.exit(1, f"release check failed: {error}\n")


if __name__ == "__main__":
    main()
