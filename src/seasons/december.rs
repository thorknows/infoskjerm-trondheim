use crate::ui::*;
use rand::Rng;
use slint::VecModel;
use std::rc::Rc;

const WIDTH: f32 = 1080.0;
const HEIGHT: f32 = 1960.0;

/// Generates the particles once; the motion itself is animated in `seasons.slint`.
pub fn setup_snow(main_window: &MainWindow) {
    let mut rng = rand::thread_rng();

    let flurry: VecModel<Snowflake> = VecModel::default();
    for _ in 0..120 {
        // 1/3 small, 1/3 medium and 1/3 large flakes; bigger (closer) flakes fall faster,
        // which gives some sense of parallax. Speeds are in px/s.
        let (size, speed) = match rng.gen_range(0..3) {
            0 => (3.0, rng.gen_range(110.0..170.0)),
            1 => (5.0, rng.gen_range(180.0..260.0)),
            _ => (8.0, rng.gen_range(270.0..380.0)),
        };

        flurry.push(Snowflake {
            x: rng.gen_range(0.0..WIDTH),
            y: rng.gen_range(0.0..HEIGHT),
            size,
            speed,
            sway: rng.gen_range(10.0..35.0),
            period: rng.gen_range(2.5..6.0),
            phase: rng.gen_range(0.0..360.0),
        });
    }

    main_window.set_snowflakes(Rc::new(flurry).into());
}
