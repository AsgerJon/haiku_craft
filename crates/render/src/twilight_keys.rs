//! TwilightKeys: the colours of the evenings and mornings, and how the look
//! comes and goes, by the ticks that the sun is down (R710;
//! docs/sky_design.md, 2.1 and 2.3).
//!
//! All of it is our own (APPROX, R710) but for the first and the last tick,
//! which are those of the glow of the documents (L205, L6026).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::twilight_colour::COLOURS;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks since the sun went under, or in the morning those until it
/// comes up, at which the tables give the colours: -730 is tick 11,270 and
/// tick 730, 0 is tick 12,000 and tick 0, and 2,192 is tick 14,192 and tick
/// 21,808.
pub(crate) const TIMES: [f64; 8] =
  [-730.0, -400.0, -50.0, 300.0, 700.0, 1_150.0, 1_650.0, 2_192.0];

/// The ticks over which the look comes (L205, L6026; its end is APPROX,
/// R710).
pub(crate) const COMES: (f64, f64) = (-730.0, -330.0);

/// The ticks over which it goes (L205, L6026; its beginning is APPROX,
/// R710).
pub(crate) const GOES: (f64, f64) = (1_500.0, 2_192.0);

/// How much of the low sun reaches the underside of a cloud (APPROX, R710).
pub(crate) const UNDER: Keys =
  &[(-730.0, 0.0), (-350.0, 0.35), (0.0, 0.8), (300.0, 1.0)];

/// How much of it reaches a top (APPROX, R710).
pub(crate) const TOP: Keys =
  &[(-400.0, 1.0), (0.0, 0.75), (300.0, 0.3), (800.0, 0.1)];

/// How much cloud on the way to the sun takes of its light: less once it
/// shines from below (APPROX, R710).
pub(crate) const GRAZE: Keys = &[(-200.0, 1.0), (700.0, 0.45)];

/// Where the light on the clouds has half gone, from -1 opposite the sun to
/// 1 before it: the night comes up out of the east (APPROX, R710).
pub(crate) const FRONT: Keys =
  &[(0.0, -2.2), (400.0, -1.2), (900.0, 0.2), (1_500.0, 1.6)];

/// How strong the glow about the sun is (APPROX, R710).
pub(crate) const GLOW: Keys = &[
  (-730.0, 0.0),
  (-400.0, 0.45),
  (-50.0, 0.8),
  (300.0, 1.0),
  (1_300.0, 0.4),
];

/// How strong the shafts of light are (APPROX, R710).
pub(crate) const SHAFTS: Keys =
  &[(-730.0, 0.0), (-300.0, 1.0), (300.0, 1.0), (900.0, 0.0)];

/// How warm the light on the land is (APPROX, R710).
pub(crate) const WARM: Keys =
  &[(-730.0, 0.0), (-250.0, 0.45), (150.0, 0.4), (800.0, 0.0)];

/// What the picture of the sun is multiplied by, FFFFFF, FFF8E2 and FFE6B4,
/// each with its tick (APPROX, R710).
const SUN_TINT: [(f64, u32); 3] =
  [(-730.0, 0xFFFFFF), (-340.0, 0xFFF8E2), (50.0, 0xFFE6B4)];

