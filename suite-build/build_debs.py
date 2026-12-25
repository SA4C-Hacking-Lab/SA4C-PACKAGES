#!/usr/bin/env python3
"""Turn every tool in SA4C-TOOLS/suite into a .deb for the app's native apt.
Usage: build_debs.py <suite dir> <output dir>   (bytefreq needs $CC for aarch64)"""
import json, os, pathlib, re, shutil, subprocess, sys, tempfile

PREFIX = "/data/data/com.sa4c.liton/files/usr"
VERSION = os.environ.get("SUITE_VERSION", "1.0.0")
suite, out = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
skip = shutil.ignore_patterns("__pycache__", "*.pyc", "tests")


def write_exec(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    path.chmod(0o755)


def deb(root, name, desc, depends, arch="all"):
    control = root / "DEBIAN/control"
    control.parent.mkdir(parents=True, exist_ok=True)
    text = (f"Package: {name}\nVersion: {VERSION}\nArchitecture: {arch}\n"
            f"Maintainer: SA4C\nSection: sa4c\nDescription: {desc}\n")
    if depends:
        text += f"Depends: {', '.join(depends)}\n"
    control.write_text(text)
    subprocess.run(["dpkg-deb", "--root-owner-group", "-Zxz", "-b", str(root),
                    str(out / f"{name}_{VERSION}_{arch}.deb")], check=True,
                   stdout=subprocess.DEVNULL)


def package(tool, work):
    """Stage one tool; returns (command, depends, arch)."""
    path = suite.parent / tool["path"]
    cmd = tool["name"]
    if tool["source"] == "portfolio-b" and cmd in commands:
        cmd = f"{cmd}-{path.name.split('-')[0]}"
    staged = work / PREFIX.lstrip("/")
    lib, binary = staged / "lib/sa4c-suite" / cmd, staged / "bin" / cmd
    real_lib = f"{PREFIX}/lib/sa4c-suite/{cmd}"

    if tool["source"] == "sa-100":
        # Run the tool's own Termux install step, pointed at the staging tree.
        builder = work.parent / f"{work.name}-builder"  # as the tool's build.sh expects
        shutil.copytree(path / "package", builder, ignore=skip)
        if (path / "vendor").is_dir():
            shutil.copytree(path / "vendor", builder, ignore=skip, dirs_exist_ok=True)
        subprocess.run(
            ["bash", "-ec", 'source "$TERMUX_PKG_BUILDER_DIR/build.sh"; termux_step_make_install'],
            check=True, env={**os.environ, "TERMUX_PREFIX": str(staged),
                             "TERMUX_PKG_BUILDER_DIR": str(builder)})
        shutil.rmtree(builder)
        for f in staged.rglob("*"):
            if f.is_file() and str(staged).encode() in f.read_bytes():
                f.write_bytes(f.read_bytes().replace(str(staged).encode(), PREFIX.encode()))
        return cmd, ["python"], "all"

    if (path / "build.sh").exists() and list(path.glob("*.c")):
        cc = os.environ.get("CC", "aarch64-linux-android24-clang")
        binary.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run([cc, "-O2", "-o", str(binary), *map(str, path.glob("*.c")), "-lm"], check=True)
        return cmd, [], "aarch64"

    if tool["source"] == "ltools":
        shutil.copytree(path, lib / path.name, ignore=skip)
        shutil.copytree(path.parent / "lib", lib / "lib", ignore=skip)
        run = f'exec {PREFIX}/bin/python "{real_lib}/{path.name}/{path.name}.py" "$@"'
    else:
        shutil.copytree(path, lib, ignore=skip)
        # Prefer the tool's main script; fall back to "python -m <package>".
        script = next((p for p in sorted(path.glob("*.py"))
                       if not p.name.startswith("__") and "__main__" in p.read_text()), None)
        if script:
            target = f'"{real_lib}/{script.name}"'
        else:
            target = f"-m {next(path.glob('*/__main__.py')).parent.name}"
        run = (f'PYTHONPATH="{real_lib}" PYTHONDONTWRITEBYTECODE=1 '
               f'exec {PREFIX}/bin/python {target} "$@"')
    write_exec(binary, f"#!{PREFIX}/bin/sh\n{run}\n")
    return cmd, ["python"], "all"


tools = json.loads((suite / "catalog.json").read_text())
commands, groups = set(), {}
for tool in tools:
    with tempfile.TemporaryDirectory() as tmp:
        work = pathlib.Path(tmp)
        os.chmod(work, 0o755)
        cmd, depends, arch = package(tool, work)
        commands.add(cmd)
        name = "sa4c-" + re.sub(r"[^a-z0-9+.-]", "-", cmd.lower()).removeprefix("sa-")
        deb(work, name, f"SA4C {tool['name']} ({tool['category']})", depends, arch)
        groups.setdefault(tool["category"][3:], []).append(name)

# One meta package per category, plus one for everything.
for category, names in groups.items():
    with tempfile.TemporaryDirectory() as tmp:
        os.chmod(tmp, 0o755)
        deb(pathlib.Path(tmp), f"sa4c-cat-{category}", f"All SA4C {category} tools", sorted(names))
with tempfile.TemporaryDirectory() as tmp:
    os.chmod(tmp, 0o755)
    deb(pathlib.Path(tmp), "sa4c-suite", "The whole SA4C tool suite",
        [f"sa4c-cat-{c}" for c in sorted(groups)])
(out / "commands.txt").write_text("\n".join(sorted(commands)) + "\n")
print(f"{len(commands)} tools, {len(groups)} categories")
