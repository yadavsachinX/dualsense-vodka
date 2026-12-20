<div align="center">

<a href="#quick-start"><img src="docs/cover.svg" width="100%" alt="DualSense for PC layers — choose where you hear calls and radio"></a>

<a href="#quick-start"><img src="docs/setup.svg" width="24%" alt="Quick start"></a> <a href="#audio-output"><img src="docs/audio.svg" width="24%" alt="PC audio"></a> <a href="#trigger-map"><img src="docs/map.svg" width="24%" alt="Triggers"></a> <a href="#troubleshooting"><img src="docs/fix.svg" width="24%" alt="Troubleshooting"></a>

### [⬇ Download for Windows x64 · 941 KiB](https://github.com/yadavsachinX/dualsense-vodkaEnhanced/raw/da5732dd2f3dbb5e6e0b99f9c6e0a2bbf3cdd3ac/downloads/DualSense-Win64.zip)

**[Open the preset builder](docs/cue-explorer.html)** · [Controller map](#controller-map) · [Light bar](#lights) · [Build and test](#build-and-test)

</div>

# DualSense for PC layers

Feel the engine through the grips, see wanted stars on the player LEDs and choose where calls and police radio play. This [DualSense PS5 fork](https://github.com/StuartVoid/dualsense-ps5-compatibility) targets **GTA VI Xbox Series build 1.0.2.1** on Windows 10 and 11.

## Quick start

**Windows 10 or 11 · DualSense or DualSense Edge · USB or Bluetooth**

### Pick your layer

| Windows layer | Where to put the DLL and INI | Preset builder |
| --- | --- | --- |
| [VODKA](https://github.com/skuza-oss/vodka) | **Mods → Folders → Open folder** beside `vodka.exe` | Auto or VODKA |
| [larp](https://github.com/larp-more-better/larp-more-better) | `mods` beside the executable or `%LOCALAPPDATA%\larp\mods` | Auto or larp |
| [Darner](https://github.com/darner-desktop/darner) | `%LOCALAPPDATA%\darner\mods` | Auto for `darner.exe`, Darner if renamed |
| Other Windows loaders, including compatible VIctory builds | Use the loader’s early DLL folder only if it supports this game build | Manual |

Install in **one folder only**. The first three entries follow their loaders’ source or setup guides. In-game behavior remains unverified. Other loaders are experimental and must load the DLL before game startup. This ZIP targets Windows x64.

<details>
<summary><strong>What does the layer selector change?</strong></summary>

With `haptics=1`, the mod asks the host to silence its own haptics mixer so the same vibration plays once. The setting applies to this process only.

- `layer=auto` detects `darner.exe` and sets `DARNER_DS_HAPTICS=0`. All other names keep the previous `LARP_DS_HAPTICS=0` behavior. Older INIs use Auto.
- `layer=darner`, `layer=vodka` or `layer=larp` picks the mixer explicitly.
- `layer=manual` or `haptics=0` leaves both host settings untouched. In Manual, turn off duplicate haptics in the loader if needed. Keep controller input enabled.

Check the log for the mixer setting. Hearing calls on the PC is a separate choice controlled by `speaker=0`.

</details>

### Install

1. Close the game. [Download the Windows ZIP](https://github.com/yadavsachinX/dualsense-vodkaEnhanced/raw/da5732dd2f3dbb5e6e0b99f9c6e0a2bbf3cdd3ac/downloads/DualSense-Win64.zip) and select **Extract All**.
2. Open the extracted `mods` folder. Copy **dualsense-ps5.dll** and **dualsense-ps5.ini** into the folder listed [for your layer](#pick-your-layer).
3. Connect your controller and launch the game. Look for `mods/dualsense-ps5.log` to confirm the mod loaded.

> [!IMPORTANT]
> **Upgrading?** Back up both files outside `mods` first. Replace only the DLL to keep your settings. Avoid nesting one `mods` folder inside another.

The ZIP keeps calls on your **PC or headphones**, with haptics on. No Rust install needed. For controller audio, set `speaker=1`. For extra [trigger cues](#trigger-map), install [ViceHook](https://github.com/0x000NULL/vicehook) separately and set `scene_triggers=1` with `lightbar=1`. Restart after changes.

<details>
<summary><strong>Connection tips, rollback and uninstall</strong></summary>

- **USB** · Use a data cable and keep the controller audio endpoint enabled for haptics.
- **Bluetooth** · Pair in Windows and unplug USB. Check the log for `haptics: playing over Bluetooth`.
- **Duplicate vibrations** · Check your [layer setting](#pick-your-layer) and make sure only one copy of the mod is installed.
- **Rollback** · Close the game and restore your backup. To uninstall, remove the mod DLL.

</details>

<details>
<summary><strong>Verify the download or inspect the source</strong></summary>

This experimental unsigned DLL was cross-compiled with Rust 1.88 and MinGW-w64. [Source snapshot](https://github.com/yadavsachinX/dualsense-vodkaEnhanced/tree/6faa3a5cbe559c41c19a3421b2f8b407ad49c884) · [Archive](downloads/DualSense-Win64.zip) · [Packaging script](tools/package.py)

Run this in PowerShell from the folder containing the downloaded ZIP.

```powershell
Get-FileHash .\DualSense-Win64.zip -Algorithm SHA256
```

Expected SHA-256 for this ZIP is `d8cf4f06543df38613ae6e61077b39a0349547b47cb09285ce27bab883a5a64d`.

</details>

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

**Keep `haptics=1` for tactile feedback.** Both downloadable INIs and the preset builder start with custom pulses off. Edit your current file to preserve custom settings.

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
> Experimental build. The Windows x64 DLL compiled and 34 portable tests passed with simulated writes. In-game timing and physical controller behavior still need verification.

## Trigger map

**Want just the native triggers?** Set `scene_triggers=0` in your current INI and restart the game. This leaves haptics, speaker routing and lights alone. If you exported a preset with an older builder, check this line even if you never switched on custom effects yourself.

[VODKA’s vehicle code](https://github.com/skuza-oss/vodka/blob/da4549a766325faecbd58d7c0b830b1614d2b44b/crates/larp-loader/src/vehicle_notch.rs) supplies a notch about **70% through R2 travel** in eligible cars. The mod passes that through. No ViceHook or speed limiter is needed for the notch. Other layers choose their own trigger profiles.

### Optional custom pulses

The eight events below are additions made by this mod. For example, getting into a car can cause a brief R2 pulse even when you haven’t touched the accelerator. These cues are separate from the game’s trigger effects.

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
<summary><strong>Custom pulses · health, driving, stealth and wanted level</strong></summary>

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
<summary><strong>Custom pulses · use stamina instead of health</strong></summary>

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
<summary><strong>Native triggers · keep your speed limiter preference</strong></summary>

```ini
scene_triggers=0
```

</details>

The speed limiter eases off the throttle near the road limit during a light press. The speaker carries calls and police radio. `ps5_feel=1` enables PS5-style gain, actuator filtering, engine haptics, shake levels and the player-one light.

## Rumble and light bar options

These settings are optional. Older INIs keep their existing behavior. Edit the keys under `[dualsense-ps5]` or expand **Rumble and lighting** in the [offline preset builder](docs/cue-explorer.html), then restart the game.

| Option | Default | When to change it |
| --- | --- | --- |
| `rumble_synth` | `0` | Set to `1` for smoother motor starts and stops. USB reduces rumble under loud game haptics. Bluetooth adds separate tones after filtering. |
| `ps5_lightbar` | `1` | Set to `0` to skip the game's RGB effects and dark idle bar. Keep `lightbar=1` for indicators and optional scene cues. |
| `light_refresh` | `0` | Set to `1` if a remapper leaves the wrong colour. With the layer hook and indicators enabled, the mod resends the current colour every three seconds for one connected controller on its active haptics stream. |

To give RGB control back to the layer completely, set both `ps5_lightbar=0` and `lightbar=0`. This also turns off indicator-based scene cues. The player-one LED still follows `ps5_feel`. These switches leave `speaker` and `speaker_volume` unchanged.

## Lights

<details>
<summary><strong>Which colour wins when several events overlap?</strong></summary>

The first enabled, available effect wins. [Inspect the indicator](src/indicator.rs) or [see how game colours override it](src/lights.rs).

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
- `dualsense_ps5_feel`: the PS5 feel is on. The dark idle bar also requires `ps5_lightbar=1`.
- `dualsense_ps5_lights`: returns 1 when either `ps5_lightbar` or `lightbar` is enabled. When both are off, the layer can drive RGB.

</details>

## Build and test

Only developers need these steps. After building, run `python tools/package.py target/release/dualsense_ps5.dll` from a clean source checkout with Python 3.9+ and Git to rebuild the ZIP. When publishing a new build, update the pinned download links and SHA-256 above.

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

- Rumble synthesis and light controls adapted from [felix-297’s PR #1](https://github.com/StuartVoid/dualsense-ps5-compatibility/pull/1) at [0818519](https://github.com/felix-297/dualsense-ps5-compatibility/commit/0818519401846dd4a0592d91e4d885a2018423a2). The rumble voices build on VODKA PR 518 by swad231 and larpcity/larp PRs 1909 and 3351 by a-elkaim (GPL-3.0).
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

[↑ Back to the controller](#dualsense-for-pc-layers) · [Audio output](#audio-output) · [Presets](#presets) · [Troubleshooting](#troubleshooting)