/// A neon evening: hot pink, violet and orange. The owner (28 December
/// 2026): "the sunset is famously pink and orange and beautiful. This is a
/// video game. You can withdraw some funds from the "realism"-account and
/// punt it on the "looks cool af" casino." The columns are those of
/// `TwilightColour`, the rows those of `TIMES` (APPROX, R710).
const FIERY: ColourTable = [
  [
    0x6FA8E6, 0xD6D0DA, 0xFFDDB0, 0xFFE0A2, 0x9CC0EA, 0xD6D1E2,
    0xD8D8E6, 0xC6CAD8, 0xFFE2B2, 0xFFEEC4, 0xFFEFD8, 0xFFD49C,
    0xFFDEC4, 0xB9AEBA, 0xB4BACF,
  ],
  [
    0x5F9BEB, 0xE9BFD6, 0xFFC79A, 0xFFC45C, 0x93B4F0, 0xE6BFE6,
    0xD9C0EC, 0xC0A8D8, 0xFFD879, 0xFFE08C, 0xFFCFC4, 0xFFAF66,
    0xFFAAB4, 0xB58FC4, 0xA79BD6,
  ],
  [
    0x4F6FE0, 0xF58BB8, 0xFF9A5C, 0xFFA21E, 0x8E86EC, 0xF49AD0,
    0xC08FE0, 0xA067C0, 0xFFC23C, 0xFFC24A, 0xFF9A96, 0xFF7A3C,
    0xFF6F9A, 0xA45CB4, 0x8066CC,
  ],
  [
    0x4A3FC4, 0xF0489E, 0xFF5F5A, 0xFF9412, 0x7A4FD0, 0xF45FB4,
    0xA056CC, 0x8A3CA4, 0xFFA91E, 0xFFA32E, 0xFF6A8C, 0xFF4A4A,
    0xF23C98, 0x8C3CA0, 0x6440B8,
  ],
  [
    0x2E2496, 0xC02C98, 0xFA3C6C, 0xFF7420, 0x5232A8, 0xB83CA4,
    0x6E38A8, 0x5C2A80, 0xFF7A1E, 0xFF5C4C, 0xD846A0, 0xE82C70,
    0xB82C9C, 0x5E2880, 0x422C90,
  ],
  [
    0x160F58, 0x6C1C74, 0xD02464, 0xF5501E, 0x281A68, 0x5A2280,
    0x361C6C, 0x321650, 0xFA5A1E, 0xC83468, 0x6C2C94, 0x981C6C,
    0x6C1C78, 0x3A1A60, 0x261A5C,
  ],
  [
    0x090724, 0x220F3C, 0x5E1840, 0x8C2C1C, 0x0E0A30, 0x180E3C,
    0x140E38, 0x160C28, 0x9C341C, 0x501A4C, 0x261848, 0x3C1440,
    0x2C1444, 0x1C1038, 0x141038,
  ],
  [
    0x04070F, 0x070A14, 0x0B0F18, 0x0C1018, 0x070A14, 0x0B0F18,
    0x0C1018, 0x0C1018, 0x0C1018, 0x0C1018, 0x0C1018, 0x0C1018,
    0x0C1018, 0x0A0E16, 0x0A0E16,
  ],
];

/// A candy evening: pink, lilac and turquoise. The columns are those of
/// `TwilightColour`, the rows those of `TIMES` (APPROX, R710).
const PASTEL: ColourTable = [
  [
    0x78B0EA, 0xD4D6E6, 0xFBE2CE, 0xFFE8C6, 0xA2C6EC, 0xD8D8E8,
    0xDCDCEA, 0xCDD0DE, 0xFFF0C8, 0xFFF6E4, 0xFFF6EA, 0xFFE6CC,
    0xFFECDC, 0xC4BECC, 0xBCC2D6,
  ],
  [
    0x62B8F0, 0xF0CCE6, 0xFFD6C4, 0xFFDC9C, 0x96D0F4, 0xF0CCF0,
    0xDCCBF4, 0xCBB4E4, 0xFFE9A8, 0xFFEBC0, 0xFFDDE4, 0xFFC8B0,
    0xFFC0D4, 0xC8A4DC, 0xB4ACEC,
  ],
  [
    0x4CA0EC, 0xF8A8DC, 0xFFB8B4, 0xFFC878, 0x84B4F4, 0xFAB0E4,
    0xCCA8F0, 0xB48CDC, 0xFFDC80, 0xFFD6A0, 0xFFB4D0, 0xFF9C98,
    0xFF8CC4, 0xB47CD4, 0x9488E8,
  ],
  [
    0x4478E0, 0xF878CC, 0xFF8CA8, 0xFFB050, 0x8084EC, 0xFC86D4,
    0xB880E8, 0x9C60CC, 0xFFC864, 0xFFBC78, 0xFF8CC0, 0xFF6E90,
    0xF85CBC, 0x9C58C8, 0x7460DC,
  ],
  [
    0x3048B8, 0xC850C4, 0xFC5C9C, 0xFF8C54, 0x5C58CC, 0xCC5CC8,
    0x8054CC, 0x6C409C, 0xFFA050, 0xFF7C84, 0xE068C4, 0xEC4C98,
    0xC448BC, 0x703CA4, 0x4C44B4,
  ],
  [
    0x182468, 0x743094, 0xD84488, 0xF8704C, 0x2C2C84, 0x6834A0,
    0x402C8C, 0x3C2468, 0xFC7C4C, 0xD45090, 0x7C44B0, 0xA03490,
    0x783498, 0x44287C, 0x2C2878,
  ],
  [
    0x0A0E2C, 0x26164C, 0x642458, 0x944440, 0x10123C, 0x1C1A4C,
    0x181A48, 0x1A1234, 0xA44C3C, 0x5C2C64, 0x2C245C, 0x442050,
    0x342058, 0x20184A, 0x18184C,
  ],
  [
    0x04070F, 0x070A14, 0x0B0F18, 0x0C1018, 0x070A14, 0x0B0F18,
    0x0C1018, 0x0C1018, 0x0C1018, 0x0C1018, 0x0C1018, 0x0C1018,
    0x0C1018, 0x0A0E16, 0x0A0E16,
  ],
];

