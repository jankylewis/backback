"""Check that a large valid archive reaches the signing check."""

import os
from pathlib import Path
import plistlib
import subprocess
import tempfile
import zipfile


def check_large_archive() -> None:
    script = Path(__file__).with_name("bb_make.sh")
    with tempfile.TemporaryDirectory(prefix="bb-cask-test-") as temp:
        root = Path(temp)
        app = root / "backback.app"
        macos = app / "Contents" / "MacOS"
        macos.mkdir(parents=True)
        binary = macos / "backback"
        binary.write_text("#!/bin/sh\nexit 0\n")
        binary.chmod(0o755)
        info = app / "Contents" / "Info.plist"
        with info.open("wb") as output:
            plistlib.dump(
                {
                    "CFBundleIdentifier": "io.github.jankylewis.backback.test",
                    "CFBundleExecutable": "backback",
                    "CFBundlePackageType": "APPL",
                    "CFBundleShortVersionString": "1.0.0",
                },
                output,
            )
        subprocess.run(["codesign", "--force", "--sign", "-", str(app)], check=True)
        archive = root / "backback-v1.0.0-macos-arm64.zip"
        with zipfile.ZipFile(archive, "w") as output:
            for path in app.rglob("*"):
                if path.is_file():
                    output.write(path, path.relative_to(root))
            for number in range(20_000):
                output.writestr(f"extra/file_{number:05}.txt", "")
        result = subprocess.run(
            ["bash", str(script), str(archive), "1.0.0"],
            capture_output=True,
            text=True,
            check=False,
            env=os.environ.copy(),
        )
        assert result.returncode == 2, result.stderr
        assert "archive is not Developer ID signed" in result.stderr, result.stderr
    print("large archive reached Developer ID check")


if __name__ == "__main__":
    check_large_archive()
