//! Optional event cues. Never synthesize continuous resistance from a persistent state.
use crate::indicator::Sample;
use crate::reports::{Audio, crc32, state_report};

pub const RIGHT: u8 = 4;
pub const LEFT: u8 = 8;
pub const BOTH: u8 = RIGHT | LEFT;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue(pub u8, pub u64);

fn crossed(a: Option<f32>, b: Option<f32>, threshold: f32) -> bool {
    matches!((a,b), (Some(x),Some(y)) if x > threshold && y <= threshold)
}

pub fn transition(a: Sample, b: Sample) -> Option<Cue> {
    if matches!((a.health, b.health), (Some(x), Some(y)) if x - y >= 0.05 && y > 0.0) {
        Some(Cue(BOTH, 130))
    } else if matches!((a.wanted, b.wanted), (Some(x), Some(y)) if y > x) {
        Some(Cue(BOTH, 110))
    } else if !a.in_vehicle && b.in_vehicle {
        Some(Cue(RIGHT, 150))
    } else if b.in_vehicle && crossed(a.fuel, b.fuel, 0.15) {
        Some(Cue(LEFT, 110))
    } else if !a.detected && b.detected {
        Some(Cue(LEFT, 140))
    } else if crossed(a.stamina, b.stamina, 0.20)
        || matches!((a.suspicion,b.suspicion), (Some(x),Some(y)) if x < 0.5 && y >= 0.5)
    {
        Some(Cue(LEFT, 90))
    } else if matches!((a.clip_leds,b.clip_leds), (Some(x), Some(y)) if x > y) {
        Some(Cue(RIGHT, 90))
    } else {
        None
    }
}

#[derive(Default)]
pub struct Detector {
    previous: Option<(Sample, u64)>,
    next: u64,
}

impl Detector {
    pub fn sample(&mut self, sample: Option<Sample>, now: u64) -> Option<Cue> {
        let old = self.previous.take();
        let s = sample?;
        self.previous = Some((s, now));
        let (last, then) = old?;
        if now.saturating_sub(then) > 250 || now < self.next {
            return None;
        }
        let cue = transition(last, s)?;
        self.next = now.saturating_add(3000);
        Some(cue)
    }
}

// Feedback 0x21, zones 6..9, strength 1 (encoded as zero). Off 0x05.
// See Nielk1's DualSense trigger effect factories, Feedback and Off.
pub fn report(bt: bool, length: usize, sides: u8, on: bool) -> Vec<u8> {
    let mut r = state_report(bt, length, Audio::Untouched, Default::default());
    let at = if bt { 3 } else { 1 };
    r[at] = sides & BOTH;
    for (side, offset) in [(RIGHT, 10), (LEFT, 21)] {
        if sides & side != 0 {
            let i = at + offset;
            r[i..i + 3].copy_from_slice(if on { &[0x21, 0xc0, 3] } else { &[5, 0, 0] });
        }
    }
    if bt {
        let crc = crc32(&[&[0xa2], &r[..74]]);
        r[74..78].copy_from_slice(&crc.to_le_bytes());
    }
    r
}

