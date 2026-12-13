use std::sync::atomic::{AtomicU32, Ordering};
use zgx::scene::Color;

static GAMMA: AtomicU32 = AtomicU32::new(0);

/// Draw light text as Windows does at this ClearType gamma (1.0 to 2.2, the
/// ClearType Tuner's), or with zgx's own curve (`None`). For every window:
/// each draws all its text again on its next frame (`GpuRenderer::render`).
pub fn set_text_gamma(gamma: Option<f32>) {
    let gamma = gamma.filter(|g| g.is_finite() && *g > 0.).unwrap_or(0.);
    GAMMA.store(gamma.to_bits(), Ordering::Relaxed);
}

pub(crate) fn text_gamma() -> Option<f32> {
    Some(f32::from_bits(GAMMA.load(Ordering::Relaxed))).filter(|gamma| *gamma > 0.)
}

// DirectWrite's alpha correction for blending without gamma correction, by
// gamma 1.0 to 2.2 in tenths: `DWrite_GetGammaRatios` in Windows Terminal's
// src/renderer/atlas/dwrite_helpers.cpp (MIT, Copyright (c) Microsoft
// Corporation).
const GAMMA_INCORRECT_TARGET_RATIOS: [[f32; 4]; 13] = [
    [0.0000, 0.0000, 0.0000, 0.0000],
    [0.0166, -0.0807, 0.2227, -0.0751],
    [0.0350, -0.1760, 0.4325, -0.1370],
    [0.0543, -0.2821, 0.6302, -0.1876],
    [0.0739, -0.3963, 0.8167, -0.2287],
    [0.0933, -0.5161, 0.9926, -0.2616],
    [0.1121, -0.6395, 1.1588, -0.2877],
    [0.1300, -0.7649, 1.3159, -0.3080],
    [0.1469, -0.8911, 1.4644, -0.3234],
    [0.1627, -1.0170, 1.6051, -0.3347],
    [0.1773, -1.1420, 1.7385, -0.3426],
    [0.1908, -1.2652, 1.8650, -0.3476],
    [0.2031, -1.3864, 1.9851, -0.3501],
];

fn gamma_ratios(gamma: f32) -> [f32; 4] {
    let norm13 = (0x10000 as f64 / (255. * 255.) * 4.) as f32;
    let norm24 = (0x100 as f64 / 255. * 4.) as f32;
    let row = GAMMA_INCORRECT_TARGET_RATIOS[(gamma * 10. + 0.5).clamp(10., 22.) as usize - 10];
    [
        norm13 * row[0] / 4.,
        norm24 * row[1] / 4.,
        norm13 * row[2] / 4.,
        norm24 * row[3] / 4.,
    ]
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Firmness {
    cubic: f32,
    quadratic: f32,
}

pub(crate) fn firmness(text: Color, gamma: Option<f32>) -> Firmness {
    let [r, g, b] = [text.0, text.1, text.2].map(|c| f32::from(c) / 255.);
    let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let own = Firmness {
        cubic: 0.,
        quadratic: 0.67 * (luma * 2.).clamp(0., 1.),
    };
    let Some(gamma) = gamma else {
        return own;
    };
    let ratios = gamma_ratios(gamma);
    let intensity = 0.25 * r + 0.5 * g + 0.25 * b;
    let system = Firmness {
        cubic: ratios[0] * intensity + ratios[1],
        quadratic: ratios[2] * intensity + ratios[3],
    };
    let dark = (4. * (0.75 - (0.30 * r + 0.59 * g + 0.11 * b))).clamp(0., 1.);
    Firmness {
        cubic: system.cubic * (1. - dark) + own.cubic * dark,
        quadratic: system.quadratic * (1. - dark) + own.quadratic * dark,
    }
}

pub(crate) fn firm(a: f32, k: Firmness) -> f32 {
    a + a * (1. - a) * (k.cubic * a + k.quadratic)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIGHT: Color = Color(0xf2, 0xf2, 0xf2, 255);
    const DARK: Color = Color(0x0d, 0x0d, 0x0d, 255);

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 5e-4
    }

    #[test]
    fn gamma_ratios_are_windows_terminals() {
        let default = gamma_ratios(1.8);
        for (got, want) in default
            .iter()
            .zip([0.1480544, -0.8945946, 1.475908, -0.3246683])
        {
            assert!(near(*got, want), "{default:?}");
        }
        assert_eq!(gamma_ratios(0.5), gamma_ratios(1.0));
        assert_eq!(gamma_ratios(3.0), gamma_ratios(2.2));
    }

    #[test]
    fn light_text_follows_the_system_gamma() {
        let at = |gamma, a| firm(a, firmness(LIGHT, Some(gamma)));
        assert!(near(at(2.2, 0.5), 0.7371), "{}", at(2.2, 0.5));
        assert!(near(at(2.2, 0.25), 0.4840), "{}", at(2.2, 0.25));
        assert!(near(at(1.8, 0.5), 0.6747), "{}", at(1.8, 0.5));
        assert!(near(at(1.0, 0.5), 0.5), "{}", at(1.0, 0.5));
        assert!(
            near(firm(0.5, firmness(LIGHT, None)), 0.6675),
            "zgx's own: {}",
            firm(0.5, firmness(LIGHT, None))
        );
    }

    #[test]
    fn dark_text_keeps_zgxs_curve_at_any_gamma() {
        for a in [0.25, 0.5, 0.75] {
            let own = firm(a, firmness(DARK, None));
            for gamma in [1.0, 1.8, 2.2] {
                assert_eq!(firm(a, firmness(DARK, Some(gamma))), own);
            }
        }
    }
}
