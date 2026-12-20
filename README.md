# DualSense for VODKA and compatible PC layers

This fork of [StuartVoid’s DualSense PS5](https://github.com/StuartVoid/dualsense-ps5-compatibility)
combines haptics, rumble, controller audio and lighting for GTA VI Xbox Series build **1.0.2.1**.
It also adds [optional adaptive trigger cues](#adaptive-trigger-cues) for selected gameplay events.

**Experimental.** The Windows x64 build and portable tests have been checked. In-game behavior,
controller feel and release timing still need testing on physical hardware.

## Requirements

- GTA VI, Xbox Series build 1.0.2.1 (PC), on a PC layer that loads DLLs from `mods` before startup.
  Supported targets include VODKA, larp/LarpCity, VIctory and darner.
- A DualSense (or DualSense Edge), over USB or Bluetooth, on Windows 10 or 11.
- [ViceHook](https://github.com/0x000NULL/vicehook) for game-state indicators and optional trigger cues.
  Basic haptics, speaker output and game-supplied colours work independently of ViceHook.

## Features

- **Haptics.** The game's haptic sounds, which the PS5 version plays on the pad's actuators, play on your
  DualSense. This works over USB (through the pad's audio) and over Bluetooth.
- **PS5 feel.** The PS5's haptic strength, its band limit for the actuators and its engine haptics. Its rumble
  levels for shakes and impacts. The player 1 light.
- **Speaker.** Phone, calls and the police radio come from the pad's speaker, as on the PS5. Over Bluetooth the
  sound is sent as Opus. `speaker_volume` in the ini turns it down.
- **Light bar and player lights.** The game's own PS5 light colours (police lights and the like) show first.
  The rest of the time the bar shows the game's state: health (or stamina), wanted level in police blue and red,
  stealth (yellow as someone grows suspicious, red when you are spotted) and fuel while you drive. The player lights
  under the touchpad show how full your magazine is, and your wanted stars over it. The game's state is read
  through [ViceHook](https://github.com/0x000NULL/vicehook); without it, only the game's own colours show.
- **Adaptive Speed Limiter** (off by default). The PS5's driving aid: with the gas held lightly, the car keeps
  to the road's speed limit.

## Install

Close the game and back up your DLL and INI outside `mods`. If upgrading, keep your existing INI.
The new trigger cues default to off when the key is absent.

1. Put `dualsense-ps5.dll` and `dualsense-ps5.ini` in the game's `mods` folder (the one your layer loads mods from).
2. With `haptics=1` the mod switches off VODKA's and larp's own DualSense haptics as it loads
   (`LARP_DS_HAPTICS=0`), so they play once. On another layer that has its own, turn those off.
3. Start the game. `mods\dualsense-ps5.log` lists each part and whether it was placed.

Restart after changing settings. To roll back, restore both backups. To uninstall, remove the DLL.

## Adaptive trigger cues

With one controller connected and ViceHook loaded, set these keys in the existing
`[dualsense-ps5]` section of [dualsense-ps5.ini](dualsense-ps5.ini).

```ini
scene_triggers=1
lightbar=1
```

The cues reuse the indicator readings. The layer report hook must be active so the mod can
see when a native effect takes control. Set `scene_triggers=0` to disable the added cues.

| Event | Trigger | Requested duration | Indicator setting |
| --- | --- | ---: | --- |
| Enter a vehicle | R2 | 150 ms | `lightbar_fuel=1` |
| Fuel falls to 15% or below | L2 | 110 ms | `lightbar_fuel=1` |
| Suspicion reaches 50% | L2 | 90 ms | `lightbar_stealth=1` |
| Detection begins | L2 | 140 ms | `lightbar_stealth=1` |
| Magazine indicator drops a level | R2 | 90 ms | `player_lights=ammo` |
| Wanted level rises | Both | 110 ms | Wanted or player lights enabled |
| Health falls by at least 5 percentage points in one sample | Both | 130 ms | `lightbar_base=health` |
| Stamina falls to 20% or below | L2 | 90 ms | `lightbar_base=stamina` |

Choose health or stamina as the base. The magazine indicator tracks quarters of a magazine,
so changing weapons can also cause a cue. There is no dedicated signal for each shot,
braking, menus or individual cutscenes.

Custom cues use strength **1 of 8** in the last four trigger zones and share a three-second
cooldown. Native effects keep their original strength. If the layer takes over one trigger,
the worker releases only the side it still controls. It retries a failed release twice and
stops issuing cues after an unresolved write failure. A crash, disconnect or delayed write
can prevent timely release. If resistance persists, stop using the effect, close the game
and power off the controller. Avoid forcing the trigger.

## How simultaneous output works

The mod mixes motor requests into streamed haptics because the controller’s native rumble
mode can silence haptics and speaker audio. It handles both rumble flags, preserves the last
motor request across trigger-only updates, and clears it on a flagged stop or empty state.
It protects active speaker routing, applies the current lights and recalculates Bluetooth
checksums after editing the report.

USB and Bluetooth track motor requests separately. One audio stream runs at a time.
Controllers on the same transport share motor state. Layers that bypass the intercepted
`WriteFile` call can still override outputs.

## Troubleshooting

- Check `mods/dualsense-ps5.log` for missing hooks. The mod skips hooks when the game bytes
  differ from the expected build or another mod has changed them.
- For missing cues, check ViceHook, the indicator settings above and the controller count.
  Temporarily enable `log_haptics=1` to inspect layer reports, then turn logging off.
- The mod does not read the game’s vibration setting. Use `haptics=0` in the INI.

## For layer authors

The DLL exports these `extern "C" fn() -> u8` a layer can ask, through `GetModuleHandleW("dualsense-ps5.dll")` and
`GetProcAddress`:

- `dualsense_ps5_streaming`: haptics are streaming to a pad, over USB or Bluetooth. Nothing to do: the mod
  already plays your motors in the haptics.
- `dualsense_ps5_playing`: always 0 since 1.0.3 (it used to ask you to still your motors while haptics sounded).
  `dualsense_ps5_bt_streaming` and `dualsense_ps5_bt_playing` are 1.0.0's names for these two.
- `dualsense_ps5_feel`: the PS5 feel is on. On the PS5, the light bar is dark until the game sets a colour.
- `dualsense_ps5_lights`: 1 since 1.1.0. The mod drives the light bar and the player lights, the game's own PS5
  colours included, and writes them into your DualSense reports as they go out. Leave them alone.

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
