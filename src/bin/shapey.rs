use macroquad::{color, prelude::*};
use macroquad_viewplane_camera::ViewplaneCamera;
use vibing::audio::AudioInputBuffer;

const AUDIO_WINDOW: usize = 1024;
const WIDTH: f32 = 1000.;
const HEIGHT: f32 = 1000.;
const N_SHAPES: usize = 7;
const SHAPE_BOOST: f32 = 2.5;
const SHAPE_ADJ_BOOST: f32 = 0.25;
const SHAPE_DECAY: f32 = 0.90;

// rotation
const SHAPE_BASE_ROT: f32 = 15.0; //+baseline
const SHAPE_ROT_FACTOR: f32 = 1.5; //*idx
const SHAPE_ACTIVE_ROT_FACTOR: f32 = 1.25; //factor just for active

#[macroquad::main("BasicShapes")]
async fn main() {
    let mut audio = AudioInputBuffer::new(AUDIO_WINDOW).expect("failed to open audio input");
    let mut vp_cam = ViewplaneCamera::new(WIDTH, HEIGHT);
    let mut max_rms: f32 = 0.1;
    let center = Vec2::new(WIDTH / 2., HEIGHT / 2.);

    let mut shape_intensity = [0.0f32; N_SHAPES];
    let mut shape_rotation = [0.0f32; N_SHAPES];

    loop {
        let samples = audio.get_latest_samples();
        let rms = (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt();

        if rms > max_rms {
            max_rms = rms;
        } else {
            max_rms *= 0.99999; // slow decay in case new tracks are less loud
            dbg!(max_rms);
        }
        let width = (rms * 200.0) as usize;
        println!("{:5.3} |{}", rms, "#".repeat(width.min(60)));
        clear_background(BLACK);
        vp_cam.set_viewport(0, 0, screen_width() as i32, screen_height() as i32);
        vp_cam.handle_inputs();
        vp_cam.apply();
        // ==

        let rms_factor = rms / max_rms;
        let active_shape_idx = f32::round_ties_even(rms_factor * ((N_SHAPES - 1) as f32)) as usize;

        if active_shape_idx > 0 {
            shape_intensity[active_shape_idx - 1] += SHAPE_ADJ_BOOST;
        }
        if active_shape_idx < N_SHAPES - 1 {
            shape_intensity[active_shape_idx + 1] += SHAPE_ADJ_BOOST;
        }
        shape_intensity[active_shape_idx] += SHAPE_BOOST;

        for shape_idx in 0..N_SHAPES {
            let shape_factor = shape_idx as f32 / (N_SHAPES - 1) as f32; // 0 - 1
            shape_intensity[shape_idx] *= SHAPE_DECAY;
            if shape_idx == active_shape_idx {
                shape_rotation[shape_idx] +=
                    (shape_factor * SHAPE_ROT_FACTOR) + (rms_factor * SHAPE_BASE_ROT);
            } else {
                shape_rotation[shape_idx] +=
                    (shape_factor * SHAPE_ROT_FACTOR * SHAPE_ACTIVE_ROT_FACTOR)
                        + (rms_factor * SHAPE_BASE_ROT);
            }

            let color = color::hsl_to_rgb(0.5 + shape_factor * 0.5, 0.9, 0.5);

            let sides = (N_SHAPES - shape_idx) as u8 + 1;
            let radius = shape_idx as f32 * 10. * shape_intensity[shape_idx];
            let rotation = shape_rotation[shape_idx];

            draw_poly(
                center.x,
                center.y,
                sides,
                radius,
                rotation,
                color.with_alpha(0.4),
            );

            draw_poly_lines(center.x, center.y, sides, radius, rotation, 1.0, color);
        }

        // ==
        vp_cam.reset_camera();
        next_frame().await
    }
}