/// A lava evening: orange, crimson and gold. The columns are those of
/// `TwilightColour`, the rows those of `TIMES` (APPROX, R710).
const AMBER: ColourTable = [
  [
    0x78B0E8, 0xDAD8DA, 0xFFEAC6, 0xFFE9B6, 0xA4C6EC, 0xDADEE4,
    0xDCDEE6, 0xCCD1DA, 0xFFE9C0, 0xFFF4D2, 0xFFF4E0, 0xFFE4B4,
    0xFFEAD0, 0xBEB8C0, 0xB8C0D2,
  ],
  [
    0x6AA8E8, 0xF0CDBC, 0xFFD28C, 0xFFCB4C, 0x98BEEC, 0xF0CCCC,
    0xDCC4DC, 0xC4ACC4, 0xFFDC70, 0xFFE488, 0xFFD8B0, 0xFFB860,
    0xFFB49C, 0xBC98B0, 0xAC9CC8,
  ],
  [
    0x5480D8, 0xF8A884, 0xFFAE48, 0xFFA814, 0x8C94DC, 0xF8AC9C,
    0xC498C4, 0xA870A0, 0xFFC830, 0xFFCC44, 0xFFAC74, 0xFF8C2C,
    0xFF8868, 0xAC6494, 0x8870B8,
  ],
  [
    0x4850B4, 0xF46A5C, 0xFF7A28, 0xFFA00A, 0x7858B8, 0xF8787C,
    0xA85CA4, 0x903C78, 0xFFB418, 0xFFB01E, 0xFF7C50, 0xFF5A1E,
    0xF84860, 0x943C78, 0x6C489C,
  ],
  [
    0x302C88, 0xC83C60, 0xFF5428, 0xFF8210, 0x543890, 0xC04878,
    0x743880, 0x602858, 0xFF8810, 0xFF7424, 0xE04C64, 0xF03C2C,
    0xC43064, 0x682860, 0x483078,
  ],
  [
    0x161450, 0x701C54, 0xD83428, 0xFA5E10, 0x281C5C, 0x5C2464,
    0x381E58, 0x34163C, 0xFC6410, 0xD04430, 0x742C70, 0xA0242C,
    0x701C54, 0x3C184C, 0x281C50,
  ],
  [
    0x090820, 0x240E2C, 0x641C20, 0x96340C, 0x0E0C2C, 0x1A1034,
    0x160E30, 0x180A20, 0xA43C10, 0x541C2C, 0x281840, 0x40141C,
    0x301430, 0x1E0E2C, 0x14102E,
  ],
  [
    0x04070F, 0x070A14, 0x0B0F18, 0x0C1018, 0x070A14, 0x0B0F18,
    0x0C1018, 0x0C1018, 0x0C1018, 0x0C1018, 0x0C1018, 0x0C1018,
    0x0C1018, 0x0A0E16, 0x0A0E16,
  ],
];

