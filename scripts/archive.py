"""Create a source-only distribution from the project files."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

root = Path(__file__).resolve().parents[1]
names = [
    ".github/workflows", ".gitignore", ".gitattributes", "Build.cmd", "CHANGELOG.md", "LICENSE",
    "README.md", "README.uk.md", "index.html", "package.json", "package-lock.json", "tsconfig.json",
    "vite.config.ts", "installer", "src", "public", "tests", "docs", "scripts",
    "src-tauri/Cargo.toml", "src-tauri/Cargo.lock", "src-tauri/build.rs",
    "src-tauri/icons", "src-tauri/options.nsh", "src-tauri/src", "src-tauri/tauri.conf.json"
]
target = root / "release" / "Echo-1.0.0-source.zip"
target.parent.mkdir(exist_ok=True)
with ZipFile(target, "w", ZIP_DEFLATED, compresslevel=9) as archive:
    for name in names:
        base = root / name
        assert base.exists(), name
        for path in sorted(base.rglob("*")) if base.is_dir() else [base]:
            if path.is_file() and path.suffix != ".pyc":
                archive.write(path, "Echo/" + path.relative_to(root).as_posix())
with ZipFile(target) as archive:
    assert archive.testzip() is None
    print(len(archive.namelist()), "source files verified")

