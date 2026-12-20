"""Package an already-built x64 DLL. Run from the repository root with Python 3.9+."""
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import hashlib
import subprocess
import sys

if len(sys.argv) != 2:
    raise SystemExit("Usage: python tools/package.py path/to/dualsense_ps5.dll")

dll = Path(sys.argv[1]).read_bytes()
pe = int.from_bytes(dll[60:64], "little")
if dll[:2] != b"MZ" or dll[pe:pe+6] != b"PE\0\0\x64\x86" or b"dualsense_ps5_streaming\0" not in dll:
    raise SystemExit("Expected an x64 DualSense mod DLL")

rev = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
ini = Path("docs/pc-audio.ini").read_text(encoding="utf-8")
if ini != Path("dualsense-ps5.ini").read_text(encoding="utf-8").replace("\nspeaker=1\n", "\nspeaker=0\n"):
    raise SystemExit("Update docs/pc-audio.ini to match the current defaults first")

guide = f"""DualSense for PC layers  |  Windows x64  |  Experimental
Xbox Series build 1.0.2.1 on a compatible PC layer

1. Close the game and extract this ZIP.
2. Copy both files inside mods to ONE folder for your Windows layer.
   VODKA - Mods > Folders > Open folder
   larp - mods next to the executable or %LOCALAPPDATA%\\larp\\mods
   Darner - %LOCALAPPDATA%\\darner\\mods (use layer=darner if renamed)
   Other early DLL loaders - experimental. Set layer=manual and check for
   duplicate haptics. Keep controller input enabled.
   Upgrading? Back up both existing files outside mods and replace only the DLL.
3. Connect one controller over USB or Bluetooth and start the game.
   Check mods/dualsense-ps5.log for the detected controller and hooks.

Calls and police radio stay on your normal audio output. Leave the controller
audio endpoint enabled for USB haptics. To use the pad speaker, change speaker=0
to speaker=1 in dualsense-ps5.ini and restart.

For extra trigger cues, install ViceHook separately and set scene_triggers=1.
Keep lightbar=1. Native effects and haptics do not require these extra cues.
If a trigger stays stiff, close the game and power off the controller.
Do not force the trigger. Physical hardware behavior is unverified.

Remove the DLL to uninstall or restore your backup to roll back.
This archive contains no game files, loader or ViceHook.

Source and credits: https://github.com/yadavsachinX/dualsense-vodka/tree/{rev}
GPL-3.0-or-later. See licenses for the GPL and Opus notices.
DLL SHA-256: {hashlib.sha256(dll).hexdigest()}
"""
files = {
    "mods/dualsense-ps5.dll": dll,
    "mods/dualsense-ps5.ini": ini.encode(),
    "START-HERE.txt": guide.encode(),
    "licenses/LICENSE.txt": Path("LICENSE").read_bytes(),
    "licenses/Opus.txt": Path("third-party/opus-1.5.2/COPYING").read_bytes(),
}
out = Path("downloads/DualSense-Win64.zip")
out.parent.mkdir(exist_ok=True)
with ZipFile(out, "w") as z:
    for name, data in files.items():
        z.writestr(ZipInfo(name), data, compress_type=ZIP_DEFLATED, compresslevel=9)
with ZipFile(out) as z:
    if z.testzip() or {n: z.read(n) for n in z.namelist()} != files:
        raise SystemExit("Archive verification failed")
print(out, hashlib.sha256(out.read_bytes()).hexdigest())
