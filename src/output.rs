//! Merge layer requests without replaying unrelated trigger, LED or audio commands.
use crate::lights::{self, Shown};
use crate::reports::{Audio, crc32, state_report};

const RUMBLE: u8 = 0x03;
const RUMBLE_V2: u8 = 0x04;

pub fn flags_at(report: &[u8]) -> Option<(usize, bool)> {
    match report {
        [0x02, ..] if report.len() >= 48 => Some((1, false)),
        [0x31, _, 0x10, ..] if report.len() >= 78 => Some((3, true)),
        _ => None,
    }
}

// Packed as light, heavy, legacy flags, enhanced flag. A partial update
// without motor fields leaves the previous request in force.
pub fn request(e: &[u8]) -> Option<u32> {
    let legacy = e[0] & RUMBLE;
    let enhanced = e[38] & RUMBLE_V2;
    if legacy | enhanced == 0 {
        // Some layers exit rumble with an empty state instead of a flagged stop.
        return e[..47].iter().all(|&b| b == 0).then_some(0);
    }
    Some(u32::from_le_bytes([e[2], e[3], legacy, enhanced]))
}

fn finish(mut r: Vec<u8>, bluetooth: bool) -> Vec<u8> {
    if bluetooth {
        let crc = crc32(&[&[0xA2], &r[..74]]);
        r[74..78].copy_from_slice(&crc.to_le_bytes());
    }
    r
}

pub fn merge(report: &[u8], streaming: bool, speaker: bool, shown: Shown) -> Option<Vec<u8>> {
    let (at, bluetooth) = flags_at(report)?;
    let e = &report[at..];
    let quiet = streaming && (e[0] & RUMBLE != 0 || e[38] & RUMBLE_V2 != 0);
    let protect = speaker && e[0] & 0xa0 != 0;
    if !quiet && !protect && shown == Shown::default() {
        return None;
    }
    let mut r = report.to_vec();
    let e = &mut r[at..];
    if quiet {
        e[0] &= !RUMBLE;
        e[38] &= !RUMBLE_V2;
        e[2..4].fill(0);
    }
    if protect {
        // Keep the speaker route and volume while preserving other audio controls.
        if e[0] & 0x80 != 0 {
            e[7] |= 0x38;
        }
        if e[0] & 0x20 != 0 {
            e[5] = 0x64;
        }
    }
    lights::apply(e, shown);
    Some(finish(r, bluetooth))
}

pub fn restore(bluetooth: bool, packed: u32) -> Option<Vec<u8>> {
    let [light, heavy, legacy, enhanced] = packed.to_le_bytes();
    if light | heavy == 0 {
        return None;
    }
    let mut r = state_report(bluetooth, 48, Audio::Untouched, Shown::default());
    let at = if bluetooth { 3 } else { 1 };
    let e = &mut r[at..];
    e[0] = legacy;
    e[38] = enhanced;
    e[2] = light;
    e[3] = heavy;
    Some(finish(r, bluetooth))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_presets_keep_native_r2_notch_and_release() {
        use crate::config::Config;
        for ini in [include_str!("../dualsense-ps5.ini"), include_str!("../docs/pc-audio.ini")] {
            let config = Config::parse(ini);
            assert!(!config.scene_triggers);
            assert!(config.haptics);
            for (bt, at, length) in [(false, 1, 48), (true, 3, 78)] {
                // A sample single-zone R2 program followed by the layer's release.
                for effect in [[0x21, 0x80, 0], [0x05, 0, 0]] {
                    let mut report = state_report(bt, length, Audio::Untouched, Shown::default());
                    report[at] = 0x04 | RUMBLE;
                    report[at + 10..at + 13].copy_from_slice(&effect);
                    let out = merge(&report, config.haptics, config.speaker, Shown::default()).unwrap();
                    assert_eq!(out[at], 0x04);
                    assert_eq!(&out[at + 10..at + 21], &report[at + 10..at + 21]);
                }
            }
        }
    }

    #[test]
    fn simultaneous_output_preserves_both_trigger_programs() {
        for (bt, at, length) in [(false, 1, 48), (true, 3, 78), (true, 3, 547)] {
            for legacy in 0..=3 {
                for enhanced in [0, 4] {
                    let mut r = state_report(bt, length, Audio::Untouched, Shown::default());
                    let e = &mut r[at..];
                    e[0] = 0xac | legacy;
                    e[1] = 0x01;
                    e[2..4].copy_from_slice(&[23, 76]);
                    e[7] = 0x41;
                    e[38] = 1 | enhanced;
                    for (i, byte) in e[10..32].iter_mut().enumerate() {
                        *byte = i as u8 + 1;
                    }
                    let lights = Shown { rgb: Some([7, 8, 9]), leds: Some(4) };
                    let out = merge(&r, true, true, lights).unwrap();
                    let e = &out[at..];
                    assert_eq!(out.len(), length);
                    assert_eq!(&e[10..32], &r[at + 10..at + 32]);
                    assert_eq!((e[0], e[1], e[5], e[7], e[38]), (0xac, 0x15, 100, 0x79, 3));
                    assert_eq!(&e[43..47], &[4, 7, 8, 9]);
                    if legacy | enhanced != 0 {
                        assert_eq!(&e[2..4], &[0, 0]);
                    }
                    if bt {
                        assert_eq!(out[74..78], crc32(&[&[0xa2], &out[..74]]).to_le_bytes());
                        assert_eq!(&out[78..], &r[78..]);
                    }
                }
            }
        }
    }

    #[test]
    fn empty_state_stops_rumble() {
        assert_eq!(request(&[0; 47]), Some(0));
        assert!(restore(true, 0).is_none());
    }

    #[test]
    fn partial_updates_and_motor_stop_are_distinct() {
        let mut e = [0; 47];
        e[0] = 0x0c;
        e[1] = 0x14;
        assert_eq!(request(&e), None);
        e[38] = 4;
        e[2..4].copy_from_slice(&[10, 100]);
        let m = request(&e).unwrap();
        for (bt, at) in [(true, 3), (false, 1)] {
            let r = restore(bt, m).unwrap();
            assert_eq!(request(&r[at..]), Some(m));
            assert_eq!(r[at], 0);
            assert_eq!(r[at + 1], 0);
            if bt {
                assert_eq!(r[74..78], crc32(&[&[0xa2], &r[..74]]).to_le_bytes());
            }
        }
        e[2..4].fill(0);
        assert!(restore(false, request(&e).unwrap()).is_none());
    }

    #[test]
    fn idle_and_unrecognized_reports_pass_through() {
        for bt in [true, false] {
            let mut r = state_report(bt, 48, Audio::Restored, Shown::default());
            let at = if bt { 3 } else { 1 };
            r[at] |= 3;
            assert!(merge(&r, false, false, Shown::default()).is_none());
            for n in 0..r.len() {
                assert!(merge(&r[..n], true, true, Shown::default()).is_none());
            }
            r[0] = 0x36;
            assert!(merge(&r, true, true, Shown::default()).is_none());
        }
    }

    #[test]
    fn speaker_off_does_not_take_over_layer_audio() {
        let mut r = state_report(false, 48, Audio::Restored, Shown::default());
        r[1] |= 0x23;
        r[6] = 51;
        let out = merge(&r, true, false, Shown::default()).unwrap();
        assert_eq!(&out[5..], &r[5..]);
        assert_eq!(out[1], 0xa0);
    }
}
