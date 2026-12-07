use crate::ui::*;
use rand::Rng;
use slint::{Timer, TimerMode, VecModel};
use std::rc::Rc;
use std::time::Instant;

struct SnowflakeModel {
    x: f32,
    y: f32,
    x_velocity: f32,
    y_velocity: f32,
    size: f32,
}

impl From<&mut SnowflakeModel> for Snowflake {
    fn from(val: &mut SnowflakeModel) -> Snowflake {
        Snowflake {
            x: val.x.into(),
            y: val.y.into(),
            size: val.size.into(),
        }
    }
}

pub fn setup_snow(main_window: &MainWindow) -> Timer {
    let snow_timer = Timer::default();
    let mut rng = rand::thread_rng();

    let snow_handle = main_window.as_weak();
    let width = 1080.0_f32;
    let height = 1920.0_f32;

    let mut flurry = vec![];
    for _ in 0..100 {
        // Make 1/3 small, 1/3 medium and 1/3 large snowflakes, to achieve some sort of parallax.
        // Velocities are in pixels per second, so speed is independent of the actual tick rate.
        let (size, y_velocity) = match rng.gen_range(0..3) {
            0 => (2.0, rng.gen_range(60.0..100.0)),
            1 => (5.0, rng.gen_range(100.0..160.0)),
            _ => (8.0, rng.gen_range(160.0..240.0)),
        };

        let snowflake = SnowflakeModel {
            x: rng.gen_range(0.0..width),
            y: rng.gen_range(0.0..height),
            x_velocity: rng.gen_range(-30.0..30.0),
            y_velocity,
            size,
        };
        flurry.push(snowflake);
    }

    let mut last_tick = Instant::now();

    snow_timer.start(
        TimerMode::Repeated,
        std::time::Duration::from_millis(16),
        move || {
            let now = Instant::now();
            // Clamp so a stall (e.g. heavy redraw) doesn't make flakes teleport.
            let dt = now.duration_since(last_tick).as_secs_f32().min(0.1);
            last_tick = now;

            let snowflakes: VecModel<Snowflake> = VecModel::default();
            for flake in &mut flurry {
                flake.x += flake.x_velocity * dt;
                flake.y += flake.y_velocity * dt;

                // bounce snowflake if out of bounds
                if flake.x < -15.0 {
                    flake.x = -15.0;
                    flake.x_velocity = -flake.x_velocity;
                } else if flake.x > width {
                    flake.x = width;
                    flake.x_velocity = -flake.x_velocity;
                }

                // move flake to top when exiting bottom
                if flake.y > height {
                    flake.y = -flake.size;
                }
                snowflakes.push(flake.into());
            }
            snow_handle
                .unwrap()
                .set_snowflakes(Rc::new(snowflakes).into());
        },
    );

    snow_timer
}
