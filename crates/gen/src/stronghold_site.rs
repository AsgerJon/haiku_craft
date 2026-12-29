//! StrongholdSite: where one stronghold stands (design 5 and 7.2, R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{mix64, BlockPos, DimensionHeights};

use crate::cell_box::CellBox;
use crate::site_fit::levels_that_fit;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Cells from the axis to the edge of the underground box: the 59 by 59
/// footprint of design 8.2 has half side 29.
pub(crate) const MASS_HALF: i32 = 29;

/// Cells the Gatehouse stands above its plaza at least (design 7.1), which
/// the fit of a site keeps free under the top of the world, and the rows of
/// the tower that lie in the table of the plan. The tower itself reaches the
/// top layer at every site (R627, `gatehouse_tower.rs`).
pub(crate) const TOP_RISE: i32 = 24;

/// Cells from the axis, south, that the boat landing of a plaza on piers
/// reaches (design 7.2). APPROX: the spec gives no length.
pub(crate) const LANDING_REACH: i32 = 36;

/// Cells below the first staging hall floor of the Gatehouse stair
/// (design 8.1 step 1).
pub(crate) const FIRST_DROP: i32 = 16;

/// Cells between two staging hall floors (design 8.2).
pub(crate) const LEVEL_DROP: i32 = 12;

/// Cells from the last staging hall floor to the deep hall floor
/// (design 8.2: 26 below the last staging hall).
pub(crate) const HALL_TO_DEEP: i32 = 26;

/// Cells of the Nether divisor between a stronghold axis and its
/// sanctuary axis (design 13.3).
pub(crate) const NETHER_SCALE: i32 = 8;

/// Cells from a sanctuary axis to the far edge of its spawner ring plus
/// the shell around a spawner (design 13.4).
pub(crate) const SANCTUARY_REACH: i32 = 43;

/// The lowest layer of a sanctuary: the first cell above the bedrock roof
/// of the Nether, whose roof block lies at y 127 (design 13.4).
pub(crate) const SANCTUARY_BASE_Y: i32 = 128;

/// The highest layer of a sanctuary plan (R529).
pub(crate) const SANCTUARY_TOP_Y: i32 = 142;

/// The number of dark-brick bands: the share of dark brick in level `n`
/// is `n` sixths, so the deep hall's 100 follows level 5's 83 (14.1).
///
/// APPROX: design 14.1 gives only that the masonry holds no dark brick at
/// the top and all of it in the deep hall, darkening with depth. The
/// even steps of a sixth for the five levels are this plan's choice.
const DARK_SIXTHS: u32 = 6;