#[derive(Default)]
pub struct Ownership {
    native: u8,
    pub ours: u8,
}
impl Ownership {
    pub const fn empty() -> Self {
        Self { native: 0, ours: 0 }
    }
    pub fn observe(&mut self, e: &[u8]) {
        for (side, offset) in [(RIGHT, 10), (LEFT, 21)] {
            if e[0] & side == 0 {
                continue;
            }
            self.ours &= !side;
            if e[offset] == 5 || e[offset..offset + 11].iter().all(|&b| b == 0) {
                self.native &= !side;
            } else {
                self.native |= side;
            }
        }
    }
    pub fn claim(&mut self, sides: u8) -> u8 {
        self.ours = sides & !self.native & BOTH;
        self.ours
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opt_in_only() {
        use crate::config::Config;
        assert!(!Config::parse("").scene_triggers);
        assert!(Config::parse("scene_triggers=1").scene_triggers);
        assert!(!Config::parse("scene_triggers=0").scene_triggers);
    }

    #[test]
    fn edges_only_with_cooldown_and_no_replay() {
        let mut d = Detector::default();
        let a = Sample::default();
        let b = Sample {
            in_vehicle: true,
            ..a
        };
        assert_eq!(d.sample(Some(a), 0), None);
        assert_eq!(d.sample(Some(b), 40), Some(Cue(RIGHT, 150)));
        for t in (80..3000).step_by(80) {
            assert_eq!(d.sample(Some(a), t), None);
            assert_eq!(d.sample(Some(b), t + 40), None);
        }
        assert_eq!(d.sample(Some(b), 3040), None);
        assert_eq!(d.sample(None, 3080), None);
        assert_eq!(d.sample(Some(b), 3120), None);
        assert_eq!(d.sample(Some(a), 3160), None);
        assert_eq!(d.sample(Some(b), 4000), None);
    }

    #[test]
    fn events_are_short_and_one_shot() {
        let a = Sample {
            health: Some(1.),
            stamina: Some(1.),
            fuel: Some(1.),
            in_vehicle: true,
            wanted: Some(0),
            clip_leds: Some(4),
            suspicion: Some(0.),
            ..Default::default()
        };
        for (b, expected) in [
            (
                Sample {
                    health: Some(0.8),
                    ..a
                },
                BOTH,
            ),
            (
                Sample {
                    stamina: Some(0.1),
                    ..a
                },
                LEFT,
            ),
            (
                Sample {
                    fuel: Some(0.1),
                    ..a
                },
                LEFT,
            ),
            (
                Sample {
                    wanted: Some(1),
                    ..a
                },
                BOTH,
            ),
            (
                Sample {
                    detected: true,
                    ..a
                },
                LEFT,
            ),
            (
                Sample {
                    suspicion: Some(0.7),
                    ..a
                },
                LEFT,
            ),
            (
                Sample {
                    clip_leds: Some(3),
                    ..a
                },
                RIGHT,
            ),
        ] {
            let Cue(side, ms) = transition(a, b).unwrap();
            assert_eq!(side, expected);
            assert!((90..=150).contains(&ms));
            assert_eq!(transition(b, b), None);
        }
    }

    #[test]
    fn native_takeover_blocks_custom_release_on_that_side() {
        let mut o = Ownership::empty();
        assert_eq!(o.claim(BOTH), BOTH);
        let mut r = report(false, 48, RIGHT, true);
        o.observe(&r[1..]);
        assert_eq!(o.ours, LEFT);
        assert_eq!(o.claim(RIGHT), 0);
        r[11] = 0x25;
        o.observe(&r[1..]);
        assert_eq!(o.claim(BOTH), LEFT);
        o.observe(&report(false, 48, RIGHT, false)[1..]);
        assert_eq!(o.claim(BOTH), BOTH);
    }

    #[test]
    fn only_selected_trigger_bytes_and_crc_change() {
        for (bt, at, len) in [(false, 1, 48), (true, 3, 78), (true, 3, 547)] {
            for sides in [RIGHT, LEFT, BOTH] {
                for on in [true, false] {
                    let r = report(bt, len, sides, on);
                    let mut expected = [0u8; 47];
                    expected[0] = sides;
                    for (side, i) in [(RIGHT, 10), (LEFT, 21)] {
                        if sides & side != 0 {
                            expected[i..i + 3].copy_from_slice(if on {
                                &[33, 192, 3]
                            } else {
                                &[5, 0, 0]
                            });
                        }
                    }
                    assert_eq!(&r[at..at + 47], &expected);
                    if bt {
                        assert_eq!(&r[74..78], &crc32(&[&[0xa2], &r[..74]]).to_le_bytes());
                    }
                }
            }
        }
    }
}
