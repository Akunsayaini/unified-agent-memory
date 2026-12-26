"""Create platform-specific binary and benchmark artifact names."""
import platform
import shutil
import sys
from pathlib import Path

output = Path("dist")
output.mkdir(exist_ok=True)
os_name = {"Windows": "windows", "Linux": "linux", "Darwin": "macos"}[platform.system()]
machine = platform.machine().lower()
arch = {"amd64": "x86_64", "x64": "x86_64", "aarch64": "arm64"}.get(machine, machine)
suffix = ".exe" if os_name == "windows" else ""
name = f"uam-{os_name}-{arch}"
shutil.copy2(Path("target") / "release" / ("uam" + suffix), output / (name + suffix))
benchmark = Path(sys.argv[1])
shutil.copy2(benchmark, output / (name + "-benchmark.json"))
