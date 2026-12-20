//! Exercise the real report and cue code with a simulated HID device.
#[path = "../../src/synth.rs"]
pub mod synth;
#[path = "../../src/band.rs"]
pub mod band;
#[path = "../../src/config.rs"]
pub mod config;
#[path = "../../src/cues.rs"]
pub mod cues;
#[path = "../../src/indicator.rs"]
pub mod indicator;
#[path = "../../src/lights.rs"]
pub mod lights;
#[path = "../../src/opus.rs"]
pub mod opus;
#[path = "../../src/output.rs"]
pub mod output;
#[path = "../../src/reports.rs"]
pub mod reports;
#[macro_export]
macro_rules! log {
    ($x:expr) => {
        eprintln!($x)
    };
}
#[path = "../../src/trigger.rs"]
pub mod trigger;
pub mod pad {
    use std::sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    };
    pub fn send_lights(_: crate::lights::Shown) {}
    pub struct Pad {
        pub bluetooth: bool,
        pub length: usize,
        pub writes: Mutex<Vec<Vec<u8>>>,
        pub fail: AtomicBool,
    }
    static PAD: OnceLock<Arc<Pad>> = OnceLock::new();
    pub fn single() -> Option<Arc<Pad>> {
        Some(
            PAD.get_or_init(|| {
                Arc::new(Pad {
                    bluetooth: false,
                    length: 48,
                    writes: Mutex::new(vec![]),
                    fail: AtomicBool::new(false),
                })
            })
            .clone(),
        )
    }
    impl Pad {
        pub fn send(&self, r: &[u8]) -> bool {
            self.writes.lock().unwrap().push(r.to_vec());
            !self.fail.load(Ordering::Relaxed)
        }
    }
}
#[test]
fn worker_handles_takeover_and_write_failures() {
    use cues::*;
    use std::{sync::atomic::Ordering, thread::sleep, time::Duration};
    let p = pad::single().unwrap();
    trigger::start();
    let wait = |n| {
        for _ in 0..200 {
            if p.writes.lock().unwrap().len() >= n {
                return;
            }
            sleep(Duration::from_millis(5));
        }
        panic!()
    };
    for _ in 0..50 {
        trigger::submit(Cue(BOTH, 150));
        sleep(Duration::from_millis(5));
        if !p.writes.lock().unwrap().is_empty() {
            break;
        }
    }
    wait(1);
    trigger::observe(false, &report(false, 48, RIGHT, true)[1..]);
    wait(2);
    assert_eq!(p.writes.lock().unwrap()[1], report(false, 48, LEFT, false));
    sleep(Duration::from_millis(20));
    p.fail.store(true, Ordering::Relaxed);
    trigger::submit(Cue(LEFT, 90));
    wait(6);
    sleep(Duration::from_millis(80));
    p.fail.store(false, Ordering::Relaxed);
    trigger::submit(Cue(LEFT, 90));
    sleep(Duration::from_millis(100));
    let w = p.writes.lock().unwrap();
    assert_eq!(w.len(), 6);
    assert!(w[3..].iter().all(|r| *r == report(false, 48, LEFT, false)));
}
