//! StrongholdWriter: writes the cells of a stronghold plan or a sanctuary
//! plan that lie in one chunk (design 7.2, 14.3; R531).
//!
//! The stronghold is "built last": a chunk writes it after its caves,
//! lakes, ores and other structures, and it replaces whatever lies in
//! its cells, so nothing natural opens into it. A start is a pure
//! function of the seed, so every chunk that the box of a site meets
//! writes its own columns of the same plan, whatever the order of the
//! chunks (R351).
//!
//! What a chunk writes:
//!
//! 1. The clear of the plaza: every cell of the plan's `PlazaClear` box
//!    in the chunk's columns becomes air, from the top of the box down,
//!    which cuts the ground and the trees above the plaza (7.2). The
//!    plaza is filled from below by the plan itself, whose mass of
//!    unbreakable cells reaches up to the paving whatever the natural
//!    ground was.
//! 2. The cells of the plan's ordered fills, clipped to the chunk and
//!    painted into a scratch table, so that a later fill wins; then each
//!    cell that the plan claims is written as the block of its role.
//! 3. The cells of the tower over the plan's table, up to the top layer of
//!    the world (R627). They are in no table: the writer asks the tower for
//!    the role of each cell of its box in the chunk's columns, air included,
//!    and writes the block where another one stands.
//!
//! The plan claims every cell of the underground box, air included, and
//! every cell of the plaza's columns from the paving up, air included.
//! It claims a cell outside these only when the cell has a role other
//! than air: the plan's box is wider than the plaza (59 by 59 and 24
//! high), and its air above the three outer layers of the mass is no
//! claim on the natural ground there. A sanctuary claims all its box.
//!
//! Cost, measured by `r531_the_cost_of_the_worst_chunk` and
//! `r531_the_cost_of_building_a_plan` on the build machine (the workspace
//! test profile, opt-level 1 for this crate and 3 for the dependencies):
//! the worst chunk of a stronghold, one lying whole inside the 59 by 59
//! box and under the plaza, writes 30,208 cells, and the first write into
//! an empty chunk takes about 1.7 ms (about 55 ns a cell), against the 4
//! ms of the decoration budget; the same chunk written again takes 1.4
//! ms. A chunk at the edge writes fewer. The plan of a site is built
//! once, in about 46 ms (the lamp pass is most of it), and the sanctuary
//! plan in about 4 ms; `site_book.rs` keeps the last few.
//!
//! After R541 (interiors, relief, stepped ceilings, sight lines of a
//! standing eye, unlit braziers, rims) the same two tests give, on the
//! build machine with its load at 20 or more, at best: the worst chunk
//! 30,208 cells, first write 1.70 ms and again 1.40 ms (as before: the
//! writer is the same code over the same number of cells, and a loaded
//! machine shows 2.7 and 2.3 ms), the plan about 63 ms and the sanctuary
//! plan 4 ms. The passes of R541 add some 17 ms to the once-only plan.
//!
//! After R544 (flights one block higher, the lamps of the central zones
//! of the arenas) the writer is the same code over the same cells: the
//! worst chunk still writes 30,208 cells, and it takes 1.56 ms the first
//! time and 1.28 ms again on the build machine under the load of three
//! other builds (`r531_the_cost_of_the_worst_chunk`). The central lamps
//! are floor blocks of another kind, so they cost no cell. The plan
//! takes about 90 ms (`r544_the_cost_of_the_lamps_and_of_the_writer`
//! and `r531_the_cost_of_building_a_plan`): the central pass adds some
//! 25 ms to the once-only plan, and the sanctuary plan stays at 4 ms.
//!
//! After R627 the plan's table is as large as before. A chunk that lies
//! whole under the tower asks for the roles of 256 columns of some 225 rows
//! more, of which it writes some 14,000 blocks; the box of the tower meets
//! nine to sixteen chunks. NOT MEASURED YET: read the figures of
//! `r531_the_cost_of_the_worst_chunk` and `r627_the_cost_of_the_tall_rows`
//! on the build machine and write them here.
//!
//! Chests that another structure recorded as pending in a claimed cell
//! are dropped: the cell is no longer a chest.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockStateId, Content};
use haiku_core::{BlockPos, DimensionHeights, CHUNK_WIDTH};
use haiku_world::ChunkRegion;