/// A morning: peach, pink and aqua. The columns are those of
/// `TwilightColour`, the rows those of `TIMES` (APPROX, R710).
const DAWN: ColourTable = [
  [
    0x74B0EE, 0xCCD9E8, 0xFBECD2, 0xFFEFC6, 0xA0C8F0, 0xD2DEEC,
    0xDAE0EC, 0xCDD5E0, 0xFFF0D2, 0xFFF9E6, 0xFFFAEE, 0xFFECC8,
    0xFFF2DA, 0xBFC4D4, 0xB8C6DA,
  ],
  [
    0x5CBCF4, 0xD8DCF0, 0xFFE4C0, 0xFFE89C, 0x8CD4F8, 0xE4D8F4,
    0xD4DCF8, 0xC4CCEC, 0xFFEFA8, 0xFFF4C8, 0xFFF0E0, 0xFFDCA8,
    0xFFDCD0, 0xBCB8E4, 0xACC0F0,
  ],
  [
    0x48ACF4, 0xE8C0E4, 0xFFD09C, 0xFFD45C, 0x78C4FC, 0xF4C0E4,
    0xBCB8F4, 0xB0A4E0, 0xFFE270, 0xFFE898, 0xFFD0C4, 0xFFB878,
    0xFFB0BC, 0xB094D8, 0x94A4EC,
  ],
  [
    0x3C90EC, 0xE898D0, 0xFFA884, 0xFFBE3C, 0x6CA0F8, 0xF89CD4,
    0xA098EC, 0x9880D0, 0xFFD04C, 0xFFCC6C, 0xFFA8B0, 0xFF8C64,
    0xFC80B0, 0x9470CC, 0x7C84E8,
  ],
  [
    0x2C5CCC, 0xA870C8, 0xFF7C80, 0xFFA03C, 0x4C70DC, 0xC078CC,
    0x7470DC, 0x6854B4, 0xFFB03C, 0xFF9C74, 0xE488BC, 0xF06C84,
    0xD860B4, 0x6450B4, 0x4C5CD0,
  ],
  [
    0x163080, 0x5C3C9C, 0xCC5884, 0xFF8440, 0x284094, 0x6048AC,
    0x384498, 0x3C3478, 0xFF8C3C, 0xD06C94, 0x7C58B8, 0xA04C94,
    0x7C48A4, 0x403C8C, 0x2C4498,
  ],
  [
    0x08143C, 0x1E1E58, 0x5C2C60, 0x94503C, 0x0E1C50, 0x1C2460,
    0x18245C, 0x181C44, 0xA05834, 0x5C386C, 0x2C3070, 0x442C60,
    0x342C68, 0x202458, 0x162458,
  ],
  [
    0x04070F, 0x070A14, 0x0B0F18, 0x0C1018, 0x070A14, 0x0B0F18,
    0x0C1018, 0x0C1018, 0x0C1018, 0x0C1018, 0x0C1018, 0x0C1018,
    0x0C1018, 0x0A0E16, 0x0A0E16,
  ],
];

/// The tables: the three kinds of an evening, then that of a morning.
const TABLES: [ColourTable; KINDS] = [FIERY, PASTEL, AMBER, DAWN];

/// How many tables there are.
pub(crate) const KINDS: usize = 4;

/// The largest colour channel value, 255 (structural, R123).
const CHANNEL_MOST: f64 = 255.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Values at ticks that rise, with straight lines between them.
type Keys = &'static [(f64, f64)];

/// The colours at each of `TIMES`, in the order of `TwilightColour`.
type ColourTable = [[u32; COLOURS]; 8];

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The value of `keys` at `down`: that of the ends past them.
pub(crate) fn value_at(keys: Keys, down: f64) -> f64 {
  match keys.iter().position(|key| down < key.0) {
    Some(0) => keys[0].1,
    Some(next) => {
      let (from, to) = (keys[next - 1], keys[next]);
      let share = (down - from.0) / (to.0 - from.0);
      from.1 + (to.1 - from.1) * share
    }
    None => keys[keys.len() - 1].1,
  }
}

