//! Text RMS level meter. Run with `cargo run --example level`.
use std::time::Duration;
use vibing::audio::AudioInputBuffer;

const WINDOW: usize = 1024;

fn main() {
    let mut audio = AudioInputBuffer::new(WINDOW).expect("failed to open audio input");
    println!("sample rate: {} Hz", audio.sample_rate());

    loop {
        // only recompute when a fresh window has actually accumulated -> no duplicate prints
        if audio.buffer_size() < WINDOW {
            std::thread::sleep(Duration::from_millis(2));
            continue;
        }
        let samples = audio.get_latest_samples();
        let rms = (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt();
        let width = (rms * 200.0) as usize;
        println!("{:5.3} |{}", rms, "#".repeat(width.min(60)));
    }
}
