//! The village of Spec 3.4, planned from the seed of its start (R357).
//!
//! A village is one of five styles (`village_style.rs`). Its footprint is
//! a box of 161 blocks square, centred on the middle column of its
//! candidate chunk, so every piece lies within 80 blocks of the centre
//! [L1077]. The plan is laid out by `village_layout.rs` and its buildings
//! by `village_building.rs`. A village in its abandoned form has its
//! blocks partly turned to cobweb (3.3.1 and 3.4.2, L1119 and L1145).
//!
//! Gaps, each stated in the row of R357: the wooden doors (their doorways
//! are open), the villagers, iron golems, zombie villagers, cats, horses,
//! camels and nitwits (mobs), the armour stand, the fountain variant, the
//! barrels, the job-site blocks, the stairs and logs of the roofs, the
//! trees, the processors of 3.3 (the path to grass and the mossy
//! cobblestone, which are not built), and the terminators of the streets.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, DyeColor};
use haiku_core::{ChunkPos, Rng, CHUNK_WIDTH};

use crate::placement::Placement;
use crate::plan_grid::PlanGrid;
use crate::set_kind::SetKind;
use crate::village_layout::lay_out;
use crate::village_style::VillageStyle;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The footprint of a village, as width, height and depth in blocks
/// (R357).
///
/// The width and depth are the diameter of the distance of 80 blocks
/// [L1077] plus the centre column. The height is APPROX: the spec gives
/// none, so the village has a floor layer, room for a two storey house
/// and the lamp posts, and nothing higher.
pub(crate) const SIZE: [i32; 3] = [161, 9, 161];

/// The middle column of the footprint, on both axes (R357).
pub(crate) const CENTRE: i32 = SIZE[0] / 2;

/// How many chunks apart two village footprints may lie and still meet
/// (R357). Footprints of width 161 meet while their centres are within
/// 160 blocks, which is 10 chunks.
const APART: i32 = SIZE[0] / CHUNK_WIDTH;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of a plains village that `seed` grows (Spec 3.4.1, L1141).
pub(crate) fn plains_grid(seed: u64) -> PlanGrid {
  grow(VillageStyle::Plains, seed)
}

/// The plan of a desert village that `seed` grows (L1038).
pub(crate) fn desert_grid(seed: u64) -> PlanGrid {
  grow(VillageStyle::Desert, seed)
}

/// The plan of a savanna village that `seed` grows (L1039).
pub(crate) fn savanna_grid(seed: u64) -> PlanGrid {
  grow(VillageStyle::Savanna, seed)
}

/// The plan of a snowy village that `seed` grows (L1040).
pub(crate) fn snowy_grid(seed: u64) -> PlanGrid {
  grow(VillageStyle::Snowy, seed)
}

/// The plan of a taiga village that `seed` grows (L1041).
pub(crate) fn taiga_grid(seed: u64) -> PlanGrid {
  grow(VillageStyle::Taiga, seed)
}

/// Grows the plan of a village of `style` from `seed`.
///
/// The first draw says whether the village starts abandoned, at the
/// style's odds (L1145). The layout follows, and an abandoned village is
/// then turned to ruin (R357).
fn grow(style: VillageStyle, seed: u64) -> PlanGrid {
  let mut rng = Rng::new(seed);
  let abandoned = rng.chance(style.abandoned_odds());
  let mut grid = PlanGrid::new(SIZE);
  lay_out(&mut grid, &mut rng, style);
  if abandoned {
    ruin(&mut grid, &mut rng, style);
  }
  grid
}

/// Turns the blocks of an abandoned village to ruin (L1145, 3.3.1).
///
/// A lamp post's lantern is removed. A glass pane becomes cobweb half the
/// time and brown stained glass the rest (L1119). A block the style names
/// becomes cobweb at the style's odds. Chests and every other block stay.
fn ruin(grid: &mut PlanGrid, rng: &mut Rng, style: VillageStyle) {
  grid.for_each_filled(|cell| {
    cell.kind = match cell.kind {
      BlockKind::Lantern => BlockKind::Air,
      BlockKind::GlassPane => {
        if rng.chance(0.5) {
          BlockKind::Cobweb
        } else {
          BlockKind::StainedGlassPane(DyeColor::Brown)
        }
      }
      kind => {
        if rng.chance(style.cobweb_odds(kind)) {
          BlockKind::Cobweb
        } else {
          kind
        }
      }
    };
  });
}