/// The colours at `down`, 0 to 255: those of the tables, each with its share
/// of `shares`, with their green times `green`.
pub(crate) fn colours_at(
  down: f64,
  shares: [f64; KINDS],
  green: f64,
) -> [[f64; 3]; COLOURS] {
  let index = match TIMES.iter().position(|&time| down < time) {
    Some(0) => 0,
    Some(next) => next - 1,
    None => TIMES.len() - 2,
  };
  let (first, last) = (TIMES[index], TIMES[index + 1]);
  let part = ((down - first) / (last - first)).clamp(0.0, 1.0);
  std::array::from_fn(|name| {
    let mut sum = [0.0; 3];
    for (table, share) in TABLES.iter().zip(shares) {
      let from = lanes(table[index][name]);
      let to = lanes(table[index + 1][name]);
      for (lane, slot) in sum.iter_mut().enumerate() {
        *slot += share * (from[lane] + (to[lane] - from[lane]) * part);
      }
    }
    let [red, middle, blue] = sum;
    [red, middle * green, blue].map(|channel| channel.min(CHANNEL_MOST))
  })
}

/// What the picture of the sun is multiplied by at `down`, 0 to 1.
pub(crate) fn sun_tint_at(down: f64) -> [f64; 3] {
  std::array::from_fn(|lane| {
    let [a, b, c] =
      SUN_TINT.map(|(time, tint)| (time, lanes(tint)[lane] / CHANNEL_MOST));
    if down < b.0 {
      let share = ((down - a.0) / (b.0 - a.0)).max(0.0);
      a.1 + (b.1 - a.1) * share
    } else {
      let share = ((down - b.0) / (c.0 - b.0)).min(1.0);
      b.1 + (c.1 - b.1) * share
    }
  })
}

/// The channels of the colour `hex`, 0xRRGGBB, from 0 to 255.
fn lanes(hex: u32) -> [f64; 3] {
  let Rgb { r, g, b } = Rgb::from_hex(hex);
  [r, g, b].map(f64::from)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r710_a_value_goes_straight_between_its_keys_and_is_held_past_them() {
    for (down, want) in [
      (-900.0, 0.0),
      (-730.0, 0.0),
      (-540.0, 0.175),
      (0.0, 0.8),
      (150.0, 0.9),
      (300.0, 1.0),
      (2_000.0, 1.0),
    ] {
      let got = value_at(UNDER, down);
      assert!((got - want).abs() < 1e-12, "{got} at {down}");
    }
    assert_eq!(value_at(FRONT, -500.0), -2.2);
    assert_eq!(value_at(GRAZE, 5_000.0), 0.45);
    let tint = sun_tint_at(-145.0);
    let half = [1.0, (248.0 + 230.0) / 510.0, (226.0 + 180.0) / 510.0];
    for (got, want) in tint.into_iter().zip(half) {
      assert!((got - want).abs() < 1e-12, "{tint:?}");
    }
    assert_eq!(sun_tint_at(-2_000.0), [1.0; 3]);
    let late = sun_tint_at(900.0);
    assert!((late[1] - 230.0 / 255.0).abs() < 1e-12, "{late:?}");
    assert!((late[2] - 180.0 / 255.0).abs() < 1e-12, "{late:?}");
  }

  #[test]
  fn r710_every_table_ends_with_the_same_night() {
    for table in &TABLES {
      assert_eq!(table[7], FIERY[7]);
    }
  }

  #[test]
  fn r710_a_colour_is_mixed_of_the_tables_by_their_shares() {
    // Zenith and the middle of the sky by the sun at 300, of half a neon
    // evening and half a candy one: 4A3FC4 with 4478E0, FF5F5A with FF8CA8.
    let colours = colours_at(300.0, [0.5, 0.5, 0.0, 0.0], 1.0);
    assert_eq!(colours[0], [71.0, 91.5, 210.0]);
    assert_eq!(colours[2], [255.0, 117.5, 129.0]);
    // A tilt moves the green alone, and nothing grows over 255.
    let tilted = colours_at(300.0, [0.5, 0.5, 0.0, 0.0], 2.0);
    assert_eq!(tilted[0], [71.0, 183.0, 210.0]);
    assert_eq!(tilted[2], [255.0, 235.0, 129.0]);
  }
}
