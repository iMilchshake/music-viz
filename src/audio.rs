use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat};
use ringbuf::traits::{Consumer, Producer, Split};
use ringbuf::{HeapCons, HeapProd, HeapRb};

/// Running buffer capture of the default audio input device
pub struct AudioInputBuffer {
    _stream: cpal::Stream, // held so capture keeps running
    buffer_consumer: HeapCons<f32>,
    window: Vec<f32>,
    sample_rate: u32,
}

const RING_BUFFER_FACTOR: usize = 10;
const WINDOW_UPDATE_CHUNK_SIZE: usize = 1024;

impl AudioInputBuffer {
    pub fn new(window: usize) -> Result<Self, Box<dyn std::error::Error>> {
        // initialize cpal default audio device
        let device = cpal::default_host()
            .default_input_device()
            .ok_or("no default input device")?;
        let supported_config = device.default_input_config()?;
        let sample_rate = supported_config.sample_rate().0;
        let channels = supported_config.channels() as usize;
        let stream_config = supported_config.config();

        // define ring buffer with multiple of window size to _prevent_ overflows
        // seperate producer (audio callback) and consumer (user code)
        // these two can be held on seperate threads without blocking for real time audio analysiss
        let (prod, cons) = HeapRb::<f32>::new(window * RING_BUFFER_FACTOR).split();

        //
        let err = |e| eprintln!("audio stream error: {e}");
        let stream = match supported_config.sample_format() {
            SampleFormat::F32 => build_stream::<f32>(&device, &stream_config, channels, prod, err),
            SampleFormat::I16 => build_stream::<i16>(&device, &stream_config, channels, prod, err),
            SampleFormat::U16 => build_stream::<u16>(&device, &stream_config, channels, prod, err),
            f => return Err(format!("unsupported sample format: {f:?}").into()),
        }?;
        stream.play()?;

        Ok(Self {
            _stream: stream,
            buffer_consumer: cons,
            window: vec![0.0; window],
            sample_rate,
        })
    }

    /// Get (only) the most recent window of audio samples. older audio is discarded so latency stays low.
    pub fn get_latest_samples(&mut self) -> &[f32] {
        let window_length = self.window.len();
        let mut chunk = [0.0f32; WINDOW_UPDATE_CHUNK_SIZE];

        let mut drained = 0;

        // we update our window by popping chunks from the ring buffer, until we have enough samples
        loop {
            // read samples from ring buffer (up to chunk size many samples)
            let n_samples = self.buffer_consumer.pop_slice(&mut chunk);
            drained += n_samples;

            // no more samples in ring buffer -> done reading
            if n_samples == 0 {
                break;
            }

            // if more samples than required have been read -> use most up to date ones
            if n_samples >= window_length {
                self.window
                    .copy_from_slice(&chunk[n_samples - window_length..n_samples]);
            } else {
                // drop the n oldest samples, shift the rest to the front
                self.window.copy_within(n_samples.., 0);
                // append the new samples to the end
                self.window[window_length - n_samples..].copy_from_slice(&chunk[..n_samples]);
            }
        }
        eprintln!("drained {drained}");
        return &self.window;
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

/// Build audio stream util (for dynamic sample type `T`). Reduces all channels to mono channel `f32` stream.
fn build_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    channels: usize,
    mut prod: HeapProd<f32>,
    err: impl FnMut(cpal::StreamError) + Send + 'static,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    // we allow all sample types that can be casted to f32
    T: Sample + cpal::SizedSample,
    f32: FromSample<T>,
{
    device.build_input_stream(
        config,
        // define callback for audio stream
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            // each frame consists of all channels for one timestep (e.g. for stereo audio -> [L, R])
            // we reduce each frame to a mono channel with f32 encoding (averaging all channels)
            for frame in data.chunks(channels) {
                let mut sum: f32 = 0.0;
                for &s in frame {
                    sum += f32::from_sample(s);
                }

                // try to add value to ring buffer. This shouldnt fail, except when consumer hangs.
                let _ = prod.try_push(sum / channels as f32);
            }
        },
        err,
        None,
    )
}
