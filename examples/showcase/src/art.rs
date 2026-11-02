//! The same little printmaker supplies the library swatches and the full-size cover.
//! A ramp maps the light falling on each dune to ink. Finish with monochrome film grain.

#[rustfmt::skip]
const RAMP: [[u32; 8]; 12] = [
    [0x100d42, 0x25217b, 0x6339d7, 0xb730ad, 0xf53e7c, 0xff7958, 0xffc072, 0xfff1c9],
    [0x080d36, 0x0e2076, 0x203fce, 0x3465ff, 0x53a4fc, 0x82e4fe, 0xb3eef9, 0xfff9ec],
    [0x370e37, 0x81134c, 0xd62568, 0xf95664, 0xff814b, 0xffac4d, 0xffd47a, 0xfffada],
    [0x082646, 0x004771, 0x007b9c, 0x14a7b5, 0x4ddbbd, 0x8cf3cc, 0xccfad6, 0xfff9cb],
    [0x23144b, 0x54259e, 0x7841ea, 0x9f65f6, 0xb88afe, 0xe1abfa, 0xffd7ec, 0xfff8dc],
    [0x2a0a27, 0x6d1539, 0xb22135, 0xef3f2c, 0xfe6c31, 0xff9f3f, 0xffdf78, 0xfffadb],
    [0x062932, 0x005646, 0x168862, 0x3ab66b, 0x91d253, 0xcbeb61, 0xeff88d, 0xfffddb],
    [0x402051, 0x83437b, 0xb55c8c, 0xeb7797, 0xf896ac, 0xffb2b5, 0xffd79f, 0xfff0d7],
    [0x071731, 0x173277, 0x354edd, 0x1879ce, 0x19c3cb, 0x71efda, 0xcef9c3, 0xfffcdf],
    [0x3d2333, 0x713743, 0xb45447, 0xdc704d, 0xf08c5c, 0xffb57f, 0xffdfa8, 0xfff5d1],
    [0x140c5a, 0x241786, 0x5121ee, 0x9534fe, 0xdd5dfb, 0xff86da, 0xffc7b5, 0xfff1ea],
    [0x0d313d, 0x20575f, 0x368989, 0x5fbba9, 0x86d8bf, 0xb2e6bb, 0xf8e7a0, 0xfff9dc],
];

#[rustfmt::skip]
const NAMES: [[&str; 12]; 7] = [
    [
        "Solar Bloom", "Blue Hour", "Citrus Crush", "Sea Glass", "Lavender Haze", "Ember Glow",
        "Lime Light", "Rose Quartz", "Northern Lights", "Clay Canyon", "Ultraviolet", "Morning Mist",
    ],
    [
        "Wild Sunset", "Azure Drift", "Mango Sky", "Surf Break", "Soft Violet", "Lava Fields",
        "Fern Valley", "Blush Petal", "Ice Cap", "Sienna", "Vivid Orchid", "Eucalyptus",
    ],
    [
        "Raspberry Tide", "Indigo Ink", "Tangerine", "Malachite", "Wisteria", "Red Rock",
        "Matcha", "Apricot Silk", "Turquoise Bay", "Warm Dusk", "Neon Dreams", "Cool Mint",
    ],
    [
        "Coral Flare", "Deep Water", "Sun Kiss", "Glass Lake", "Lilac Cloud", "Firelight",
        "Jade Forest", "Pink Sands", "Glacial Melt", "Burnt Sugar", "Night Drive", "Dew Drop",
    ],
    [
        "Peony Sky", "Cobalt Sea", "Sweet Peach", "Lagoon", "Crystal Moon", "Red Velvet",
        "Spring Rain", "Vintage Rose", "Polar Dawn", "Sandstone", "Amethyst", "Sage Leaf",
    ],
    [
        "Cosmic Dust", "Twilight", "Sunrise", "Ocean Foam", "Iris Garden", "Afterglow",
        "Rainforest", "Cherry Mist", "Frostbite", "Rust & Honey", "Electric Iris", "Alpine Air",
    ],
    [
        "Solstice", "Moon River", "Papaya", "Reef", "Periwinkle", "Poppy Field",
        "Orchard", "Petal Drift", "Borealis", "Ochre", "Future Dusk", "Daybreak",
    ],
];

