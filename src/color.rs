use std::sync::OnceLock;

pub const VIVID_MIN_NM: f64 = 25.0;
pub const VIVID_MAX_NM: f64 = 235.0;
const SATURATED_BANDS_NM: [(f64, f64); 2] = [(55.0, 108.0), (135.0, 230.0)];
const LUT_SIZE: usize = 211;
const WAVELENGTH_MIN_NM: f64 = 380.0;
const WAVELENGTH_MAX_NM: f64 = 780.0;
const WAVELENGTH_STEP_NM: f64 = 5.0;

const OXIDE_INDEX: f64 = 2.45;
const METAL_INDEX_REAL: f64 = 1.9;
const METAL_INDEX_IMAGINARY: f64 = 3.0;

const SATURATION_GAIN: f64 = 2.3;
const EXPOSURE: f64 = 1.2;

const XYZ_TO_LINEAR_SRGB: [[f64; 3]; 3] = [[3.2406, -1.5372, -0.4986], [-0.9689, 1.8758, 0.0415], [0.0557, -0.2040, 1.0570]];
const LUMA: [f64; 3] = [0.2126, 0.7152, 0.0722];
const SRGB_TABLE_SIZE: usize = 4096;
const JEWEL_SATURATION: f64 = 0.88;
const JEWEL_LIGHTNESS: f64 = 0.42;
const JEWEL_GREEN_SECTOR: f64 = 2.6;
const JEWEL_GREEN_WIDTH: f64 = 0.9;
const JEWEL_GREEN_DARKEN: f64 = 0.14;
const JEWEL_YELLOW_SECTOR: (f64, f64) = (0.65, 1.4);
const JEWEL_YELLOW_PULL: f64 = 0.65;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rgb(pub f64, pub f64, pub f64);

impl Rgb {
    pub fn scale(self, s: f64) -> Self {
        Self(self.0 * s, self.1 * s, self.2 * s)
    }

    pub fn mix(self, o: Self, t: f64) -> Self {
        Self(self.0 + (o.0 - self.0) * t, self.1 + (o.1 - self.1) * t, self.2 + (o.2 - self.2) * t)
    }

    pub fn to_srgb(self) -> [f64; 3] {
        static TABLE: OnceLock<Vec<f64>> = OnceLock::new();
        let table = TABLE.get_or_init(|| {
            (0..SRGB_TABLE_SIZE)
                .map(|i| {
                    let v = i as f64 / (SRGB_TABLE_SIZE - 1) as f64;
                    if v <= 0.003_130_8 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
                })
                .collect()
        });
        let encode = |v: f64| table[(v.clamp(0.0, 1.0) * (SRGB_TABLE_SIZE - 1) as f64) as usize];
        [encode(self.0), encode(self.1), encode(self.2)]
    }
}

#[derive(Clone, Copy)]
struct Complex(f64, f64);

