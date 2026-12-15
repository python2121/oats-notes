//! Does a second system-audio tap in the same process hear anything? Opens the tap, drops it,
//! opens it again, and counts chunks with signal in each phase while the caller plays a sound
//! (`afplay /System/Library/Sounds/Glass.aiff` a few times during each phase).
use std::sync::mpsc;
use std::time::{Duration, Instant};

use oats_audio::SystemCapture;
use oats_core::AudioSourceKind;

fn count(rx: &mpsc::Receiver<oats_core::AudioChunk>, secs: u64) -> (usize, usize) {
    let end = Instant::now() + Duration::from_secs(secs);
    let (mut chunks, mut signal) = (0, 0);
    while Instant::now() < end {
        if let Ok(c) = rx.recv_timeout(Duration::from_millis(100))
            && c.source == AudioSourceKind::System
        {
            chunks += 1;
            if c.samples.iter().any(|s| *s != 0.0) {
                signal += 1;
            }
        }
    }
    (chunks, signal)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() == Some("watchdog") {
        return watchdog_path();
    }
    let (tx, rx) = mpsc::channel();
    let phases: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);
    for phase in 1..=phases {
        let cap = SystemCapture::start(tx.clone())?;
        println!("phase {phase}: tap open; play a sound now");
        let (chunks, signal) = count(&rx, 8);
        println!("phase {phase}: {chunks} chunks, {signal} with signal");
        drop(cap);
        let gap: u64 = std::env::args()
            .nth(2)
            .and_then(|s| s.parse().ok())
            .unwrap_or(500);
        std::thread::sleep(Duration::from_millis(gap));
    }
    Ok(())
}

/// `tap_rebuild watchdog`: the app's exact path — one capture whose silence watchdog rebuilds
/// the tap (playing = always true), then sounds are played and counted.
#[allow(dead_code)]
pub fn watchdog_path() -> Result<(), Box<dyn std::error::Error>> {
    let (tx, rx) = mpsc::channel();
    // the app also has the microphone open
    let _mic = oats_audio::Capture::start_mic(tx.clone(), &oats_audio::InputPolicy::default())?;
    let _cap = SystemCapture::start_watched(tx, |o| println!("output: {}", o.name), || true)?;
    println!("tap open; stay silent for 25 s (the watchdog rebuilds at ~22 s)");
    let (chunks, signal) = count(&rx, 25);
    println!("before: {chunks} chunks, {signal} with signal");
    println!("play sounds now");
    let (chunks, signal) = count(&rx, 8);
    println!("after the rebuild: {chunks} chunks, {signal} with signal");
    Ok(())
}
