//! Proves capture works with no GUI: a text RMS level meter.
//! Run with `cargo run --example level`.
use std::time::{Duration, Instant};
use vibing::audio::AudioInputBuffer;

const FPS: u32 = 60; // meter updates per second

fn main() {
    // peek the device sample rate, then size the window to one frame of audio
    let sample_rate = AudioInputBuffer::new(1)
        .expect("failed to open audio input")
        .sample_rate();
    let window = (sample_rate / FPS) as usize;

    let mut audio = AudioInputBuffer::new(window).expect("failed to open audio input");
    println!("sample rate: {sample_rate} Hz, window: {window} samples");

    let frame = Duration::from_secs_f32(1.0 / FPS as f32);
    loop {
        let start = Instant::now();

        let samples = audio.get_latest_samples();
        let rms = (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt();
        let bar_width = (rms * 200.0) as usize;
        println!("{:5.3} |{}", rms, "#".repeat(bar_width.min(60)));

        // sleep only the remainder of the frame budget -> ~FPS on average
        if let Some(rem) = frame.checked_sub(start.elapsed()) {
            std::thread::sleep(rem);
        }
    }
}
