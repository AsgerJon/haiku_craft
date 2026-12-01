//! StructureSet: random-spread candidates of a structure set (Spec 3.1.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Biome;
use haiku_core::{BlockPos, ChunkPos, Rng};
use haiku_world::ChunkRegion;

use crate::spread::Spread;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Spacing of the igloo regions, in chunks (Spec 3.1.2, L985).
pub(crate) const IGLOO_SPACING: i32 = 32;

/// Separation of the igloo candidates, in chunks (Spec 3.1.2, L985).
pub(crate) const IGLOO_SEPARATION: i32 = 8;

/// Salt of the igloo candidate stream (architecture 4.9, own value).
pub(crate) const IGLOO_SALT: u64 = 50_000;

/// Biomes an igloo may occupy (Spec 3.1.3, L1014; Spec 3.14.4, L1371).
///
/// L1014 names Snowy Taiga, Snowy Plains and Snowy Slopes. Ice Spikes
/// and Frozen Peaks are not named by L1014, so they are not listed.
pub(crate) const IGLOO_BIOMES: [Biome; 3] =
  [Biome::SnowyTaiga, Biome::SnowyPlains, Biome::SnowySlopes];

/// The igloo structure set: random spread with no frequency (L985).
pub(crate) const IGLOO: StructureSet =
  StructureSet::new(IGLOO_SPACING, IGLOO_SEPARATION, IGLOO_SALT);

/// Offset of the frequency roll from a set's salt (R351, own value).
pub(crate) const FREQUENCY_STREAM: u64 = 1;

/// Offset of the type choice and footprint stream from a set's salt (R351,
/// own value).
pub(crate) const TYPE_STREAM: u64 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A structure set placed by random spread (Spec 3.1.2, L964).
///
/// The world is cut into square regions of `spacing` chunks, and each
/// region holds one candidate chunk chosen from the world seed, the
/// region index and `salt`. A frequency below 1 then keeps each candidate
/// only with that probability (L973).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StructureSet {
  /// Width of one region in chunks (Spec 3.1.2, L964).
  spacing: i32,
  /// Guaranteed gap in chunks between candidates of neighbouring
  /// regions (Spec 3.1.2, L964).
  separation: i32,
  /// Salt of the candidate stream of this set (architecture 4.9).
  salt: u64,
  /// How the candidate is offset inside the free span (Spec 3.1.2, L964).
  spread: Spread,
  /// Chance that a candidate is kept, from 0 to 1 (Spec 3.1.2, L973).
  frequency: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StructureSet {
  /// A uniform set with the given spacing, separation and seed offset.
  ///
  /// # Panics
  ///
  /// When `spacing` is not positive, `separation` is negative, or
  /// `separation` is not below `spacing`, since the candidate offset
  /// would then have no values (Spec 3.1.2, L964).
  pub(crate) const fn new(
    spacing: i32,
    separation: i32,
    salt: u64,
  ) -> StructureSet {
    assert!(spacing > 0, "spacing must be positive");
    assert!(separation >= 0, "separation must not be negative");
    assert!(separation < spacing, "separation must be below spacing");
    StructureSet {
      spacing,
      separation,
      salt,
      spread: Spread::Uniform,
      frequency: 1.0,
    }
  }

  /// This set with the candidate offset drawn by `spread` (Spec 3.1.2).
  pub(crate) const fn with_spread(self, spread: Spread) -> StructureSet {
    StructureSet { spread, ..self }
  }

  /// This set with a frequency of `frequency` (Spec 3.1.2, L973).
  ///
  /// # Panics
  ///
  /// When `frequency` is not above 0 and at most 1.
  pub(crate) fn with_frequency(self, frequency: f64) -> StructureSet {
    assert!(
      frequency > 0.0 && frequency <= 1.0,
      "frequency must be in (0, 1], got {frequency}"
    );
    StructureSet { frequency, ..self }
  }

  /// The index of the region that holds chunk `pos` (Spec 3.1.2, L964).
  ///
  /// Regions tile the chunk grid with no gaps, negative indices too.
  pub(crate) fn region_of(&self, pos: ChunkPos) -> ChunkPos {
    ChunkPos::new(
      pos.x.div_euclid(self.spacing),
      pos.z.div_euclid(self.spacing),
    )
  }

  /// The candidate chunk of region `region` for `world_seed` (L964).
  ///
  /// Each axis takes an offset from the region corner, from 0 up to the
  /// spacing minus the separation, exclusive, shaped by the set's spread.
  /// The x offset is drawn first, then the z offset.
  ///
  /// # Panics
  ///
  /// When the candidate chunk leaves the `i32` range.
  pub(crate) fn candidate(
    &self,
    world_seed: i64,
    region: ChunkPos,
  ) -> ChunkPos {
    let mut rng = Rng::for_chunk(world_seed, self.salt, region);
    let span = u32::try_from(self.spacing - self.separation)
      .expect("the constructor keeps spacing above separation");
    let dx = offset_i32(self.spread.draw(&mut rng, span));
    let dz = offset_i32(self.spread.draw(&mut rng, span));
    let x = region
      .x
      .checked_mul(self.spacing)
      .and_then(|corner| corner.checked_add(dx))
      .expect("candidate chunk leaves the i32 range");
    let z = region
      .z
      .checked_mul(self.spacing)
      .and_then(|corner| corner.checked_add(dz))
      .expect("candidate chunk leaves the i32 range");
    ChunkPos::new(x, z)
  }

  /// `Some(pos)` when `pos` is the candidate of its region (L964).
  ///
  /// Returns `None` when the region's candidate lies in another chunk.
  pub(crate) fn candidate_at(
    &self,
    world_seed: i64,
    pos: ChunkPos,
  ) -> Option<ChunkPos> {
    let region = self.region_of(pos);
    let candidate = self.candidate(world_seed, region);
    (candidate == pos).then_some(candidate)
  }

  /// Whether the frequency roll keeps candidate `pos` (Spec 3.1.2, L973).
  ///
  /// The roll is a deterministic draw per chunk. A frequency of 1 keeps
  /// every candidate and takes no draw.
  pub(crate) fn passes_frequency(
    &self,
    world_seed: i64,
    pos: ChunkPos,
  ) -> bool {
    if self.frequency >= 1.0 {
      return true;
    }
    let salt = self.salt + FREQUENCY_STREAM;
    Rng::for_chunk(world_seed, salt, pos).chance(self.frequency)
  }
}

