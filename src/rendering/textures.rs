//! Textures generated in code, so there is nothing to license or download.

use crate::core::math::{fbm, noise3, smoothstep};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::f32::consts::{PI, TAU};

/// RGBA image with a full mip chain, so detail never shimmers in the distance.
fn image(w: u32, h: u32, pixel: impl Fn(u32, u32) -> [f32; 4]) -> Image {
    let mut level: Vec<[f32; 4]> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| pixel(x, y))
        .collect();
    let to_bytes = |l: &[[f32; 4]]| -> Vec<u8> {
        l.iter()
            .flatten()
            .map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)
            .collect()
    };
    let base = to_bytes(&level);
    let mut data = base.clone();
    let (mut lw, mut lh, mut mips) = (w, h, 1);
    while lw > 1 && lh > 1 {
        let (nw, nh) = (lw / 2, lh / 2);
        level = (0..nh)
            .flat_map(|y| (0..nw).map(move |x| (x, y)))
            .map(|(x, y)| {
                let g = |i: u32, j: u32| level[((y * 2 + j) * lw + x * 2 + i) as usize];
                let (a, b, c, d) = (g(0, 0), g(1, 0), g(0, 1), g(1, 1));
                std::array::from_fn(|k| (a[k] + b[k] + c[k] + d[k]) * 0.25)
            })
            .collect();
        data.extend(to_bytes(&level));
        (lw, lh) = (nw, nh);
        mips += 1;
    }
    let mut img = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        base,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.data = Some(data);
    img.texture_descriptor.mip_level_count = mips;
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    img
}

/// Adds the mip chain that image files lack. Colours are averaged as light, not
/// as stored numbers, so that fine fur keeps its brightness.
pub fn add_mips(image: &mut Image) {
    let color = match image.texture_descriptor.format {
        TextureFormat::Rgba8UnormSrgb => true,
        TextureFormat::Rgba8Unorm => false,
        _ => return,
    };
    let (mut w, mut h) = (image.width() as usize, image.height() as usize);
    let Some(data) = image.data.as_mut() else {
        return;
    };
    if image.texture_descriptor.mip_level_count > 1 {
        return;
    }
    const FINE: usize = 4095;
    let decode: [f32; 256] = std::array::from_fn(|i| {
        let v = i as f32 / 255.0;
        if color { v.powf(2.2) } else { v }
    });
    let encode: Vec<u8> = (0..=FINE)
        .map(|i| {
            let v = i as f32 / FINE as f32;
            ((if color { v.powf(1.0 / 2.2) } else { v }) * 255.0).round() as u8
        })
        .collect();
    let (mut start, mut mips) = (0, 1);
    while w > 1 && h > 1 {
        let (nw, nh) = (w / 2, h / 2);
        let mut next = Vec::with_capacity(nw * nh * 4);
        for y in 0..nh {
            let upper = &data[start + y * 2 * w * 4..][..w * 4];
            let lower = &data[start + (y * 2 + 1) * w * 4..][..w * 4];
            for (a, b) in upper
                .as_chunks::<8>()
                .0
                .iter()
                .zip(lower.as_chunks::<8>().0)
            {
                for k in 0..4 {
                    let sum = [a[k], a[k + 4], b[k], b[k + 4]]
                        .map(|v| decode[v as usize])
                        .iter()
                        .sum::<f32>();
                    next.push(encode[(sum * 0.25 * FINE as f32 + 0.5) as usize]);
                }
            }
        }
        start = data.len();
        data.extend(next);
        (w, h) = (nw, nh);
        mips += 1;
    }
    image.texture_descriptor.mip_level_count = mips;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
}

/// Soft, seamless light-and-dark variation that is multiplied over colours.
pub fn grain() -> Image {
    const N: u32 = 256;
    image(N, N, |x, y| {
        // Walking on a torus makes the pattern repeat without a seam.
        let (a, b) = (x as f32 / N as f32 * TAU, y as f32 / N as f32 * TAU);
        let p = Vec3::new(
            a.cos() * 3.0 + b.sin() * 1.7,
            a.sin() * 3.0 - b.cos() * 1.3,
            b.cos() * 3.0 + b.sin() * 2.1,
        );
        let v = 0.80 + 0.13 * fbm(p * 1.6, 3) + 0.16 * fbm(p * 7.0, 3);
        [v, v, v, 1.0]
    })
}

/// How close a direction is to the curved seam of a tennis ball (0 = on it).
fn seam_distance(d: Vec3) -> f32 {
    // The seam is the curve where these two saddle shapes balance.
    let v = d.y * 0.9 + (d.x * d.x - d.z * d.z) * 0.95;
    v.abs()
}

fn felt(d: Vec3) -> Vec3 {
    let fuzz =
        0.80 + 0.32 * noise3(d * 60.0) * noise3(d * 23.0 + Vec3::ONE) + 0.1 * noise3(d * 9.0);
    let green = Vec3::new(0.83, 0.94, 0.16) * fuzz;
    green.lerp(
        Vec3::splat(0.97),
        1.0 - smoothstep(0.055, 0.085, seam_distance(d)),
    )
}

/// Yellow-green felt with the curved white seam, wrapped around a sphere.
pub fn tennis_ball() -> Image {
    image(512, 256, |x, y| {
        let (st, ct) = (x as f32 / 512.0 * TAU).sin_cos();
        let (sp, cp) = (y as f32 / 256.0 * PI).sin_cos();
        felt(Vec3::new(sp * ct, cp, sp * st)).extend(1.0).into()
    })
}

/// The same ball as a round interface icon.
pub fn tennis_ball_icon() -> Image {
    const N: u32 = 128;
    let turn = Quat::from_euler(EulerRot::XYZ, 0.5, 0.35, 0.5);
    image(N, N, |x, y| {
        let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / N as f32 * 2.0 - Vec2::ONE;
        let r = p.length() / 0.94;
        let z = (1.0 - r * r).max(0.0).sqrt();
        let n = Vec3::new(p.x, -p.y, z);
        let shade = 0.62 + 0.45 * n.dot(Vec3::new(-0.4, 0.6, 0.7).normalize()).max(0.0);
        (felt(turn * n.normalize()) * shade)
            .extend(1.0 - smoothstep(0.97, 1.02, r))
            .into()
    })
}
