use crate::{
    carrier::{self, Carrier},
    color::{Rgb, VIVID_MAX_NM, VIVID_MIN_NM, saturated_nm},
    motif::{self, Motif, SLATE},
    ornament::{self, Ornament},
    rng::Rng,
};

const MOTIF_DEFAULT: &str = "hyperbolic";
const CARRIER_DEFAULT: &str = "vine";
const ORNAMENT_DEFAULT: [&str; 11] =
    ["ground", "blooms", "solids", "butterflies", "dragonflies", "snails", "koch", "fern", "tendrils", "stars", "rule"];
const MOTIF_KEY: &str = "motif";
const CARRIER_KEY: &str = "carrier";
const ORNAMENT_KEY: &str = "ornament";
const ACCENT_SEPARATION_NM: f64 = 40.0;
const LEAF_RANGE_NM: (f64, f64) = (214.0, 232.0);

pub type Entry<T> = (&'static str, &'static T);

pub struct Recipe {
    pub motifs: Vec<Entry<dyn Motif>>,
    pub carrier: Entry<dyn Carrier>,
    pub ornaments: Vec<Entry<dyn Ornament>>,
}

pub struct Palette {
    pub stem: Rgb,
    pub leaf_nm: f64,
    pub accent_nm: f64,
}

fn entry_find<T: ?Sized>(all: &'static [Entry<T>], kind: &str, name: &str) -> Result<Entry<T>, String> {
    all.iter().find(|entry| entry.0 == name).copied().ok_or_else(|| {
        let names: Vec<&str> = all.iter().map(|entry| entry.0).collect();
        format!("unknown {kind} `{name}`; known: {}", names.join(" "))
    })
}

fn entries_parse<T: ?Sized>(all: &'static [Entry<T>], kind: &str, value: &str) -> Result<Vec<Entry<T>>, String> {
    if value == "none" {
        return Ok(Vec::new());
    }
    value.split('+').map(|name| entry_find(all, kind, name.trim())).collect()
}

impl Default for Recipe {
    fn default() -> Self {
        Self {
            motifs: vec![entry_find(motif::ALL, MOTIF_KEY, MOTIF_DEFAULT).expect("the default motif is registered")],
            carrier: entry_find(carrier::ALL, CARRIER_KEY, CARRIER_DEFAULT).expect("the default carrier is registered"),
            ornaments: ORNAMENT_DEFAULT
                .iter()
                .map(|name| entry_find(ornament::ALL, ORNAMENT_KEY, name).expect("the default ornaments are registered"))
                .collect(),
        }
    }
}

impl Recipe {
    /// # Errors
    /// On a malformed pair, an unknown key or name, or an empty motif list.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut recipe = Self::default();
        for pair in text.split(';').map(str::trim).filter(|pair| !pair.is_empty()) {
            let (key, value) = pair.split_once('=').ok_or_else(|| format!("expected key=value, got `{pair}`"))?;
            let value = value.trim();
            match key.trim() {
                MOTIF_KEY => {
                    recipe.motifs = entries_parse(motif::ALL, MOTIF_KEY, value)?;
                    if recipe.motifs.is_empty() {
                        return Err("motif needs at least one name".to_owned());
                    }
                }
                CARRIER_KEY => recipe.carrier = entry_find(carrier::ALL, CARRIER_KEY, value)?,
                ORNAMENT_KEY => recipe.ornaments = entries_parse(ornament::ALL, ORNAMENT_KEY, value)?,
                other => return Err(format!("unknown key `{other}`; known: {MOTIF_KEY} {CARRIER_KEY} {ORNAMENT_KEY}")),
            }
        }
        Ok(recipe)
    }

    pub fn motif_names(&self) -> String {
        self.motifs.iter().map(|m| m.0).collect::<Vec<_>>().join("+")
    }

    pub fn palette(&self) -> Palette {
        let mut rng = Rng::new(0).fork(&self.motif_names()).fork("palette");
        let leaf_nm = rng.range_of(LEAF_RANGE_NM);
        let mut hue = || saturated_nm(rng.range(VIVID_MIN_NM, VIVID_MAX_NM));
        let mut accent_nm = hue();
        while (accent_nm - leaf_nm).abs() < ACCENT_SEPARATION_NM {
            accent_nm = hue();
        }
        Palette { stem: SLATE, leaf_nm, accent_nm }
    }
}
