use macroquad::prelude::*;

use physics_engine::{Ball, Vec2D, World};

#[macroquad::main("Ballero")]
async fn main() {
    let ball = Ball::new(Vec2D::new(10, 10), Vec2D::new(0, 0), 1.into(), 1.into()).unwrap();
    let mut world = World { balls: vec![ball] };

    // Algorithm
    //
    // prev_time = time.time()
    // acc = 0
    //
    // while true:
    //   curr_time = time.time()
    //   dt = curr_time - prev_time
    //   prev_time = curr_time()
    //   acc += dt
    //
    //   while dt >= TICK_SEC_F32:
    //     advance_simulation_one_tick()
    //     acc -= TICK_SEC_F32
    //
    //   render()

    loop {
        clear_background(BLACK);

        next_frame().await
    }
}
