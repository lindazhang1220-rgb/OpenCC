"""Package the verified Audacity module for installation outside the Audacity bundle."""
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile


def pack(module, app, output):
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        target = work / "root/Library/Application Support/audacity/modules/mod-opencc-stems.so"
        target.parent.mkdir(parents=True)
        shutil.copy2(module, target)
        links = subprocess.check_output(["otool", "-L", target], text=True).splitlines()[1:]
        changes = []
        for entry in links:
            name = entry.strip().split(" (", 1)[0]
            if name.startswith("@loader_path/../Frameworks/"):
                if not (app / "Contents/Frameworks" / Path(name).name).is_file():
                    raise ValueError(f"Audacity dependency is unavailable: {name}")
                changes.extend(["-change", name, name.replace("@loader_path", "@executable_path", 1)])
        if changes:
            subprocess.run(["install_name_tool", *changes, target], check=True)
        subprocess.run(["codesign", "--force", "--sign", "-", "--timestamp=none", target], check=True)
        scripts = work / "scripts"
        scripts.mkdir()
        preinstall = scripts / "preinstall"
        shutil.copy2(Path(__file__).resolve().parents[1] / "integrations/audacity/macos-preinstall.sh", preinstall)
        preinstall.chmod(0o755)
        subprocess.run(["pkgbuild", "--root", work / "root", "--scripts", scripts,
                        "--identifier", "org.openstems.opencc.audacity-receiver", "--version", "1.2.0",
                        "--install-location", "/", output], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("module", "app", "output"):
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    pack(args.module, args.app, args.output)
