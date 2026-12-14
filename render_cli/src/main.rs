use macroquad::prelude::*;

use physics_engine::{Ball, Vec2D, World};

#[macroquad::main("Ballero")]
async fn main() {
    let mut world = World {
        balls: vec![
            Ball::new(Vec2D::new(10, 2), Vec2D::new(1, -5), 1.into(), 1.into()).unwrap(),
            Ball::new(Vec2D::new(20, 2), Vec2D::new(2, 0), 1.into(), 1.into()).unwrap(),
            Ball::new(Vec2D::new(30, 2), Vec2D::new(3, 0), 1.into(), 1.into()).unwrap(),
        ],
    };

    let mut acc: f32 = 0.0;

    loop {
        let dt = get_frame_time().min(0.25);
        acc += dt;

        while acc >= World::TICK_SECS_F32 {
            acc -= World::TICK_SECS_F32;
            world.advance_one_tick();
        }
        render(&world);
        next_frame().await
    }
}

fn render(world: &World) {
    const PIXELS_PER_METER: f32 = 20.0;

    clear_background(BLACK);

    for ball in &world.balls {
        let x = ball.position.x.to_num::<f32>() * PIXELS_PER_METER;
        let y = ball.position.y.to_num::<f32>() * PIXELS_PER_METER;
        let r = ball.radius.to_num::<f32>() * PIXELS_PER_METER;
        draw_circle(x, y, r, GREEN);
    }
}
