"""Check a staged Raincheck package before it becomes a release archive."""
import mmap
from pathlib import Path
import sys


def check(folder: Path) -> None:
    executables = [p for p in folder.iterdir() if p.name in ("raincheck-viewer", "raincheck-viewer.exe")]
    if len(executables) != 1:
        raise SystemExit("Expected a single viewer executable")
    for entry in folder.rglob("*"):
        if entry.suffix.lower() in {".pdb", ".dmp", ".dll", ".so"} or "dlss" in entry.name.lower():
            raise SystemExit(f"Unexpected release file: {entry.name}")
    for name in ("README.md", "assets/branding/raincheck-logo.png", "LICENSE", "NOTICE.md", "THIRD-PARTY-LICENSES.md", "raincheck-install.json"):
        if not (folder / name).is_file():
            raise SystemExit(f"Missing {name}")

    # Check native strings too. Rust のパス置換は C の __FILE__ には適用されない。
    forbidden = (
        str(Path.home()), str(Path.cwd()), "api.github.com/repos/",
        "github.com/login/device", "github.com/login/oauth/access_token",
        "github.com/Aurora-Viewer/", "aurora-viewer.org", "discord.gg/TK4nbMGmKt",
        "nvngx_dlss.dll", "sl.interposer.dll",
    )
    with executables[0].open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as binary:
        for marker in forbidden:
            for encoding in ("utf-8", "utf-16-le"):
                if binary.find(marker.encode(encoding)) >= 0:
                    raise SystemExit(f"Unexpected path or service in executable: {marker}")


if __name__ == "__main__":
    check(Path(sys.argv[1]))
