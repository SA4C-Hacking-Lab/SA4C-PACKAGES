#!/usr/bin/env python3
"""Turn every tool in SA4C-TOOLS/suite into a .deb for the app's native apt.
Usage: build_debs.py <suite dir> <output dir>   (bytefreq needs $CC for aarch64)"""
import hashlib, io, json, os, pathlib, re, shutil, subprocess, sys, tarfile, tempfile, urllib.request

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


# Pinned releases of the two zsh plugins, checked by SHA-256.
ZSH_PLUGINS = [
    ("zsh-autosuggestions", "v0.7.1", "0df7affff21cd87ed298e6a3970ed08a1dd66a6efa676454ee5b091ad503badf"),
    ("zsh-syntax-highlighting", "0.8.0", "5981c19ebaab027e356fe1ee5284f7a021b89d4405cc53dc84b476c3aee9cc32"),
]


def zsh_package():
    """sa4c-zsh: the smart shell the app switches to once it is installed."""
    with tempfile.TemporaryDirectory() as tmp:
        work = pathlib.Path(tmp)
        os.chmod(work, 0o755)
        share = work / PREFIX.lstrip("/") / "share/sa4c-zsh"
        share.mkdir(parents=True)
        for plugin, tag, digest in ZSH_PLUGINS:
            url = f"https://codeload.github.com/zsh-users/{plugin}/tar.gz/refs/tags/{tag}"
            data = urllib.request.urlopen(url, timeout=120).read()
            if hashlib.sha256(data).hexdigest() != digest:
                sys.exit(f"{plugin}: checksum mismatch")
            with tarfile.open(fileobj=io.BytesIO(data)) as archive:
                archive.extractall(work.parent / f"{work.name}-src", filter="data")
            source = next((work.parent / f"{work.name}-src").glob(f"{plugin}-*"))
            shutil.copytree(source, share / plugin,
                            ignore=shutil.ignore_patterns(".github", "spec", "tests", "test-data", "docs"))
        shutil.rmtree(work.parent / f"{work.name}-src")
        config = work / PREFIX.lstrip("/") / "etc/sa4c.zshrc"
        config.parent.mkdir(parents=True)
        text = (pathlib.Path(__file__).parent / "sa4c.zshrc").read_text()
        config.write_text(text.replace("${SA4C_ZSH_DIR}", f"{PREFIX}/share/sa4c-zsh"))
        deb(work, "sa4c-zsh", "SA4C smart shell: zsh with suggestions and highlighting", ["zsh"])


def editor_package():
    """sa4c-editor: the sae code editor, cross-compiled beforehand (SAE_BIN)."""
    with tempfile.TemporaryDirectory() as tmp:
        work = pathlib.Path(tmp)
        os.chmod(work, 0o755)
        target = work / PREFIX.lstrip("/") / "bin/sae"
        target.parent.mkdir(parents=True)
        shutil.copy(os.environ["SAE_BIN"], target)
        target.chmod(0o755)
        deb(work, "sa4c-editor", "SA Editor (sae): terminal code editor", [], "aarch64")


zsh_package()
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
        [f"sa4c-cat-{c}" for c in sorted(groups)] + (["sa4c-editor"] if os.environ.get("SAE_BIN") else []))
if os.environ.get("SAE_BIN"):
    editor_package()
(out / "commands.txt").write_text("\n".join(sorted(commands)) + "\n")
print(f"{len(commands)} tools, {len(groups)} categories")
