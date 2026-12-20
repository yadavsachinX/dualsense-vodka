//! No queue of stale events. One worker releases its own effects independently of the script.
use crate::{
    cues::{self, Cue, Ownership},
    pad::{self, Pad},
};
use std::sync::{
    Arc, Mutex, OnceLock,
    mpsc::{SyncSender, sync_channel},
};
use std::time::Duration;

static TX: OnceLock<SyncSender<Cue>> = OnceLock::new();
static OWNER: [Mutex<Ownership>; 2] = [const { Mutex::new(Ownership::empty()) }; 2];

pub fn observe(bt: bool, e: &[u8]) {
    if TX.get().is_some() && e[0] & cues::BOTH != 0 {
        OWNER[bt as usize]
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .observe(e);
    }
}

pub fn submit(cue: Cue) {
    if let Some(tx) = TX.get() {
        let _ = tx.try_send(cue);
    }
}

fn send(pad: &Pad, mask: u8, on: bool) -> bool {
    pad.send(&cues::report(pad.bluetooth, pad.length, mask, on))
}

fn pulse(pad: Arc<Pad>, Cue(sides, ms): Cue) -> bool {
    let owner = &OWNER[pad.bluetooth as usize];
    let ok = {
        let mut state = owner.lock().unwrap_or_else(|e| e.into_inner());
        let mask = state.claim(sides);
        if mask == 0 {
            return true;
        }
        send(&pad, mask, true)
    };
    if ok {
        std::thread::sleep(Duration::from_millis(ms.min(150)));
    }
    for _ in 0..3 {
        {
            let mut state = owner.lock().unwrap_or_else(|e| e.into_inner());
            if state.ours == 0 {
                return ok;
            }
            if send(&pad, state.ours, false) {
                state.ours = 0;
                return ok;
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

pub fn start() {
    let (tx, rx) = sync_channel(0);
    if TX.set(tx).is_err() {
        return;
    }
    std::thread::spawn(move || {
        while let Ok(cue) = rx.recv() {
            if let Some(pad) = pad::single()
                && !pulse(pad, cue)
            {
                crate::log!(
                    "trigger cues disabled after a write failure; check controller connection"
                );
                break;
            }
        }
    });
}

pub fn shutdown(pad: &Pad) {
    if let Ok(mut state) = OWNER[pad.bluetooth as usize].try_lock()
        && state.ours != 0
        && send(pad, state.ours, false)
    {
        state.ours = 0;
    }
}