/// Salt of the arena variant draw (R529).
const VARIANT_SALT: u64 = 0x5748_5f41_5245_4e41;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One stronghold site of a world (design 5, 7.2, R529).
///
/// A site is a pure function of the world seed. All strongholds face
/// south: the door is on the +z side. "Left" and "right" are as seen by
/// a player who has entered and walks the route, so he faces north: left
/// is west and right is east. The route runs front (south), left (west),
/// back (north), right (east). Local coordinates are `u` east, `v` south
/// and `y` absolute, with the axis at `u = v = 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StrongholdSite {
  /// The world seed the site was drawn from.
  pub seed: i64,
  /// The index of the site, 0 to 127, ring by ring.
  pub index: u32,
  /// The ring point the site was drawn at, as `(x, z)`.
  pub ring_point: (i32, i32),
  /// The axis of the stronghold after the move to fit ground, `(x, z)`.
  pub axis: (i32, i32),
  /// G, the walking level of the plaza and of the Gatehouse floor.
  pub g: i32,
  /// Whether the plaza stands on piers over water (design 7.2).
  pub on_piers: bool,
  /// The number of levels built, 3 to 5 (design 8.5).
  pub levels: u8,
  /// The lowest natural surface sampled under the plaza.
  pub ground_low: i32,
  /// The highest natural surface sampled under the plaza.
  pub ground_high: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StrongholdSite {
  /// A site on dry ground with its axis at `axis` and its plaza at `g`.
  ///
  /// The ring point is the axis, the ground is flat at `g - 1`, and the
  /// number of levels is the largest that fits above the Overworld's
  /// bottom (design 8.5). A site for a test or a tool; the generator
  /// builds its own through the fit of 7.2.
  ///
  /// # Panics
  ///
  /// When not even three levels fit under `g`.
  pub fn new(seed: i64, index: u32, axis: (i32, i32), g: i32) -> Self {
    StrongholdSite {
      seed,
      index,
      ring_point: axis,
      axis,
      g,
      on_piers: false,
      levels: levels_that_fit(g, DimensionHeights::OVERWORLD.min_y),
      ground_low: g - 1,
      ground_high: g - 1,
    }
  }

  /// The floor of the first staging hall of the first built level.
  pub fn first_floor(&self) -> i32 {
    self.g - FIRST_DROP
  }

  /// The floor of the last staging hall (the level 5 hall when five
  /// levels are built).
  pub fn last_floor(&self) -> i32 {
    self.first_floor() - LEVEL_DROP * (i32::from(self.levels) - 1)
  }

  /// D, the floor level of the deep hall (design 8.2).
  pub fn deep_floor(&self) -> i32 {
    self.last_floor() - HALL_TO_DEEP
  }

  /// The number of the first built level: 1 with five levels, 3 with
  /// three, since the levels left out are the upper ones (design 8.5).
  pub fn first_number(&self) -> u8 {
    6 - self.levels
  }

  /// The doorway cell the compass points at (design 6.4, 7.1): the
  /// middle of the doorway in the south wall of the tower.
  pub fn door(&self) -> BlockPos {
    BlockPos::new(self.axis.0, self.g, self.axis.1 + 10)
  }

  /// The ring of this site, 0 to 7 (design 5).
  pub fn ring(&self) -> usize {
    crate::site_ring::ring_of(self.index as usize)
  }

  /// The axis of the sanctuary in the Nether: this axis divided by eight,
  /// floor division (design 13.3).
  pub fn sanctuary_axis(&self) -> (i32, i32) {
    (
      self.axis.0.div_euclid(NETHER_SCALE),
      self.axis.1.div_euclid(NETHER_SCALE),
    )
  }

  /// The share of dark deep-stone brick, in percent, in the masonry at
  /// height `y` (design 14.1): none above the first hall, then the sixths
  /// of the level whose band holds `y`, and all of it in the deep hall.
  /// The plan paints its masonry with this, and the writer reads it for
  /// the stairs (R531).
  pub(crate) fn dark_at(&self, y: i32) -> u8 {
    let top = self.first_floor();
    if y >= top + 7 {
      return 0;
    }
    if y < self.deep_floor() + 13 {
      return 100;
    }
    let first = u32::from(self.first_number());
    let mut share = 0;
    for i in 0..u32::from(self.levels) {
      let f = top - LEVEL_DROP * i32::try_from(i).expect("few levels");
      if y >= f - 5 || i + 1 == u32::from(self.levels) {
        share = (first + i) * 100 / DARK_SIXTHS;
        break;
      }
    }
    u8::try_from(share).expect("a share is at most 100")
  }

  /// The underground box with its three layers of perimeter (8.6).
  pub fn underground_box(&self) -> CellBox {
    let (ax, az) = self.axis;
    CellBox::new(
      [ax - MASS_HALF, self.deep_floor() - 3, az - MASS_HALF],
      [ax + MASS_HALF, self.g - 2, az + MASS_HALF],
    )
  }

  /// Every cell the table of the plan of this site covers, in world
  /// coordinates. The rows of the tower over it are not in it (R627).
  pub fn bounds(&self) -> CellBox {
    let (ax, az) = self.axis;
    let south = if self.on_piers { LANDING_REACH } else { MASS_HALF };
    CellBox::new(
      [ax - MASS_HALF, self.deep_floor() - 3, az - MASS_HALF],
      [ax + MASS_HALF, self.g + TOP_RISE, az + south],
    )
  }

  /// Every cell the sanctuary plan of this site covers, in the Nether.
  pub fn sanctuary_bounds(&self) -> CellBox {
    let (sx, sz) = self.sanctuary_axis();
    CellBox::new(
      [
        sx - SANCTUARY_REACH,
        SANCTUARY_BASE_Y,
        sz - SANCTUARY_REACH,
      ],
      [
        sx + SANCTUARY_REACH,
        SANCTUARY_TOP_Y,
        sz + SANCTUARY_REACH,
      ],
    )
  }

  /// The interior variant, 0 to 2, of one arena (design 9.3, 14.4).
  ///
  /// `arena` is 0 first rank, 1 second rank, 2 champion. The draw
  /// depends on the world seed, the site and the level number only.
  pub fn arena_variant(&self, level: u8, arena: u8) -> u8 {
    let mut h = mix64(self.seed as u64 ^ VARIANT_SALT);
    for part in [u64::from(self.index), u64::from(level), u64::from(arena)]
    {
      h = mix64(h ^ part.wrapping_add(0x9E37_79B9_7F4A_7C15));
    }
    u8::try_from(h % 3).expect("three variants fit in u8")
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::StrongholdSite;

  #[test]
  fn r529_five_levels_put_the_deep_hall_90_below_the_plaza() {
    let site = StrongholdSite::new(1, 0, (100, 200), 70);
    assert_eq!(site.levels, 5);
    assert_eq!(site.first_floor(), 54);
    assert_eq!(site.deep_floor(), 70 - 90);
    assert_eq!(site.first_number(), 1);
  }

  #[test]
  fn r531_the_dark_share_rises_with_depth_to_all_of_it_in_the_hall() {
    let site = StrongholdSite::new(1, 0, (0, 0), 70);
    assert_eq!(site.dark_at(70), 0);
    assert_eq!(site.dark_at(site.first_floor() + 7), 0);
    let mut last = 0;
    for y in (site.deep_floor()..70).rev() {
      let share = site.dark_at(y);
      assert!(share >= last, "the share falls at {y}");
      last = share;
    }
    assert_eq!(site.dark_at(site.deep_floor()), 100);
    assert_eq!(site.dark_at(site.last_floor()), 83);
  }

  #[test]
  fn r529_the_sanctuary_axis_is_the_axis_over_eight_rounded_down() {
    let site = StrongholdSite::new(1, 0, (-9, 17), 70);
    assert_eq!(site.sanctuary_axis(), (-2, 2));
  }

  #[test]
  fn r529_arena_variants_are_fixed_by_seed_and_site() {
    let a = StrongholdSite::new(5, 3, (0, 0), 70);
    let b = StrongholdSite::new(5, 3, (50, 50), 80);
    for level in 1..=5 {
      for arena in 0..3 {
        let v = a.arena_variant(level, arena);
        assert!(v < 3);
        assert_eq!(v, b.arena_variant(level, arena));
      }
    }
  }
}
