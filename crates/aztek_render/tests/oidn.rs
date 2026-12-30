//! Open Image Denoise through `denoise::best`. The library is only there when the build fetched it
//! (`tools/oidn/fetch-oidn.sh`, or `AZTEK_OIDN` pointing at it): without it the library's own test is skipped and the
//! fallback is checked instead.

use aztek_render::denoise;
use aztek_render::oidn::{self, Device};
use glam::Vec4;

/// A flat grey with noise of a fixed pattern, the alpha 0.5, and a flat albedo and normal.
fn noisy(w: u32, h: u32) -> (Vec<Vec4>, Vec<Vec4>, Vec<Vec4>) {
    let mut seed = 12345u32;
    let mut rnd = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32
    };
    let n = (w * h) as usize;
    let color = (0..n).map(|_| Vec4::new(0.5 + (rnd() - 0.5) * 0.6, 0.5 + (rnd() - 0.5) * 0.6, 0.5 + (rnd() - 0.5) * 0.6, 0.5)).collect();
    (color, vec![Vec4::new(0.8, 0.8, 0.8, 1.0); n], vec![Vec4::new(0.0, 0.0, 1.0, 0.0); n])
}

fn spread(px: &[Vec4]) -> f32 {
    let mean = px.iter().map(|p| p.x).sum::<f32>() / px.len() as f32;
    (px.iter().map(|p| (p.x - mean).powi(2)).sum::<f32>() / px.len() as f32).sqrt()
}

#[test]
fn the_denoiser_smooths_noise_and_keeps_alpha_with_or_without_the_library() {
    let (w, h) = (64, 48);
    let (c, a, n) = noisy(w, h);
    let out = denoise::best(w, h, &c, Some(&a), Some(&n), Device::Auto);
    assert_eq!(out.len(), c.len());
    assert!(out.iter().all(|p| (p.w - 0.5).abs() < 1e-5), "alpha kept");
    assert!(spread(&out) < spread(&c), "{} from {}", spread(&out), spread(&c));
    let mean = out.iter().map(|p| p.x).sum::<f32>() / out.len() as f32;
    assert!((mean - 0.5).abs() < 0.05, "{mean}");
}

#[test]
fn open_image_denoise_runs_on_the_cpu_when_the_build_has_it() {
    if !oidn::available() {
        eprintln!("Open Image Denoise is not here: skipped");
        assert!(oidn::denoise(4, 4, &[Vec4::ONE; 16], None, None, Device::Cpu).is_err());
        return;
    }
    let (w, h) = (64, 48);
    let (c, a, n) = noisy(w, h);
    for (albedo, normal) in [(None, None), (Some(&a[..]), None), (Some(&a[..]), Some(&n[..]))] {
        let out = oidn::denoise(w, h, &c, albedo, normal, Device::Cpu).expect("denoised");
        assert!(out.iter().all(|p| p.w == 0.5 && p.is_finite()));
        assert!(spread(&out) < spread(&c) * 0.5, "{} from {}", spread(&out), spread(&c));
    }
    // A bad value in the input is not passed on.
    let mut c2 = c.clone();
    c2[100] = Vec4::new(f32::NAN, f32::INFINITY, 0.5, 0.5);
    let out = oidn::denoise(w, h, &c2, None, None, Device::Cpu).expect("denoised");
    assert!(out.iter().all(|p| p.is_finite()));
}
