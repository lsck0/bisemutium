use std::fmt;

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
const FOCAL_KEY: &str = "focal";
const PRESET_KEY: &str = "preset";
const KEYS: [&str; 5] = [MOTIF_KEY, CARRIER_KEY, ORNAMENT_KEY, FOCAL_KEY, PRESET_KEY];
/// each preset is a recipe applied in place, so keys after it override it
pub const PRESETS: [(&str, &str); 5] = [
    ("garden", "motif=plant+snowflake;carrier=vine;ornament=ground+blooms+butterflies+snails+koch+fern+tendrils+stars+rule"),
    ("crystal", "motif=bismuth+snowflake;carrier=branch;ornament=ground+blooms+solids+hopper+dendrite+stars+rule"),
    ("geometry", "motif=apollonian+knot;carrier=scroll;ornament=blooms+solids+dragonflies+sierpinski+stars+rule"),
    ("tiling", "motif=penrose+hyperbolic;carrier=garland;ornament=blooms+pendants+butterflies+koch+stars+rule"),
    ("curves", "motif=trochoid+curve;carrier=scroll;ornament=blooms+butterflies+dragonflies+fern+tendrils+stars"),
];
const ACCENT_SEPARATION_NM: f64 = 40.0;
const LEAF_RANGE_NM: (f64, f64) = (214.0, 232.0);

pub type Entry<T> = (&'static str, &'static T);

pub struct Recipe {
    pub motifs: Vec<Entry<dyn Motif>>,
    pub carrier: Entry<dyn Carrier>,
    pub ornaments: Vec<Entry<dyn Ornament>>,
    /// a banner seats its first motif, large, at the vine's root; without it the vine grows from the left edge
    pub focal: bool,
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
            focal: true,
        }
    }
}

impl Recipe {
    /// Applies `key=value` pairs separated by `;` to the defaults.
    ///
    /// # Errors
    /// On a malformed pair, an unknown key, name or preset, or an empty motif list.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut recipe = Self::default();
        recipe.apply(text)?;
        Ok(recipe)
    }

    fn apply(&mut self, text: &str) -> Result<(), String> {
        for pair in text.split(';').map(str::trim).filter(|pair| !pair.is_empty()) {
            let (key, value) = pair.split_once('=').ok_or_else(|| format!("expected key=value, got `{pair}`"))?;
            let value = value.trim();
            match key.trim() {
                MOTIF_KEY => {
                    self.motifs = entries_parse(motif::ALL, MOTIF_KEY, value)?;
                    if self.motifs.is_empty() {
                        return Err("motif needs at least one name".to_owned());
                    }
                }
                CARRIER_KEY => self.carrier = entry_find(carrier::ALL, CARRIER_KEY, value)?,
                ORNAMENT_KEY => self.ornaments = entries_parse(ornament::ALL, ORNAMENT_KEY, value)?,
                FOCAL_KEY => {
                    self.focal = match value {
                        "on" => true,
                        "none" => false,
                        _ => return Err(format!("{FOCAL_KEY} is on or none, got `{value}`")),
                    }
                }
                PRESET_KEY => self.apply(entry_find(&PRESETS, PRESET_KEY, value)?.1)?,
                other => return Err(format!("unknown key `{other}`; known: {}", KEYS.join(" "))),
            }
        }
        Ok(())
    }

    pub fn motif_names(&self) -> String {
        names_join(&self.motifs)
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

fn names_join<T: ?Sized>(entries: &[Entry<T>]) -> String {
    if entries.is_empty() {
        return "none".to_owned();
    }
    entries.iter().map(|entry| entry.0).collect::<Vec<_>>().join("+")
}

/// The canonical recipe, every key spelled out: `parse` of it gives the same recipe.
impl fmt::Display for Recipe {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let focal = if self.focal { "on" } else { "none" };
        write!(
            f,
            "{MOTIF_KEY}={};{CARRIER_KEY}={};{ORNAMENT_KEY}={};{FOCAL_KEY}={focal}",
            names_join(&self.motifs),
            self.carrier.0,
            names_join(&self.ornaments)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_text_parses_to_itself() {
        for text in ["", "focal=none;ornament=none", "preset=garden;carrier=branch"] {
            let canonical = Recipe::parse(text).expect("valid recipe").to_string();
            assert_eq!(Recipe::parse(&canonical).expect("canonical recipe parses").to_string(), canonical);
        }
    }

    #[test]
    fn presets_are_valid_and_overridable() {
        for (name, _) in PRESETS {
            Recipe::parse(&format!("preset={name}")).expect("presets name registered generators");
        }
        let recipe = Recipe::parse("preset=crystal;carrier=vine").expect("valid recipe");
        assert_eq!((recipe.motifs[0].0, recipe.carrier.0), ("bismuth", "vine"));
    }

    #[test]
    fn errors_name_the_known_values() {
        let error = Recipe::parse("preset=jungle").err().expect("unknown preset fails");
        assert!(error.contains("garden"), "{error}");
        assert!(Recipe::parse("motif=none").is_err());
        assert!(Recipe::parse("colour=red").is_err());
    }
}
