<div align="center">

<a href="#audio-output"><img src="docs/cover.svg" width="100%" alt="DualSense for VODKA — choose where you hear calls and radio"></a>

<a href="#quick-start"><img src="docs/setup.svg" width="24%" alt="Quick start"></a> <a href="#audio-output"><img src="docs/audio.svg" width="24%" alt="PC audio"></a> <a href="#trigger-map"><img src="docs/map.svg" width="24%" alt="Triggers"></a> <a href="#troubleshooting"><img src="docs/fix.svg" width="24%" alt="Troubleshooting"></a>

**[Open the preset builder](docs/cue-explorer.html)** · [Controller map](#controller-map) · [Light bar](#lights) · [Build and test](#build-and-test)

</div>

# DualSense for VODKA

Feel the engine through the grips, see wanted stars on the player LEDs and choose where calls and police radio play. This [DualSense PS5 fork](https://github.com/StuartVoid/dualsense-ps5-compatibility) targets **GTA VI Xbox Series build 1.0.2.1** on Windows 10 and 11.

## Audio output

**Want the sound in your headphones and the feedback in your hands?** Close the game, change just this line under `[dualsense-ps5]` in your existing `mods/dualsense-ps5.ini`, then restart.

```ini
speaker=0
```

| Choose your output | Calls and police radio | Haptics, rumble, triggers and LEDs |
| --- | --- | --- |
| [PC audio preset](docs/pc-audio.ini) · `speaker=0` | Normal game output | Keep their own settings |
| [Default preset](dualsense-ps5.ini) · `speaker=1` | Controller speaker when available | Keep their own settings |
| [Quieter speaker](#presets) · `speaker_volume=35` | Controller at reduced volume | Keep their own settings |

**Keep `haptics=1` for tactile feedback.** If you already use `scene_triggers=1`, leave it enabled. Both downloadable INIs start with optional cues off. Edit your current file to preserve custom settings.

<details>
<summary><strong>Why can I still hear sound through the controller?</strong></summary>

The switch controls the mod’s [speaker routing](src/lib.rs). It does not change the Windows output device, silence other apps or remove mechanical noise. Choose your headphones or PC speakers as the game output. Leave the DualSense USB audio endpoint enabled because the actuators use its other channels. On Bluetooth, haptic packets continue independently of speaker audio.

Setting `speaker_volume=0` can silence routed dialogue. Use `speaker=0` to keep it in the normal game mix. Restore `speaker=1` and restart to route it back to the pad.

</details>

## Controller map

<a href="docs/cue-explorer.html"><img src="docs/outputs.svg" width="100%" alt="Controller diagram with speaker, haptics, lights, L2 and R2. Open the preset builder."></a>

> [!TIP]
> **[Try all eight events](docs/cue-explorer.html)** · Choose **Download raw file** on GitHub and open the saved HTML locally. Switch between PC and controller audio, preview the trigger response and export an INI. The preview works offline without touching the controller.

> [!NOTE]
> Experimental build. The Windows x64 DLL compiled and 22 portable tests passed with simulated writes. In-game timing and physical controller behavior still need verification.

## Quick start

Choose your setup. Expand a row for instructions.

<details>
<summary><strong>01 · First install with USB</strong></summary>

- GTA VI, Xbox Series build 1.0.2.1 (PC), on a PC layer that loads DLLs from `mods` before startup.
  Supported targets include VODKA, larp/LarpCity, VIctory and darner.
- A DualSense (or DualSense Edge), over USB or Bluetooth, on Windows 10 or 11.
- [ViceHook](https://github.com/0x000NULL/vicehook) for game-state indicators and optional trigger cues.
  Basic haptics, speaker output and game-supplied colours work independently of ViceHook.

1. [Build the DLL](#build-and-test) and connect the controller with a data-capable USB cable.
2. Place `dualsense-ps5.dll` and [dualsense-ps5.ini](dualsense-ps5.ini) in the layer’s `mods` folder.
3. Start the game and check `mods/dualsense-ps5.log` for the detected controller and installed hooks.

USB uses the controller’s audio endpoint. Channel 2 carries speaker audio and channels 3 and 4 drive the actuators.

</details>

<details>
<summary><strong>02 · First install with Bluetooth</strong></summary>

Use Windows 10 or 11, a DualSense or DualSense Edge and a compatible layer for build 1.0.2.1. Pair the controller in Windows and unplug USB for this test.

1. Put the [built DLL](#build-and-test) and [default INI](dualsense-ps5.ini) in `mods`.
2. Launch the game and look for `haptics: playing over Bluetooth` in the log.
3. Check short menu ticks, then listen for controller audio during rumble. Bluetooth sends Opus speaker audio alongside haptic samples.

</details>

<details>
<summary><strong>03 · Upgrade, roll back or remove</strong></summary>

Close the game and back up the DLL and INI outside `mods`. Replace the DLL and keep the old INI. Missing `scene_triggers` means off. Restore both backups to roll back or remove the DLL to uninstall.

</details>

With `haptics=1`, the mod disables duplicate VODKA and larp haptics via `LARP_DS_HAPTICS=0`. Disable duplicate output manually on other layers if needed.

## Trigger map

Select **[L2](#left-trigger)**, **[R2](#right-trigger)** or **[both](#both-triggers)**. Times are requested durations. [Read the cue logic](src/cues.rs).

To enable cues, connect one controller, load [ViceHook](https://github.com/0x000NULL/vicehook) and use the [cue preset](#presets). The layer report hook must be active. Set `scene_triggers=0` to disable custom cues.

### Left trigger

| Event | L2 | Indicator setting |
| --- | ---: | --- |
| Low fuel | 110 ms | `lightbar_fuel=1` |
| Growing suspicion | 90 ms | `lightbar_stealth=1` |
| Detected | 140 ms | `lightbar_stealth=1` |
| Low stamina | 90 ms | `lightbar_base=stamina` |

### Right trigger

| Event | R2 | Indicator setting |
| --- | ---: | --- |
| Enter a vehicle | 150 ms | `lightbar_fuel=1` |
| Magazine drops | 90 ms | `player_lights=ammo` |

### Both triggers

| Event | Both | Indicator setting |
| --- | ---: | --- |
| Wanted level rises | 110 ms | `lightbar_wanted=police` |
| Health drops | 130 ms | `lightbar_base=health` |

<details>
<summary><strong>What exactly fires each cue?</strong></summary>

- **Enter a vehicle** — The character changes from on foot to seated in a vehicle.
- **Low fuel** — Fuel crosses from above 15% to 15% or less while seated.
- **Growing suspicion** — Suspicion crosses 50% on the way up.
- **Detected** — Detection changes from inactive to active.
- **Magazine drops** — The magazine indicator loses a quarter-level. Switching weapons can also cause this.
- **Wanted level rises** — The wanted level increases. Any enabled wanted display or player LED mode supplies this reading.
- **Health drops** — Health drops by at least five percentage points in one sample and stays above zero.
- **Low stamina** — Stamina crosses from above 20% to 20% or less.

Health and stamina share one setting. There is no dedicated signal for braking, individual shots, menus or cutscenes.

</details>

Custom cues use strength **1 of 8** in the last four trigger zones and share a three-second
cooldown. Native effects keep their original strength. If the layer takes over one trigger,
the worker releases only the side it still controls. It retries a failed release twice and
stops issuing cues after an unresolved write failure. A crash, disconnect or delayed write
can prevent timely release. If resistance persists, stop using the effect, close the game
and power off the controller. Avoid forcing the trigger.

## Presets

Expand one option. Replace the matching keys under `[dualsense-ps5]` in the [INI](dualsense-ps5.ini), then restart. These snippets change only the listed keys.

<details>
<summary><strong>Event cues · health, driving, stealth and wanted level</strong></summary>

```ini
scene_triggers=1
lightbar=1
lightbar_base=health
lightbar_fuel=1
lightbar_stealth=1
lightbar_wanted=police
player_lights=ammo
```

</details>

<details>
<summary><strong>Stamina · switch the base reading</strong></summary>

```ini
scene_triggers=1
lightbar=1
lightbar_base=stamina
```

</details>

<details>
<summary><strong>Quiet speaker · keep haptics and reduce call volume</strong></summary>

```ini
haptics=1
speaker=1
speaker_volume=35
```

</details>

<details>
<summary><strong>Driving · enable the optional adaptive speed limiter</strong></summary>

```ini
speed_limiter=1
lightbar=1
lightbar_fuel=1
```

</details>

<details>
<summary><strong>Native triggers · disable added cues and the speed limiter</strong></summary>

```ini
scene_triggers=0
speed_limiter=0
```

</details>

The speed limiter eases off the throttle near the road limit during a light press. The speaker carries calls and police radio. `ps5_feel=1` enables PS5-style gain, actuator filtering, engine haptics, shake levels and the player-one light.

## Lights

<details>
<summary><strong>Which colour wins when several events overlap?</strong></summary>

The first available effect wins. [Inspect the indicator](src/indicator.rs) or [see how game colours override it](src/lights.rs).

| Priority | Source | What you see |
| ---: | --- | --- |
| 1 | Game | The game’s own colour |
| 2 | Wanted | Police flashes or star colours |
| 3 | Detected | Yellow flashes, then red |
| 4 | Suspicion | Yellow brightens with suspicion |
| 5 | Fuel | Green to red, flashing at low fuel |
| 6 | Base | Health, stamina or game colours only |

The player LEDs show wanted stars over magazine level. Without ViceHook the game can still supply its own colours.

</details>

## Troubleshooting

<details>
<summary><strong>No trigger cues</strong></summary>

Look for both `trigger cues enabled for indicator events` and `light bar indicator: running as a ViceHook script` in `mods/dualsense-ps5.log`. Check the [preset](#presets), one connected pad and the three-second cooldown. An active native effect can reserve either trigger.

</details>

<details>
<summary><strong>A trigger stays stiff</strong></summary>

Stop using the effect. Close the game, power off the controller and set `scene_triggers=0` before restarting. Do not force the trigger.

</details>

<details>
<summary><strong>Haptics or audio drop out during rumble</strong></summary>

Check the log for `layer's DualSense reports: seen`. A layer that bypasses the intercepted write path can override output. Test one connection at a time. The mod reads `haptics` from the INI independently of the game vibration setting.

</details>

<details>
<summary><strong>A hook is missing or I need a diagnostic log</strong></summary>

Check the build number and look for `not placed`. Modified game bytes can cause hooks to be skipped. Set `log_haptics=1` temporarily, reproduce the issue and turn it back off.

</details>

## Signal path

[Layer reports](src/layer.rs) → [Output merge](src/output.rs) → [USB or Bluetooth](src/pad.rs)

[Indicator samples](src/game.rs) → [Event detector](src/cues.rs) → [Trigger worker](src/trigger.rs)

The mod mixes motor requests into streamed haptics because the controller’s native rumble
mode can silence haptics and speaker audio. It handles both rumble flags, preserves the last
motor request across trigger-only updates, and clears it on a flagged stop or empty state.
It protects active speaker routing, applies the current lights and recalculates Bluetooth
checksums after editing the report.

USB and Bluetooth track motor requests separately. One audio stream runs at a time.
Controllers on the same transport share motor state. Layers that bypass the intercepted
`WriteFile` call can still override outputs.

<details>
<summary><strong>Layer authors · DLL exports and compatibility</strong></summary>

The DLL exports these `extern "C" fn() -> u8` a layer can ask, through `GetModuleHandleW("dualsense-ps5.dll")` and
`GetProcAddress`:

- `dualsense_ps5_streaming`: haptics are streaming to a pad, over USB or Bluetooth. Nothing to do: the mod
  already plays your motors in the haptics.
- `dualsense_ps5_playing`: always 0 since 1.0.3 (it used to ask you to still your motors while haptics sounded).
  `dualsense_ps5_bt_streaming` and `dualsense_ps5_bt_playing` are 1.0.0's names for these two.
- `dualsense_ps5_feel`: the PS5 feel is on. On the PS5, the light bar is dark until the game sets a colour.
- `dualsense_ps5_lights`: 1 since 1.1.0. The mod drives the light bar and the player lights, the game's own PS5
  colours included, and writes them into your DualSense reports as they go out. Leave them alone.

</details>

## Build and test

Use Rust 1.88 or newer and a C compiler for the bundled Opus encoder. On Windows with MSVC,
run the following from the repository root.

```sh
cargo build --locked --release
cargo test --locked --release --lib
```

Rename `target/release/dualsense_ps5.dll` to `dualsense-ps5.dll` for installation.
For a Windows GNU cross-build with MinGW-w64 and the Rust target installed, run
`cargo build --locked --release --target x86_64-pc-windows-gnu`.

The [portable tests](portable/src/lib.rs) use the same Rust modules and bundled encoder
with simulated controller writes. Run them from the repository root on Linux.

```sh
cargo test --locked --manifest-path portable/Cargo.toml
```

For a hardware check, test USB and Bluetooth separately. Check menu ticks, speaker audio
during rumble, light changes during trigger effects, motor stops and reconnects.
Verify that disabling cues restores the layer’s trigger behavior.

## Credits and licence

[GPL-3.0-or-later](LICENSE).

- Trigger packet reference from [Nielk1’s DualSense effect factories](https://gist.github.com/Nielk1/6d54cc2c00d2201ccb8c2720ad7538db).
- Haptics port: lobomfz, VIctory-xmem#273. Bluetooth haptics, speaker and the standalone mod: StuartVoid.
- PS5 feel, engine haptics, rumble levels, speed limiter and speaker routing: ported from
  [DualSense PS5 Parity 1.3](https://github.com/Chris346logo/dualsense-ps5-parity) (GPL-3.0-or-later).
- Light bar indicator: ported from [DualSense Lightbar Indicator](https://git.gtahub.st/rdtg/dualsense-lightbar-indicator)
  0.1.0 by RDTG (GPL-3.0). The game's own light effects: lobomfz, VIctory-xmem#273.
- Police radio on the speaker: larpcity/larp pull request 3116 (a-elkaim, GPL-3.0).
- Bluetooth speaker report: [DS5Dongle](https://github.com/awalol/DS5Dongle) (MIT).
- Bluetooth haptics report layout: Sdore's research in [SAxense](https://apps.sdore.me/SAxense). No code was copied.
- libopus 1.5.2 (Xiph.Org, BSD-3-Clause, `third-party/opus-1.5.2/COPYING`).

[↑ Back to the controller](#dualsense-for-vodka) · [Audio output](#audio-output) · [Presets](#presets) · [Troubleshooting](#troubleshooting)