impl Complex {
    fn add(self, o: Self) -> Self {
        Self(self.0 + o.0, self.1 + o.1)
    }
    fn mul(self, o: Self) -> Self {
        Self(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
    fn div(self, o: Self) -> Self {
        let d = o.0 * o.0 + o.1 * o.1;
        Self((self.0 * o.0 + self.1 * o.1) / d, (self.1 * o.0 - self.0 * o.1) / d)
    }
    fn norm_squared(self) -> f64 {
        self.0 * self.0 + self.1 * self.1
    }
}

fn lobe(x: f64, mean: f64, sigma_low: f64, sigma_high: f64) -> f64 {
    let t = (x - mean) / if x < mean { sigma_low } else { sigma_high };
    (-0.5 * t * t).exp()
}

/// the CIE 1931 standard observer as the multi-lobe Gaussian fit of Wyman, Sloan and Shirley (2013)
fn observer_xyz(wavelength_nm: f64) -> [f64; 3] {
    let l = wavelength_nm;
    [
        1.056 * lobe(l, 599.8, 37.9, 31.0) + 0.362 * lobe(l, 442.0, 16.0, 26.7) - 0.065 * lobe(l, 501.1, 20.4, 26.2),
        0.821 * lobe(l, 568.8, 46.9, 40.5) + 0.286 * lobe(l, 530.9, 16.3, 31.1),
        1.217 * lobe(l, 437.0, 11.8, 36.0) + 0.681 * lobe(l, 459.0, 26.0, 13.8),
    ]
}

fn film_reflectance(thickness_nm: f64, wavelength_nm: f64) -> f64 {
    let r12 = Complex((1.0 - OXIDE_INDEX) / (1.0 + OXIDE_INDEX), 0.0);
    let r23 = Complex(OXIDE_INDEX - METAL_INDEX_REAL, -METAL_INDEX_IMAGINARY).div(Complex(OXIDE_INDEX + METAL_INDEX_REAL, METAL_INDEX_IMAGINARY));
    let phase = -4.0 * std::f64::consts::PI * OXIDE_INDEX * thickness_nm / wavelength_nm;
    let round_trip = r23.mul(Complex(phase.cos(), phase.sin()));
    r12.add(round_trip).div(Complex(1.0, 0.0).add(r12.mul(round_trip))).norm_squared()
}

fn spectrum_integrate<Reflectance>(reflectance: Reflectance) -> [f64; 3]
where
    Reflectance: Fn(f64) -> f64,
{
    let mut xyz = [0.0; 3];
    let mut l = WAVELENGTH_MIN_NM;
    while l <= WAVELENGTH_MAX_NM {
        let r = reflectance(l);
        let cmf = observer_xyz(l);
        for (sum, c) in xyz.iter_mut().zip(cmf) {
            *sum += r * c;
        }
        l += WAVELENGTH_STEP_NM;
    }
    XYZ_TO_LINEAR_SRGB.map(|row| row[0] * xyz[0] + row[1] * xyz[1] + row[2] * xyz[2])
}

fn lut_build() -> Vec<Rgb> {
    let white = spectrum_integrate(|_| 1.0);
    (0..LUT_SIZE)
        .map(|i| {
            let thickness_nm = VIVID_MIN_NM + (VIVID_MAX_NM - VIVID_MIN_NM) * i as f64 / (LUT_SIZE - 1) as f64;
            let rgb = spectrum_integrate(|l| film_reflectance(thickness_nm, l));
            let balanced: [f64; 3] = std::array::from_fn(|c| rgb[c] / white[c]);
            let gray = balanced.iter().zip(LUMA).map(|(v, w)| v * w).sum::<f64>();
            let vivid = balanced.map(|v| ((gray + (v - gray) * SATURATION_GAIN) * EXPOSURE).clamp(0.0, 1.0));
            Rgb(vivid[0], vivid[1], vivid[2])
        })
        .collect()
}

fn fold(thickness_nm: f64) -> f64 {
    let span_nm = VIVID_MAX_NM - VIVID_MIN_NM;
    let phase = (thickness_nm - VIVID_MIN_NM).rem_euclid(2.0 * span_nm);
    if phase > span_nm { 2.0 * span_nm - phase } else { phase }
}

fn lut_index(thickness_nm: f64) -> usize {
    (fold(thickness_nm) / (VIVID_MAX_NM - VIVID_MIN_NM) * (LUT_SIZE - 1) as f64 + 0.5) as usize
}

fn oxide_lut() -> &'static [Rgb] {
    static LUT: OnceLock<Vec<Rgb>> = OnceLock::new();
    LUT.get_or_init(lut_build)
}

pub fn oxide_color(thickness_nm: f64) -> Rgb {
    oxide_lut()[lut_index(thickness_nm)]
}

fn jewel_from(color: Rgb) -> Rgb {
    let [r, g, b] = color.to_srgb();
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let chroma = max - min;
    let sector = if chroma <= 0.0 {
        0.0
    } else if r >= g && r >= b {
        ((g - b) / chroma).rem_euclid(6.0)
    } else if g >= b {
        (b - r) / chroma + 2.0
    } else {
        (r - g) / chroma + 4.0
    };
    let sector = if (JEWEL_YELLOW_SECTOR.0..JEWEL_YELLOW_SECTOR.1).contains(&sector) {
        sector - (sector - JEWEL_YELLOW_SECTOR.0) * JEWEL_YELLOW_PULL
    } else {
        sector
    };
    let green = ((sector - JEWEL_GREEN_SECTOR) / JEWEL_GREEN_WIDTH).powi(2);
    let lightness = JEWEL_LIGHTNESS - JEWEL_GREEN_DARKEN * (-green).exp();
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * JEWEL_SATURATION;
    let second = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let (r, g, b) = match sector as u32 {
        0 => (chroma, second, 0.0),
        1 => (second, chroma, 0.0),
        2 => (0.0, chroma, second),
        3 => (0.0, second, chroma),
        4 => (second, 0.0, chroma),
        _ => (chroma, 0.0, second),
    };
    let lift = lightness - chroma * 0.5;
    let linear = |v: f64| {
        let v = v + lift;
        if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    Rgb(linear(r), linear(g), linear(b))
}

pub fn jewel_color(thickness_nm: f64) -> Rgb {
    static LUT: OnceLock<Vec<Rgb>> = OnceLock::new();
    LUT.get_or_init(|| oxide_lut().iter().map(|&color| jewel_from(color)).collect())[lut_index(thickness_nm)]
}

pub fn saturated_nm(thickness_nm: f64) -> f64 {
    let total_nm: f64 = SATURATED_BANDS_NM.iter().map(|b| b.1 - b.0).sum();
    let mut at_nm = fold(thickness_nm) / (VIVID_MAX_NM - VIVID_MIN_NM) * total_nm;
    for (low, high) in SATURATED_BANDS_NM {
        if at_nm <= high - low {
            return low + at_nm;
        }
        at_nm -= high - low;
    }
    SATURATED_BANDS_NM[1].1
}

pub fn saturated_color(thickness_nm: f64) -> Rgb {
    jewel_color(saturated_nm(thickness_nm))
}