/// Whether the village candidate `k` is refused because an earlier
/// village candidate lies close enough for their footprints to meet
/// (R357).
///
/// An earlier candidate counts whether or not its biome takes a village,
/// since the biome of a candidate far from the region is not read here.
/// APPROX: this can refuse a village that would not meet any other, and
/// it never lets two villages meet.
pub(crate) fn overlaps_earlier(seed: i64, k: ChunkPos) -> bool {
  let Placement::Spread(spread) = SetKind::Villages.placement() else {
    panic!("the village set is a spread set");
  };
  for dz in -APART..=APART {
    for dx in -APART..=APART {
      if dx == 0 && dz == 0 {
        continue;
      }
      let other = ChunkPos::new(k.x + dx, k.z + dz);
      let earlier = (other.x, other.z) < (k.x, k.z);
      if earlier && spread.candidate_at(seed, other).is_some() {
        return true;
      }
    }
  }
  false
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{overlaps_earlier, plains_grid, APART, CENTRE, SIZE};
  use crate::feature_step::FeatureStep;
  use crate::placement::Placement;
  use crate::plan_grid::PlanGrid;
  use crate::set_kind::SetKind;
  use crate::structure_start::StructureStart;
  use crate::structure_starts::{collect_with, write_step};
  use crate::structure_types::STRUCTURE_TYPES;
  use crate::village_style::VillageStyle;
  use haiku_content::{Biome, BlockKind, Content, WoodType};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{ChestLoot, Chunk, ChunkRegion, World};

  /// Whether `loot` is one of the sixteen village tables (R357).
  fn is_village_loot(loot: ChestLoot) -> bool {
    matches!(
      loot,
      ChestLoot::VillagePlainsHouse
        | ChestLoot::VillageDesertHouse
        | ChestLoot::VillageSavannaHouse
        | ChestLoot::VillageSnowyHouse
        | ChestLoot::VillageTaigaHouse
        | ChestLoot::VillageArmorer
        | ChestLoot::VillageButcher
        | ChestLoot::VillageCartographer
        | ChestLoot::VillageFisher
        | ChestLoot::VillageFletcher
        | ChestLoot::VillageMason
        | ChestLoot::VillageShepherd
        | ChestLoot::VillageTannery
        | ChestLoot::VillageTemple
        | ChestLoot::VillageToolsmith
        | ChestLoot::VillageWeaponsmith
    )
  }

  /// The seed of the world the start tests build.
  const SEED: i64 = 7;

  /// The flat ground of the start tests, at Y 64.
  const GROUND: i32 = 64;

  /// How many cells of `grid` hold `kind`.
  fn count_of(grid: &PlanGrid, kind: BlockKind) -> usize {
    let [w, h, d] = SIZE;
    let mut n = 0;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if grid.get(x, y, z).map(|c| c.kind) == Some(kind) {
            n += 1;
          }
        }
      }
    }
    n
  }

  /// The first seed from 1 that starts a plains village abandoned.
  fn abandoned_seed() -> u64 {
    let odds = VillageStyle::Plains.abandoned_odds();
    (1..100_000_u64)
      .find(|&seed| Rng::new(seed).chance(odds))
      .expect("some seed in 100000 starts abandoned")
  }

  #[test]
  fn r357_the_footprint_is_161_by_9_by_161() {
    assert_eq!(SIZE, [161, 9, 161], "80 blocks each way [L1077]");
    assert_eq!(CENTRE, 80, "the centre column");
  }

  #[test]
  fn r357_the_same_seed_gives_the_same_village() {
    assert_eq!(plains_grid(3), plains_grid(3), "same seed, same plan");
  }

  #[test]
  fn r357_a_different_seed_gives_a_different_village() {
    assert_ne!(plains_grid(3), plains_grid(4), "the seed shapes the plan");
  }

  #[test]
  fn r357_a_village_holds_a_bell_and_a_house() {
    let grid = plains_grid(3);
    let centre = grid.get(CENTRE, 1, CENTRE).map(|c| c.kind);
    assert_eq!(centre, Some(BlockKind::Bell), "the meeting bell");
    let walls =
      count_of(&grid, BlockKind::Rock(haiku_content::RockKind::Cobblestone));
    assert!(walls > 0, "a plains house has cobblestone walls");
  }

  #[test]
  fn r357_a_living_village_has_no_cobwebs() {
    let grid = plains_grid(3);
    let doors = count_of(&grid, BlockKind::Fence(WoodType::Oak));
    assert!(doors > 0, "the fences are there");
    assert_eq!(count_of(&grid, BlockKind::Cobweb), 0, "a living village");
  }

  #[test]
  fn r357_every_village_chest_names_a_village_table() {
    let grid = plains_grid(3);
    let [w, h, d] = SIZE;
    let mut chests = 0;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          let Some(cell) = grid.get(x, y, z) else {
            continue;
          };
          if cell.kind == BlockKind::Chest {
            chests += 1;
            let loot = cell.loot.expect("a chest names its loot");
            assert!(
              is_village_loot(loot),
              "{loot:?} is not a village table"
            );
          }
        }
      }
    }
    assert!(chests > 0, "a plains village holds at least one chest");
  }

  #[test]
  fn r357_an_abandoned_village_has_cobwebs_and_no_lanterns() {
    let seed = abandoned_seed();
    let grid = plains_grid(seed);
    assert!(count_of(&grid, BlockKind::Cobweb) > 0, "cobwebs in ruin");
    assert_eq!(count_of(&grid, BlockKind::Lantern), 0, "no lamps");
  }

  #[test]
  fn r357_villages_do_not_meet_their_earlier_neighbours() {
    let Placement::Spread(spread) = SetKind::Villages.placement() else {
      panic!("the village set is a spread set");
    };
    for seed in 0..300_i64 {
      let mut found = Vec::new();
      for z in -12..=12 {
        for x in -12..=12 {
          let k = ChunkPos::new(x, z);
          if spread.candidate_at(seed, k).is_some() {
            found.push(k);
          }
        }
      }
      for (i, a) in found.iter().enumerate() {
        for b in &found[i + 1..] {
          let near =
            (a.x - b.x).abs() <= APART && (a.z - b.z).abs() <= APART;
          if near {
            let later = if (a.x, a.z) < (b.x, b.z) { *b } else { *a };
            assert!(overlaps_earlier(seed, later), "{later:?} seed {seed}");
          }
        }
      }
    }
  }

  /// A region of the nine chunks around `centre`, every cell of `biome`.
  fn region_of(centre: ChunkPos, biome: Biome) -> ChunkRegion {
    let content = Content::get();
    let mut world = World::new(SEED, Rng::new(SEED as u64), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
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
      .take_region(centre)
      .expect("the nine chunks were inserted")
  }

  /// The first seed whose plains village starts at chunk (0, 0), with
  /// plains under every column (R357).
  fn seed_with_village_at_origin() -> i64 {
    let Placement::Spread(spread) = SetKind::Villages.placement() else {
      panic!("the village set is a spread set");
    };
    let k = ChunkPos::new(0, 0);
    let ground = |_: i32, _: i32| GROUND;
    let plains = |_: BlockPos| Some(Biome::Plains);
    for seed in 0..1_000_000_i64 {
      if spread.candidate_at(seed, k).is_none() {
        continue;
      }
      let region = region_of(k, Biome::Plains);
      let starts =
        collect_with(&region, seed, &ground, &plains, &STRUCTURE_TYPES);
      let found = starts
        .iter()
        .any(|s| s.ty.name == "Village, plains" && s.candidate == k);
      if found {
        return seed;
      }
    }
    panic!("no seed in 1000000 starts a plains village at (0, 0)");
  }

  /// The plains village of `seed` at chunk (0, 0), from the start stage.
  fn start_at_origin(
    seed: i64,
    ground: &dyn Fn(i32, i32) -> i32,
  ) -> StructureStart<'static> {
    let plains = |_: BlockPos| Some(Biome::Plains);
    let region = region_of(ChunkPos::new(0, 0), Biome::Plains);
    let starts =
      collect_with(&region, seed, ground, &plains, &STRUCTURE_TYPES);
    starts
      .into_iter()
      .find(|s| s.ty.name == "Village, plains")
      .expect("the seed places a plains village")
  }

  /// Writes the surface step of `seed` into the chunk (0, 0) and returns it.
  fn written(seed: i64, ground: &dyn Fn(i32, i32) -> i32) -> ChunkRegion {
    let plains = |_: BlockPos| Some(Biome::Plains);
    let mut region = region_of(ChunkPos::new(0, 0), Biome::Plains);
    let starts =
      collect_with(&region, seed, ground, &plains, &STRUCTURE_TYPES);
    write_step(&mut region, &starts, FeatureStep::SurfaceStructures, ground);
    region
  }

  #[test]
  fn r357_a_village_places_its_meeting_point_and_a_house() {
    let seed = seed_with_village_at_origin();
    let ground = |_: i32, _: i32| GROUND;
    let start = start_at_origin(seed, &ground);
    let grid = plains_grid(start.plan);
    let centre = grid.get(CENTRE, 1, CENTRE).map(|c| c.kind);
    assert_eq!(centre, Some(BlockKind::Bell), "the meeting bell");
    let walls = (0..SIZE[0])
      .flat_map(|x| (0..SIZE[2]).map(move |z| (x, z)))
      .filter(|&(x, z)| {
        let cell = grid.get(x, 1, z).map(|c| c.kind);
        cell == Some(BlockKind::Rock(haiku_content::RockKind::Cobblestone))
      })
      .count();
    assert!(walls > 0, "a house wall stands at the first layer");
  }

  #[test]
  fn r357_a_village_writes_its_bell_at_the_centre_column() {
    let seed = seed_with_village_at_origin();
    let ground = |_: i32, _: i32| GROUND;
    let region = written(seed, &ground);
    let bell = BlockPos::new(8, GROUND + 1, 8);
    let want = region.content().blocks.default_state(BlockKind::Bell);
    assert_eq!(region.block(bell), want, "the bell is in chunk (0, 0)");
  }

  #[test]
  fn r357_a_village_is_placed_only_in_its_biome() {
    let seed = seed_with_village_at_origin();
    let ground = |_: i32, _: i32| GROUND;
    let desert = |_: BlockPos| Some(Biome::Desert);
    let region = region_of(ChunkPos::new(0, 0), Biome::Desert);
    let starts =
      collect_with(&region, seed, &ground, &desert, &STRUCTURE_TYPES);
    let plains = starts.iter().any(|s| s.ty.name == "Village, plains");
    assert!(!plains, "a plains village was placed in the desert");
    let desert_village =
      starts.iter().any(|s| s.ty.name == "Village, desert");
    assert!(
      desert_village,
      "the same candidate takes the desert village"
    );
  }

  #[test]
  fn r357_the_same_seed_gives_the_same_start() {
    let seed = seed_with_village_at_origin();
    let ground = |_: i32, _: i32| GROUND;
    let first = start_at_origin(seed, &ground);
    let again = start_at_origin(seed, &ground);
    assert_eq!(first, again, "the same start");
    assert_eq!(plains_grid(first.plan), plains_grid(again.plan));
  }

  #[test]
  fn r357_the_thin_beard_fills_under_a_low_floor() {
    let seed = seed_with_village_at_origin();
    let low = |x: i32, _: i32| if x > 8 { 60 } else { GROUND };
    let region = written(seed, &low);
    let dirt = region.content().blocks.default_state(BlockKind::Dirt);
    let street = BlockPos::new(13, GROUND, 8);
    let under = BlockPos::new(13, GROUND - 1, 8);
    assert_eq!(region.block(under), dirt, "dirt under the street");
    let path = region.content().blocks.default_state(BlockKind::DirtPath);
    assert_eq!(region.block(street), path, "the street keeps its floor");
  }

  #[test]
  fn r357_the_thin_beard_cuts_a_high_ground_to_the_floor() {
    let seed = seed_with_village_at_origin();
    let high = |x: i32, _: i32| if x > 8 { 70 } else { GROUND };
    let region = written(seed, &high);
    let air = region.content().blocks.default_state(BlockKind::Air);
    let above = BlockPos::new(13, GROUND + 2, 8);
    assert_eq!(region.block(above), air, "the hill is cut to the floor");
  }

  #[test]
  fn r357_a_village_is_centred_on_its_candidate() {
    let seed = seed_with_village_at_origin();
    let ground = |_: i32, _: i32| GROUND;
    let start = start_at_origin(seed, &ground);
    assert_eq!(start.origin.x + CENTRE, 8, "the middle of chunk (0, 0)");
    assert_eq!(start.origin.z + CENTRE, 8, "the middle of chunk (0, 0)");
  }

  #[test]
  fn r357_a_village_five_chunks_away_is_read_from_its_candidate() {
    let Placement::Spread(spread) = SetKind::Villages.placement() else {
      panic!("the village set is a spread set");
    };
    let far = ChunkPos::new(5, 0);
    let plains = |_: BlockPos| Some(Biome::Plains);
    let ground = |_: i32, _: i32| GROUND;
    let region = region_of(ChunkPos::new(0, 0), Biome::Plains);
    for seed in 0..1_000_000_i64 {
      if spread.candidate_at(seed, far).is_none() {
        continue;
      }
      let starts =
        collect_with(&region, seed, &ground, &plains, &STRUCTURE_TYPES);
      if starts.iter().any(|s| s.candidate == far) {
        return;
      }
    }
    panic!("no seed in 1000000 reads a village from chunk (5, 0)");
  }

  #[test]
  fn r357_a_village_six_chunks_away_does_not_reach_the_centre() {
    let Placement::Spread(spread) = SetKind::Villages.placement() else {
      panic!("the village set is a spread set");
    };
    let far = ChunkPos::new(6, 0);
    let plains = |_: BlockPos| Some(Biome::Plains);
    let ground = |_: i32, _: i32| GROUND;
    let region = region_of(ChunkPos::new(0, 0), Biome::Plains);
    for seed in 0..1_000_000_i64 {
      if spread.candidate_at(seed, far).is_none() {
        continue;
      }
      let starts =
        collect_with(&region, seed, &ground, &plains, &STRUCTURE_TYPES);
      let read = starts.iter().any(|s| s.candidate == far);
      assert!(!read, "a village at (6, 0) reaches the centre, seed {seed}");
      return;
    }
    panic!("no seed in 1000000 has a candidate at (6, 0)");
  }
}
