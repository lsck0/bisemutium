const SPLITMIX_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
const SPLITMIX_MUL_A: u64 = 0xBF58_476D_1CE4_E5B9;
const SPLITMIX_MUL_B: u64 = 0x94D0_49BB_1331_11EB;
const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;
const MANTISSA_BITS: u32 = 53;

#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

const fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(SPLITMIX_MUL_A);
    z = (z ^ (z >> 27)).wrapping_mul(SPLITMIX_MUL_B);
    z ^ (z >> 31)
}

fn hash_label(label: &str) -> u64 {
    label.bytes().fold(FNV_OFFSET, |h, b| (h ^ u64::from(b)).wrapping_mul(FNV_PRIME))
}

impl Rng {
    pub const fn new(seed: u64) -> Self {
        Self { state: mix(seed) }
    }

    pub fn fork(&self, label: &str) -> Self {
        Self::new(self.state ^ hash_label(label))
    }

    pub fn fork_index(&self, label: &str, index: u64) -> Self {
        Self::new(self.state ^ hash_label(label) ^ mix(index.wrapping_add(SPLITMIX_GAMMA)))
    }

    const fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(SPLITMIX_GAMMA);
        mix(self.state)
    }

    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> (64 - MANTISSA_BITS)) as f64 / (1u64 << MANTISSA_BITS) as f64
    }

    pub fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    pub fn range_of(&mut self, range: (f64, f64)) -> f64 {
        self.range(range.0, range.1)
    }

    pub fn sign(&mut self) -> f64 {
        if self.chance(0.5) { 1.0 } else { -1.0 }
    }

    pub fn index(&mut self, low: usize, high: usize) -> usize {
        low + (self.unit() * (high - low) as f64) as usize
    }

    /// a whole number from `range.0` to `range.1`, both included
    pub fn index_of(&mut self, range: (usize, usize)) -> usize {
        self.index(range.0, range.1 + 1)
    }

    pub fn chance(&mut self, probability: f64) -> bool {
        self.unit() < probability
    }

    pub fn jitter(&mut self) -> f64 {
        self.unit() - self.unit()
    }
}
