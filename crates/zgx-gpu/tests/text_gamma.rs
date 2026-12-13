#![cfg(not(target_os = "macos"))]
use zgx::scene::*;
use zgx_gpu::{GpuRenderer, LcdOrder, set_text_gamma, text::FontData};

const GEIST: &[u8] = include_bytes!("fonts/GeistVariable-subset.ttf");
const W: f32 = 200.;
const H: f32 = 30.;

fn ink_against_ground(
    gamma: Option<f32>,
    lcd: Option<LcdOrder>,
    color: Color,
    ground: Color,
) -> i64 {
    set_text_gamma(gamma);
    let mut gpu = GpuRenderer::new(W as u32, H as u32).expect("a GPU adapter");
    gpu.set_lcd_text(lcd);
    FontData::new(GEIST.to_vec())
        .unwrap()
        .install(&mut gpu.text_system().borrow_mut());
    let mut scene = Scene::new(W, H);
    gpu.install_text(&mut scene);
    let node = scene.append(
        scene.root(),
        NodeKind::Text {
            text: "minimum illicit".into(),
            font_size: 16.,
            color,
        },
        Style {
            width: Some(W),
            height: Some(H),
            ..Default::default()
        },
    );
    scene.set_font(
        node,
        zgx::text_layout::FontStyle {
            family: "Geist".into(),
            ..Default::default()
        },
    );
    gpu.set_background(ground);
    let damage = scene.flush().damage;
    gpu.render(&scene, &damage).unwrap();
    let ground = [ground.0, ground.1, ground.2];
    gpu.readback()
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| (0..3).map(move |c| (i64::from(p[c]) - i64::from(ground[c])).abs()))
        .sum()
}

#[test]
fn light_text_follows_the_gamma_and_dark_text_keeps_its_weight() {
    let light = Color(0xf2, 0xf2, 0xf2, 255);
    let dark = Color(0x0d, 0x0d, 0x0d, 255);
    let black = Color(0x14, 0x14, 0x14, 255);
    let white = Color(0xff, 0xff, 0xff, 255);
    for lcd in [None, Some(LcdOrder::Rgb)] {
        let own = ink_against_ground(None, lcd, light, black);
        let low = ink_against_ground(Some(1.0), lcd, light, black);
        let high = ink_against_ground(Some(2.2), lcd, light, black);
        assert!(low < own && own < high, "{lcd:?}: {low} {own} {high}");
        assert_eq!(
            ink_against_ground(Some(2.2), lcd, dark, white),
            ink_against_ground(None, lcd, dark, white),
            "{lcd:?}"
        );
    }
    set_text_gamma(None);
}