pub fn names() -> impl Iterator<Item = &'static str> {
    NAMES.into_iter().flatten()
}

fn inks(seed: usize) -> [[u8; 3]; 1024] {
    let colors = RAMP[seed % RAMP.len()];
    let accent = RAMP[(seed + 5) % RAMP.len()];
    let mix = (seed / RAMP.len()) as f32 * 0.055;
    std::array::from_fn(|i| {
        let t = i as f32 * 7.0 / 1024.0;
        let j = t as usize;
        [0, 8, 16].map(|shift| {
            let channel = |ink: u32| ((ink >> shift) & 255) as f32;
            let blended = |k: usize| channel(colors[k]) * (1.0 - mix) + channel(accent[k]) * mix;
            (blended(j) + (blended(j + 1) - blended(j)) * t.fract()).round() as u8
        })
    })
}

pub fn print(seed: usize, w: u32, h: u32) -> Vec<u8> {
    let inks = inks(seed);
    let phase = seed as f32 * 2.4;
    let sun_x = 0.625 - 0.107 * (1.0 - phase.cos());
    let sun_y = 0.301 + 0.048 * phase.sin();
    let mut grain = seed as u32;
    let mut pixels = vec![0; (w * h * 4) as usize];
    let crests: Vec<_> = (0..w)
        .map(|i| {
            let x = (i as f32 + 0.5) / w as f32;
            let u = x + 0.18 * phase.sin();
            let v = x + 0.14 * (phase * 0.7).sin();
            let hill = [
                0.46 + 0.18 * (5.9 * u - 0.18).sin() - 0.016 * (14.0 * v + 1.2).sin(),
                0.56 + 0.17 * (5.5 * v + 1.78).sin() - 0.055 * (10.0 * u + 1.15).cos(),
                0.525 - 0.208 * (4.70 * u + 0.18).cos() + 0.023 * (12.0 * v - 0.42).sin(),
                0.589 + 0.174 * (4.05 * v - 0.68).cos() - 0.046 * (9.15 * u - 0.7).sin(),
                0.755 - 0.225 * (3.38 * u - 0.15).cos() - 0.037 * (10.2 * v - 0.4).sin(),
                0.833 + 0.147 * (4.61 * v - 0.11).cos(),
            ];
            let dx = (x - sun_x) * (w as f32 / h as f32);
            (x, dx * dx, hill)
        })
        .collect();
    for (j, row) in pixels.chunks_exact_mut(w as usize * 4).enumerate() {
        let y = (j as f32 + 0.5) / h as f32;
        let dy = y - sun_y;
        for (p, &(x, dx2, [a, b, c, d, e, f])) in row.as_chunks_mut::<4>().0.iter_mut().zip(&crests)
        {
            let r2 = dx2 + dy * dy;
            let light = if y >= f {
                2.3 - 1.16 * x - 4.4 * (y - f)
            } else if y >= e {
                0.54 + 1.45 * x + 3.8 * (y - e)
            } else if y >= d {
                4.2 - 1.67 * x - 6.0 * (y - d)
            } else if y >= c {
                2.52 + 4.0 * x - 5.6 * (y - c)
            } else if y >= b {
                5.02 + 0.21 * x - 7.9 * (y - b)
            } else if y >= a {
                6.5 - 3.18 * x + 5.4 * (y - a)
            } else if r2 < 0.155 * 0.155 {
                6.76 - 2.0 * dy
            } else {
                1.82 + 2.48 * x + 4.34 * y + 1.43 / (1.0 + 14.0 * r2)
            };
            grain = grain.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = ((grain >> 26) as i16 + ((grain >> 14) & 63) as i16 - 63) / 2;
            let [blue, green, red] = inks[((light * (1024.0 / 7.0)) as usize).min(1023)]
                .map(|v| (v as i16 + noise).clamp(0, 255) as u8);
            p.copy_from_slice(&[blue, green, red, 255]);
        }
    }
    pixels
}
