use std::f32::consts::PI;

use macroquad::prelude::*;
use macroquad::rand::gen_range;
use macroquad_viewplane_camera::ViewplaneCamera;

const WIDTH: f32 = 1000.;
const HEIGHT: f32 = 1000.;
const NUM_NODES: usize = 6000;
const OFFSET: f32 = 100.;
const SPEED: f32 = 10.;
const CYCLE: f32 = 1000.;
const NODE_RENDER_FACTOR: f32 = 20.0;
const PERP_FACTOR: f32 = 0.001;

#[derive(Debug)]
struct Node {
    pos: Vec2,
    vel: Vec2,
    size: f32,
    speed_mod: f32,
}

impl Node {
    fn new(pos: Vec2, size: f32) -> Node {
        Node {
            pos,
            size,
            speed_mod: 1.0,
            vel: Vec2::ZERO,
        }
    }
}

#[macroquad::main("BasicShapes")]
async fn main() {
    // spawn in a circle
    let center = Vec2::new(WIDTH / 2., HEIGHT / 2.);
    let mut nodes = Vec::new();
    for i in 0..NUM_NODES {
        let angle = (i as f32 / (NUM_NODES as f32)) * PI * 2.;
        let mut new_node = Node::new(
            Vec2::new(
                center.x + (angle.sin() * OFFSET),
                center.y + (angle.cos() * OFFSET),
            ),
            10.0,
        );
        new_node.vel = Vec2::new(gen_range(-1.0, 1.0) * SPEED, gen_range(-1.0, 1.0) * SPEED);
        nodes.push(new_node);
    }

    let mut vp_cam = ViewplaneCamera::new(WIDTH, HEIGHT);

    loop {
        clear_background(BLACK);
        // draw_rectangle_lines(0., 0., WIDTH, HEIGHT, 1.0, WHITE);

        vp_cam.set_viewport(0, 0, screen_width() as i32, screen_height() as i32);

        // handle scroll wheel zoom + mouse drag panning
        vp_cam.handle_inputs();

        // apply camera (sets macroquad camera internally)
        vp_cam.apply();

        // let mut collisions: Array2<bool> = Array2::from_elem((NUM_NODES, NUM_NODES), false); // TODO: Assumes consistent num
        //
        // for node_idx in 0..NUM_NODES {
        //     for node_other_idx in 0..NUM_NODES {
        //         let diff = (nodes[node_idx].pos - nodes[node_other_idx].pos).length();
        //     }
        // }

        let center = Vec2::new(WIDTH / 2., HEIGHT / 2.);
        for node in nodes.iter_mut() {
            let max_dist = f32::min(WIDTH, HEIGHT) / 2.;
            let center_dist = (node.pos - center).length();
            node.speed_mod = 1. - (center_dist / max_dist);

            node.vel += PERP_FACTOR * node.vel.perp();

            node.pos += node.vel * node.speed_mod;

            if (0.0 > node.pos.x) || node.pos.x > WIDTH {
                node.vel.x *= -1.;
            }
            if (0.0 > node.pos.y) || node.pos.y > HEIGHT {
                node.vel.y *= -1.;
            }

            node.size = node.speed_mod * NODE_RENDER_FACTOR;

            let target = ((node.pos.x / 50.0).cos() * 0.5) + 0.5;
            let d = 1. - (target - (node.pos.y) / HEIGHT).abs();

            let target2 = ((node.pos.x / 100.0).sin() * 0.5) + 0.5;
            let d2 = 1. - (target2 - (node.pos.y) / HEIGHT).abs();

            let color = Color::new(
                (node.pos.x % CYCLE) / CYCLE, // red
                // 0.0, // (node.pos.y % CYCLE) / CYCLE, // green
                d2,
                d, // (node.pos.x / 100.0).sin(),
                1.0 - node.speed_mod,
            );

            draw_circle(node.pos.x, node.pos.y, node.size, color);
        }

        let mut removed_nodes = 0;
        let mut node_idx = 0;
        // for node_idx in 0..nodes.len() {
        while node_idx < nodes.len() {
            if nodes[node_idx].speed_mod < 0.01 {
                nodes.remove(node_idx);
                removed_nodes += 1;
            }
            node_idx += 1;
        }

        for _i in 0..removed_nodes {
            let mut new_node = Node::new(Vec2::new(center.x, center.y), 10.0);
            new_node.vel = Vec2::new(gen_range(-1.0, 1.0) * SPEED, gen_range(-1.0, 1.0) * SPEED);
            nodes.push(new_node);
        }

        // for x in 0..(WIDTH as usize) {
        //     let x = x as f32;
        //     let target = ((x / 50.0).cos() * 0.5) + 0.5;
        //     draw_rectangle(x, target * HEIGHT, 1.0, 1.0, WHITE);
        // }

        // restore default camera for rendering in global screen space (e.g. UI)
        vp_cam.reset_camera();

        next_frame().await
    }
}