use crate::cell_box::CellBox;
use crate::plan_part::PlanPart;
use crate::role_grid::RoleGrid;
use crate::site_fit::PLAZA_HALF;
use crate::stronghold_blocks::StrongholdBlocks;
use crate::stronghold_plan::StrongholdPlan;
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The writer of stronghold and sanctuary cells, with its block table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StrongholdWriter {
  /// The blocks of the roles.
  blocks: StrongholdBlocks,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StrongholdWriter {
  /// A writer whose blocks resolve against `content`.
  pub(crate) fn new(content: &Content) -> StrongholdWriter {
    StrongholdWriter {
      blocks: StrongholdBlocks::new(content),
    }
  }

  /// The blocks of the roles, for the towers that are raised (R627).
  pub(crate) fn blocks(&self) -> &StrongholdBlocks {
    &self.blocks
  }

  /// Writes the cells of `plan` that lie in the centre chunk of
  /// `region`, and returns how many cells it wrote.
  ///
  /// `heights` is the height range of the region's dimension: cells
  /// above or below it are not written, and the underground of a
  /// stronghold must lie inside it.
  ///
  /// # Panics
  ///
  /// When the claimed cells of the plan reach below the bottom of the
  /// dimension.
  pub(crate) fn write(
    &self,
    region: &mut ChunkRegion,
    plan: &StrongholdPlan,
    heights: DimensionHeights,
  ) -> usize {
    let centre = region.center();
    let (x0, z0) = (centre.min_block_x(), centre.min_block_z());
    let bounds = plan.bounds();
    assert!(
      bounds.lo[1] >= heights.min_y,
      "the plan reaches below the bottom of the world: {bounds:?}"
    );
    let columns = CellBox::new(
      [x0, bounds.lo[1], z0],
      [
        x0 + CHUNK_WIDTH - 1,
        bounds.hi[1].min(heights.max_y()),
        z0 + CHUNK_WIDTH - 1,
      ],
    );
    let Some(area) = bounds.clip(&columns) else {
      return 0;
    };
    let claim = Claim::of(plan);
    let seed = plan.site().seed;
    let mut written = 0;
    if !plan.is_sanctuary() {
      written += self.clear_plaza(region, plan, &columns, heights);
    }
    let mut table = RoleGrid::new(area, StrongholdRole::Air);
    for fill in plan.fills() {
      if let Some(part) = fill.area.clip(&area) {
        table.paint(&part, fill.role);
      }
    }
    for z in area.lo[2]..=area.hi[2] {
      for x in area.lo[0]..=area.hi[0] {
        for y in area.lo[1]..=area.hi[1] {
          let p = BlockPos::new(x, y, z);
          let role = table.get(p).expect("inside the scratch table");
          if role == StrongholdRole::Air && !claim.holds(p) {
            continue;
          }
          let share = share_of(plan, role, y);
          let state = self.blocks.state(role, p, seed, share);
          region.set_block(p, state);
          written += 1;
        }
      }
    }
    written += self.write_tower(region, plan, &columns);
    drop_pending(region, &claim, &columns);
    written
  }

  /// Writes the cells of the tower that lie over the plan's table and in
  /// `columns`, the columns of this chunk, and returns how many blocks it
  /// changed (R627). Whatever stands in the tower's box and is no part of it
  /// becomes air, as over the plaza.
  fn write_tower(
    &self,
    region: &mut ChunkRegion,
    plan: &StrongholdPlan,
    columns: &CellBox,
  ) -> usize {
    let (Some(tower), Some(over)) = (plan.tower(), plan.tower_over()) else {
      return 0;
    };
    let tall = CellBox::new(
      [columns.lo[0], over.lo[1], columns.lo[2]],
      [columns.hi[0], over.hi[1], columns.hi[2]],
    );
    let Some(area) = over.clip(&tall) else {
      return 0;
    };
    let seed = plan.site().seed;
    let mut written = 0;
    for p in area.cells() {
      let role = tower.role_at(p).expect("a cell of the tower's box");
      let share = share_of(plan, role, p.y);
      let state = self.blocks.state(role, p, seed, share);
      if region.block(p) != state {
        region.set_block(p, state);
        written += 1;
      }
    }
    written
  }

  /// Cuts the plaza's columns in this chunk from the top of the plan's
  /// clear box down to the plaza: every non-air cell becomes air.
  /// Returns the number of cells cut.
  fn clear_plaza(
    &self,
    region: &mut ChunkRegion,
    plan: &StrongholdPlan,
    columns: &CellBox,
    heights: DimensionHeights,
  ) -> usize {
    let clear = plan
      .boxes_of(PlanPart::PlazaClear)
      .next()
      .expect("every stronghold plan names its clear box")
      .area;
    let (lo, hi) = (clear.lo[1], clear.hi[1].min(heights.max_y()));
    let mut cut = 0;
    let wide = |a: usize| {
      clear.lo[a].max(columns.lo[a])..=clear.hi[a].min(columns.hi[a])
    };
    for z in wide(2) {
      for x in wide(0) {
        for y in (lo..=hi).rev() {
          let p = BlockPos::new(x, y, z);
          if region.block(p) != BlockStateId::AIR {
            region.set_block(p, BlockStateId::AIR);
            cut += 1;
          }
        }
      }
    }
    cut
  }
}

/// What the height `y` adds to a role that has no share of its own, in
/// percent: of dark brick for a stair (R531), of worn brick for the tower
/// (R627), see `StrongholdBlocks::state`.
pub(crate) fn share_of(
  plan: &StrongholdPlan,
  role: StrongholdRole,
  y: i32,
) -> u8 {
  match role {
    StrongholdRole::Stair { .. } if plan.is_sanctuary() => 100,
    StrongholdRole::Stair { .. } => plan.site().dark_at(y),
    StrongholdRole::Brick => plan.tower().map_or(0, |t| t.worn_at(y)),
    _ => 0,
  }
}

/// The cells of a plan that it claims even where the role is air.
struct Claim {
  /// The underground box, claimed whole, if there is one.
  under: Option<CellBox>,
  /// The columns of the plaza, from the paving up, if there is one.
  plaza: Option<CellBox>,
  /// Whether every cell of the plan is claimed (the sanctuary).
  all: bool,
}

impl Claim {
  /// The claim of `plan`.
  fn of(plan: &StrongholdPlan) -> Claim {
    if plan.is_sanctuary() {
      return Claim {
        under: None,
        plaza: None,
        all: true,
      };
    }
    let site = plan.site();
    let (ax, az) = site.axis;
    Claim {
      under: Some(site.underground_box()),
      plaza: Some(CellBox::new(
        [ax - PLAZA_HALF, site.g - 1, az - PLAZA_HALF],
        [ax + PLAZA_HALF, i32::MAX, az + PLAZA_HALF],
      )),
      all: false,
    }
  }

  /// Whether the plan claims the cell `p` whatever its role.
  fn holds(&self, p: BlockPos) -> bool {
    self.all
      || self.under.is_some_and(|b| b.contains(p))
      || self.plaza.is_some_and(|b| b.contains(p))
  }
}

/// Drops the pending chests and arrow fills that stand in a claimed cell
/// of this chunk: another structure recorded them, and the cell now holds
/// the stronghold's block.
fn drop_pending(
  region: &mut ChunkRegion,
  claim: &Claim,
  columns: &CellBox,
) {
  let held = |p: BlockPos| {
    p.x >= columns.lo[0]
      && p.x <= columns.hi[0]
      && p.z >= columns.lo[2]
      && p.z <= columns.hi[2]
      && claim.holds(p)
  };
  for (p, loot) in region.take_pending_chests() {
    if !held(p) {
      region.push_pending_chest(p, loot);
    }
  }
  for (p, fill) in region.take_pending_arrows() {
    if !held(p) {
      region.push_pending_arrows(p, fill);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::time::Instant;

  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{
    BlockPos, ChunkPos, DimensionHeights, DimensionType, Rng, CHUNK_WIDTH,
  };
  use haiku_world::{Chunk, ChestLoot, ChunkRegion, World};

  use super::{Claim, StrongholdWriter};
  use crate::cell_box::CellBox;
  use crate::plan_part::PlanPart;
  use crate::stronghold_plan::StrongholdPlan;
  use crate::stronghold_role::StrongholdRole;
  use crate::stronghold_site::StrongholdSite;

  /// The site of the tests: the axis lies at (8, 8), so chunk (0, 0) lies
  /// whole inside the box and the plaza, and chunk (2, 0) only in part.
  fn site() -> StrongholdSite {
    StrongholdSite::new(1, 0, (8, 8), 70)
  }

  /// A region of empty Overworld chunks around `centre`.
  fn region(centre: ChunkPos) -> ChunkRegion {
    let c = Content::get();
    let mut world =
      World::new_in(DimensionType::OVERWORLD, 1, Rng::new(1), c);
    for dx in -1..=1 {
      for dz in -1..=1 {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
        world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
      }
    }
    world.take_region(centre).expect("nine chunks are loaded")
  }

  #[test]
  fn r531_a_stronghold_claims_its_box_and_its_plaza_only() {
    let site = StrongholdSite::new(1, 0, (0, 0), 70);
    let plan = StrongholdPlan::stronghold(&site);
    let claim = Claim::of(&plan);
    assert!(claim.holds(BlockPos::new(29, 68, 29)), "the mass corner");
    assert!(claim.holds(BlockPos::new(26, 90, -26)), "over the plaza");
    assert!(!claim.holds(BlockPos::new(28, 69, 0)), "beside the plaza");
    assert!(!claim.holds(BlockPos::new(30, 40, 0)), "outside the mass");
  }

  #[test]
  fn r531_a_sanctuary_claims_every_cell_of_its_box() {
    let site = StrongholdSite::new(1, 0, (0, 0), 70);
    let plan = StrongholdPlan::sanctuary(&site);
    let claim = Claim::of(&plan);
    for p in plan.bounds().cells().step_by(997) {
      assert!(claim.holds(p), "{p:?}");
    }
  }

  #[test]
  fn r531_the_cost_of_the_worst_chunk() {
    // Chunk (0, 0) lies whole inside the 59 by 59 box and under the
    // plaza, so it writes the most cells of any chunk of a stronghold:
    // 16 by 16 columns, 94 cells of the underground and the 26 cells of
    // the plaza's air. The figure measured on the build machine is in the
    // module's doc comment; the bound here is loose, since the machine is
    // shared.
    let writer = StrongholdWriter::new(Content::get());
    let plan = StrongholdPlan::stronghold(&site());
    let mut region = region(ChunkPos::new(0, 0));
    // The first write changes every cell of the empty chunk, so it is the
    // dear one; the later writes find the same states and cost less.
    let start = Instant::now();
    let written =
      writer.write(&mut region, &plan, DimensionHeights::OVERWORLD);
    let first = start.elapsed().as_micros();
    let start = Instant::now();
    writer.write(&mut region, &plan, DimensionHeights::OVERWORLD);
    let again = start.elapsed().as_micros();
    println!("{written} cells: first {first} us, again {again} us");
    assert!(written > 28_000, "only {written} cells");
    assert!(first < 60_000, "the worst chunk took {first} microseconds");
  }

  #[test]
  fn r531_the_cost_of_building_a_plan() {
    // The first chunk of a site builds its plan, which the cache then
    // keeps (site_book.rs): the table of 59 by 59 by 115 roles, its fills
    // and the lamp pass. It happens once for every site a player meets.
    let start = Instant::now();
    let stronghold = StrongholdPlan::stronghold(&site());
    let one = start.elapsed().as_millis();
    let start = Instant::now();
    let sanctuary = StrongholdPlan::sanctuary(&site());
    let two = start.elapsed().as_millis();
    println!("plan {one} ms, sanctuary plan {two} ms");
    assert!(stronghold.fills().len() > 100 && sanctuary.fills().len() > 20);
    assert!(one < 2_000 && two < 2_000, "{one} ms and {two} ms");
  }

  #[test]
  fn r531_writing_a_chunk_twice_gives_the_same_blocks() {
    let writer = StrongholdWriter::new(Content::get());
    let plan = StrongholdPlan::stronghold(&site());
    let mut region = region(ChunkPos::new(0, 0));
    writer.write(&mut region, &plan, DimensionHeights::OVERWORLD);
    let first: Vec<_> = (0..CHUNK_WIDTH)
      .map(|x| region.block(BlockPos::new(x, 50, 8)))
      .collect();
    writer.write(&mut region, &plan, DimensionHeights::OVERWORLD);
    let again: Vec<_> = (0..CHUNK_WIDTH)
      .map(|x| region.block(BlockPos::new(x, 50, 8)))
      .collect();
    assert_eq!(first, again);
  }

  #[test]
  fn r531_the_claim_replaces_foreign_blocks_and_leaves_the_rest() {
    // Granite stands in every cell of chunk (2, 0), as another structure
    // would leave it (not cobblestone, which the Night's arenas are
    // dressed in, R541): the cells the plan claims take the plan's
    // blocks, and the cells it does not claim keep the stone.
    let writer = StrongholdWriter::new(Content::get());
    let plan = StrongholdPlan::stronghold(&site());
    let c = Content::get();
    let rock = BlockKind::Rock(RockKind::Granite);
    let foreign = c.blocks.default_state(rock);
    let mut region = region(ChunkPos::new(2, 0));
    let area = CellBox::new([32, 20, 0], [47, 100, 15]);
    for p in area.cells() {
      region.set_block(p, foreign);
    }
    writer.write(&mut region, &plan, DimensionHeights::OVERWORLD);
    let claim = Claim::of(&plan);
    let clear = plan
      .boxes_of(PlanPart::PlazaClear)
      .next()
      .expect("a clear box")
      .area;
    let (mut replaced, mut kept) = (0, 0);
    for p in area.cells() {
      let role = plan.role_at(p);
      let claimed = role
        .is_some_and(|r| r != StrongholdRole::Air || claim.holds(p))
        || clear.contains(p);
      if claimed {
        replaced += 1;
        assert_ne!(region.block(p), foreign, "{p:?} is still foreign");
      } else {
        kept += 1;
        assert_eq!(region.block(p), foreign, "{p:?} was not claimed");
      }
    }
    assert!(replaced > 5_000 && kept > 5_000, "{replaced}, {kept}");
  }

  #[test]
  fn r531_a_plaza_on_piers_writes_its_landing_and_its_posts() {
    // The landing runs south from the plaza at v 27 to 36 and its posts
    // stand at v 30, 33 and 36, two cells either side of the axis, down to
    // the sea floor (design 7.2). Axis (8, 8): the landing is at z 35 to
    // 44, so chunk (0, 2) holds all of it.
    let mut site = site();
    site.on_piers = true;
    site.ground_low = 40;
    let writer = StrongholdWriter::new(Content::get());
    let plan = StrongholdPlan::stronghold(&site);
    let mut region = region(ChunkPos::new(0, 2));
    writer.write(&mut region, &plan, DimensionHeights::OVERWORLD);
    let c = Content::get();
    let kind = |p: BlockPos| c.blocks.kind_of(region.block(p));
    let deck = BlockPos::new(8, 69, 40);
    assert_eq!(kind(deck), BlockKind::Rock(RockKind::PolishedAndesite));
    let post = BlockPos::new(6, 55, 38);
    assert_eq!(kind(post), BlockKind::WardedDeepslateBricks, "a post");
    let foot = BlockPos::new(10, 40, 44);
    assert_eq!(kind(foot), BlockKind::WardedDeepslateBricks, "its foot");
    assert_eq!(kind(BlockPos::new(8, 75, 40)), BlockKind::Air, "no claim");
    assert_eq!(kind(BlockPos::new(8, 60, 40)), BlockKind::Air, "no fill");
  }

  #[test]
  fn r531_a_chest_another_structure_left_in_the_box_is_dropped() {
    let writer = StrongholdWriter::new(Content::get());
    let plan = StrongholdPlan::stronghold(&site());
    // Chunk (2, 0) spans x 32 to 47: the box reaches x 37 and the plaza
    // x 34, so x 40 is outside the claim.
    let mut region = region(ChunkPos::new(2, 0));
    let c = Content::get();
    let chest = c.blocks.default_state(BlockKind::Chest);
    let inside = BlockPos::new(35, 40, 8);
    let outside = BlockPos::new(40, 40, 8);
    let above = BlockPos::new(35, 100, 8);
    for p in [inside, outside, above] {
      region.set_block(p, chest);
      region.push_pending_chest(p, ChestLoot::MonsterRoom);
    }
    writer.write(&mut region, &plan, DimensionHeights::OVERWORLD);
    let kept: Vec<BlockPos> = region
      .take_pending_chests()
      .into_iter()
      .map(|(p, _)| p)
      .collect();
    assert_eq!(kept, vec![outside, above], "only the claimed chest goes");
    assert_ne!(region.block(inside), chest, "the cell is the stronghold's");
    assert_eq!(region.block(outside), chest, "outside the claim: untouched");
    assert_eq!(region.block(above), chest, "above the claim: untouched");
  }
}