/// Whether the biome at `at` is one of `allowed` (Spec 3.1.3, L1014).
///
/// Reads the biome through `ChunkRegion::biome`, the same lookup that
/// the tree placement uses.
///
/// # Panics
///
/// When `at` lies outside `region`.
pub(crate) fn biome_allowed(
  region: &ChunkRegion,
  at: BlockPos,
  allowed: &[Biome],
) -> bool {
  allowed.contains(&region.biome(at))
}

/// Converts a `below` draw, which is under an `i32` span, to `i32`.
fn offset_i32(draw: u32) -> i32 {
  i32::try_from(draw).expect("a draw below an i32 span fits in i32")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{biome_allowed, StructureSet, IGLOO, IGLOO_BIOMES};
  use crate::spread::Spread;
  use haiku_content::{Biome, Content};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, ChunkRegion, World};

  /// Region indices from -`half` up to `half` - 1 on both axes.
  fn regions(half: i32) -> Vec<ChunkPos> {
    let mut out = Vec::new();
    for z in -half..half {
      for x in -half..half {
        out.push(ChunkPos::new(x, z));
      }
    }
    out
  }

  /// A region of the given biome in every cell of its nine chunks.
  fn region_of_biome(biome: Biome) -> ChunkRegion {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(dx, dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for cz in 0..4 {
          for cx in 0..4 {
            chunk.set_biome(cx, cz, biome);
          }
        }
        world.insert_chunk(chunk);
      }
    }
    world
      .take_region(ChunkPos::new(0, 0))
      .expect("the nine chunks were inserted")
  }

  #[test]
  fn same_seed_and_chunk_give_the_same_candidate() {
    let set = IGLOO;
    for z in -40..40 {
      for x in -40..40 {
        let pos = ChunkPos::new(x, z);
        assert_eq!(set.candidate_at(7, pos), set.candidate_at(7, pos));
      }
    }
    for region in regions(4) {
      assert_eq!(set.candidate(7, region), set.candidate(7, region));
    }
  }

  #[test]
  fn every_region_holds_exactly_one_candidate() {
    let set = IGLOO;
    for region in regions(4) {
      let mut count = 0;
      for dz in 0..set.spacing {
        for dx in 0..set.spacing {
          let x = region.x * set.spacing + dx;
          let z = region.z * set.spacing + dz;
          if set.candidate_at(7, ChunkPos::new(x, z)).is_some() {
            count += 1;
          }
        }
      }
      assert_eq!(count, 1, "region {region:?} holds {count} candidates");
    }
  }

  #[test]
  fn candidate_offset_is_below_spacing_minus_separation() {
    let set = IGLOO;
    let reach = set.spacing - set.separation;
    for region in regions(4) {
      let c = set.candidate(7, region);
      let dx = c.x - region.x * set.spacing;
      let dz = c.z - region.z * set.spacing;
      assert!((0..reach).contains(&dx), "x offset {dx} in {region:?}");
      assert!((0..reach).contains(&dz), "z offset {dz} in {region:?}");
    }
  }

  #[test]
  fn candidate_stays_in_its_own_region() {
    let set = IGLOO;
    for region in regions(4) {
      let c = set.candidate(7, region);
      assert_eq!(set.region_of(c), region, "candidate of {region:?}");
    }
  }

  #[test]
  fn different_seeds_move_some_candidate() {
    let set = IGLOO;
    let moved = regions(4)
      .into_iter()
      .any(|r| set.candidate(1, r) != set.candidate(2, r));
    assert!(moved, "seeds 1 and 2 gave the same candidate everywhere");
  }

  #[test]
  fn new_accepts_the_igloo_values() {
    let set = StructureSet::new(32, 8, 1);
    assert_eq!(set.spacing, 32);
    assert_eq!(set.separation, 8);
    assert_eq!(set.salt, 1);
  }

  #[test]
  fn igloo_gate_accepts_snowy_plains_and_rejects_plains() {
    let at = BlockPos::new(0, 64, 0);
    let snowy = region_of_biome(Biome::SnowyPlains);
    let plains = region_of_biome(Biome::Plains);
    assert!(biome_allowed(&snowy, at, &IGLOO_BIOMES));
    assert!(!biome_allowed(&plains, at, &IGLOO_BIOMES));
  }

  #[test]
  fn igloo_gate_accepts_snowy_taiga_and_snowy_slopes() {
    let at = BlockPos::new(0, 64, 0);
    let taiga = region_of_biome(Biome::SnowyTaiga);
    let slopes = region_of_biome(Biome::SnowySlopes);
    assert!(biome_allowed(&taiga, at, &IGLOO_BIOMES));
    assert!(biome_allowed(&slopes, at, &IGLOO_BIOMES));
  }

  #[test]
  fn spec_3_1_3_igloo_biomes_are_the_snowy_names_of_l1014() {
    assert_eq!(IGLOO_BIOMES.len(), 3);
    assert!(IGLOO_BIOMES.contains(&Biome::SnowyTaiga));
    assert!(IGLOO_BIOMES.contains(&Biome::SnowyPlains));
    assert!(IGLOO_BIOMES.contains(&Biome::SnowySlopes));
    assert!(!IGLOO_BIOMES.contains(&Biome::IceSpikes));
    assert!(!IGLOO_BIOMES.contains(&Biome::FrozenPeaks));
  }

  #[test]
  fn r351_triangular_candidates_stay_in_their_region() {
    let set =
      StructureSet::new(80, 20, 60_000).with_spread(Spread::Triangular);
    for region in regions(4) {
      let c = set.candidate(7, region);
      assert_eq!(set.region_of(c), region, "candidate of {region:?}");
      let dx = c.x - region.x * set.spacing;
      assert!((0..60).contains(&dx), "x offset {dx} in {region:?}");
    }
  }

  #[test]
  fn r351_frequency_places_fewer_than_spacing_alone() {
    let set = StructureSet::new(32, 8, 60_000).with_frequency(0.2);
    let mut candidates = 0;
    let mut kept = 0;
    for region in regions(8) {
      let c = set.candidate(7, region);
      candidates += 1;
      if set.passes_frequency(7, c) {
        kept += 1;
      }
    }
    assert_eq!(candidates, 256, "one candidate per region");
    assert!(kept > 0, "a 0.2 frequency kept no candidate");
    assert!(kept < candidates, "the frequency kept every candidate");
  }

  #[test]
  fn r351_frequency_of_one_keeps_every_candidate() {
    let set = StructureSet::new(32, 8, 60_000);
    for region in regions(4) {
      let c = set.candidate(7, region);
      assert!(set.passes_frequency(7, c), "candidate {c:?} dropped");
    }
  }

  #[test]
  fn r351_frequency_roll_is_deterministic_per_seed_and_chunk() {
    let set = StructureSet::new(32, 8, 60_000).with_frequency(0.5);
    for z in -20..20 {
      for x in -20..20 {
        let pos = ChunkPos::new(x, z);
        let first = set.passes_frequency(9, pos);
        assert_eq!(first, set.passes_frequency(9, pos), "at {pos:?}");
      }
    }
  }

  #[test]
  #[should_panic(expected = "frequency must be in (0, 1]")]
  fn r351_frequency_above_one_is_refused() {
    StructureSet::new(32, 8, 60_000).with_frequency(1.5);
  }
}
