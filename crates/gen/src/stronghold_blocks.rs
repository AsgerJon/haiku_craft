//! StrongholdBlocks: the block that each role of a stronghold plan is
//! written as (design 7, 8, 13 and 14, R531).
//!
//! The table of roles to blocks, in one place:
//!
//! | Role | Block |
//! | --- | --- |
//! | `Air`, `Gate`, `EndOpening` | air (a gate is open at generation) |
//! | `Warded { dark }` | a warded brick, see below |
//! | `Brick` (the tower) | Stone Bricks, Mossy or Cracked, see below |
//! | `Bedrock` | Bedrock |
//! | `Fill` | Bedrock (unbreakable, hidden behind the masonry) |
//! | `Grate` | Warded Grate |
//! | `Ward` | Ward |
//! | `Stair { facing }` | Warded Stone Brick Stairs, deepslate from 50 |
//! | `Paving` | Polished Andesite |
//! | `Accent` | Chiseled Cinnabar, no other generator writes it |
//! | `Fire`, `Brazier` | Brazier, lit |
//! | `BedHead`, `BedFoot` | a red Bed, head and foot, with facing |
//! | `ProvisionChest` | Provision Chest |
//! | `Vault` | Vault |
//! | `Lore` | a Dark Oak wall sign to the north, without text (R668) |
//! | `PortalFrame` | Warded Obsidian |
//! | `Portal { axis }` | Nether Portal, lit, with the axis |
//! | `ShrineWall` | Warded Deepslate Bricks |
//! | `Anchor` | Respawn Anchor, 4 charges |
//! | `Spawner` | Spawner |
//! | `EndFrame` | End Portal Frame, no eye |
//! | `Lava` | Lava, a source |
//! | `Pier` | Warded Deepslate Bricks |
//! | `Lamp`, `ArenaLamp` | Warded Lamp, lit, and unlit |
//! | `Relief { dark }` | the warded brick of `Warded { dark }` (R541) |
//! | `Dress { theme, tone }` | the block of `ArenaTheme` (R541) |
//! | `Water` | Water, a source (R541) |
//! | `BrazierUnlit` | Brazier, not lit (R541) |
//! | `Trim { facing, hanging }` | Stone Brick Stairs, or hanging (R627) |
//! | `Ember` | Shroomlight, the glow of a lit Brazier (R627) |
//!
//! A warded brick is chosen for each cell by a hash of the cell and the
//! seed: the cell is deepslate with the probability `dark` percent, else
//! stone. Decay (moss and cracks) takes a share `(100 - dark) * 40 / 100`
//! of the cells: 40 percent at the top, none in the deep hall, where
//! `dark` is 100. A stone brick that decays is mossy or cracked by one
//! more draw; a deepslate brick that decays is cracked (there is no mossy
//! deepslate).
//!
//! The bricks of the tower are ordinary stone bricks and breakable. The
//! share of them that is worn, half mossy and half cracked, falls with the
//! height over the plaza (`GatehouseTower::worn_at`, R627; it was 30 percent
//! throughout while the tower was 24 high).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, Content, DyeColor, Half, PropertyKey, RockKind,
  WoodType,
};
use haiku_core::{hash_block, Axis, BlockPos, Direction};

use crate::arena_theme::{ArenaTheme, THEMES, TONES};
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The share of decayed cells at the top of the masonry, in percent: the
/// decay is "heavy near the surface and absent at the bottom" (design
/// 14.1). APPROX: the design gives no figure.
const DECAY_TOP: u64 = 40;

/// Salt of the choice between stone and deepslate (R531).
const SALT_DARK: u64 = 0x5348_4441_524B_0001;

/// Salt of the choice of decay (R531).
const SALT_DECAY: u64 = 0x5348_4441_524B_0002;

/// Salt of the choice between moss and cracks (R531).
const SALT_KIND: u64 = 0x5348_4441_524B_0003;

/// Salt of the choice among the tower's bricks (R531).
const SALT_TOWER: u64 = 0x5348_4441_524B_0004;

/// The charges of a respawn anchor of the sanctuary: full (design 13.4).
const ANCHOR_CHARGES: u8 = 4;

/// The `dark` share from which a stair is of deepslate (R531).
const DEEP_STAIRS_FROM: u8 = 50;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The block states a stronghold is written with, resolved once against a
/// catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StrongholdBlocks {
  /// Air.
  air: BlockStateId,
  /// Bedrock.
  bedrock: BlockStateId,
  /// Ordinary stone bricks of the tower: plain, mossy, cracked.
  tower: [BlockStateId; 3],
  /// Warded stone bricks: plain, mossy, cracked.
  warded_stone: [BlockStateId; 3],
  /// Warded deepslate bricks: plain, cracked.
  warded_deep: [BlockStateId; 2],
  /// Warded stone brick stairs, by facing in `Direction::HORIZONTAL`
  /// order.
  stone_stairs: [BlockStateId; 4],
  /// Warded deepslate brick stairs, by facing.
  deep_stairs: [BlockStateId; 4],
  /// The beds, head halves, by facing.
  bed_heads: [BlockStateId; 4],
  /// The beds, foot halves, by facing.
  bed_feet: [BlockStateId; 4],
  /// The Nether portal along x and along z.
  portals: [BlockStateId; 2],
  /// Warded Obsidian.
  obsidian: BlockStateId,
  /// Warded Grate.
  grate: BlockStateId,
  /// The Ward.
  ward: BlockStateId,
  /// The paving.
  paving: BlockStateId,
  /// The accent.
  accent: BlockStateId,
  /// A lit Brazier.
  brazier: BlockStateId,
  /// A lit and an unlit Warded Lamp.
  lamps: [BlockStateId; 2],
  /// The Provision Chest.
  chest: BlockStateId,
  /// The Vault.
  vault: BlockStateId,
  /// The sign of the lore, whose text the session writes (R668).
  lore: BlockStateId,
  /// The Respawn Anchor, charged.
  anchor: BlockStateId,
  /// The Spawner.
  spawner: BlockStateId,
  /// The End Portal Frame, with no eye.
  end_frame: BlockStateId,
  /// Lava, a source.
  lava: BlockStateId,
  /// Water, a source (R541).
  water: BlockStateId,
  /// A Brazier that is not lit (R541).
  brazier_out: BlockStateId,
  /// The blocks of the arena themes, by theme and tone (R541).
  dress: [[BlockStateId; TONES as usize]; THEMES as usize],
  /// Stone brick stairs as trim, upright and upside down, by facing (R627).
  trim: [[BlockStateId; 4]; 2],
  /// The glow of the great fire (R627).
  ember: BlockStateId,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StrongholdBlocks {
  /// The kind of block the plaza's accent is written as. Nothing else in
  /// generation or in the recipes uses it (design 14.1; R531).
  pub(crate) const ACCENT: BlockKind =
    BlockKind::Rock(RockKind::ChiseledCinnabar);

  /// The kind of the signs of the lore (APPROX: the design names no wood;
  /// dark oak suits the dark masonry).
  pub(crate) const LORE_SIGN: BlockKind =
    BlockKind::WoodWallSign(WoodType::DarkOak);

  /// The side that the signs of the lore face: they hang on the south wall
  /// of their room, before him who comes in (R668).
  pub(crate) const LORE_FACING: Direction = Direction::North;

  /// The states of `content` that the roles are written as.
  ///
  /// # Panics
  ///
  /// When the catalog lacks a block this table names, which
  /// `Content::build` rules out.
  pub(crate) fn new(content: &Content) -> StrongholdBlocks {
    let b = &content.blocks;
    let rock = |k: RockKind| b.default_state(BlockKind::Rock(k));
    let plain = |k: BlockKind| b.default_state(k);
    let facings = |kind: BlockKind| {
      Direction::HORIZONTAL.map(|d| {
        b.with_value(
          b.default_state(kind),
          PropertyKey::HorizontalFacing,
          facing_index(d),
        )
      })
    };
    let bed = BlockKind::Bed(DyeColor::Red);
    let with_part = |part: u8| {
      Direction::HORIZONTAL.map(|d| {
        let s = b.with_value(
          b.default_state(bed),
          PropertyKey::HorizontalFacing,
          facing_index(d),
        );
        b.with_value(s, PropertyKey::BedPart, part)
      })
    };
    let portal = |axis: u8| {
      b.with_value(
        plain(BlockKind::NetherPortal),
        PropertyKey::HorizontalAxis,
        axis,
      )
    };
    let trim = |half: Half| {
      facings(BlockKind::RockStairs(RockKind::StoneBricks))
        .map(|s| b.with_value(s, PropertyKey::Half, half.index()))
    };
    let lamp = plain(BlockKind::WardedLamp);
    let mut dress = [[BlockStateId::AIR; TONES as usize]; THEMES as usize];
    for (theme, tone, kind) in ArenaTheme::all() {
      dress[usize::from(theme - 1)][usize::from(tone)] = plain(kind);
    }
    StrongholdBlocks {
      air: BlockStateId::AIR,
      bedrock: plain(BlockKind::Bedrock),
      tower: [
        rock(RockKind::StoneBricks),
        rock(RockKind::MossyStoneBricks),
        rock(RockKind::CrackedStoneBricks),
      ],
      warded_stone: [
        plain(BlockKind::WardedStoneBricks),
        plain(BlockKind::WardedMossyStoneBricks),
        plain(BlockKind::WardedCrackedStoneBricks),
      ],
      warded_deep: [
        plain(BlockKind::WardedDeepslateBricks),
        plain(BlockKind::WardedCrackedDeepslateBricks),
      ],
      stone_stairs: facings(BlockKind::WardedStoneBrickStairs),
      deep_stairs: facings(BlockKind::WardedDeepslateBrickStairs),
      bed_heads: with_part(1),
      bed_feet: with_part(0),
      portals: [portal(0), portal(1)],
      obsidian: plain(BlockKind::WardedObsidian),
      grate: plain(BlockKind::WardedGrate),
      ward: plain(BlockKind::Ward),
      paving: rock(RockKind::PolishedAndesite),
      accent: plain(StrongholdBlocks::ACCENT),
      brazier: b.with_value(
        plain(BlockKind::Brazier),
        PropertyKey::Lit,
        1,
      ),
      lamps: [b.with_value(lamp, PropertyKey::Lit, 1), lamp],
      chest: plain(BlockKind::ProvisionChest),
      vault: plain(BlockKind::Vault),
      lore: b.with_value(
        plain(StrongholdBlocks::LORE_SIGN),
        PropertyKey::HorizontalFacing,
        facing_index(StrongholdBlocks::LORE_FACING),
      ),
      anchor: b.with_value(
        plain(BlockKind::RespawnAnchor),
        PropertyKey::Charges,
        ANCHOR_CHARGES,
      ),
      spawner: plain(BlockKind::Spawner),
      end_frame: plain(BlockKind::EndPortalFrame),
      lava: plain(BlockKind::Lava),
      water: plain(BlockKind::Water),
      brazier_out: plain(BlockKind::Brazier),
      dress,
      trim: [trim(Half::Bottom), trim(Half::Top)],
      ember: plain(BlockKind::Shroomlight),
    }
  }

  /// The state that the cell `p` is written as, for `role`.
  ///
  /// `seed` is the world seed, which with the cell fixes every choice
  /// among bricks. `share` is what the height adds to a role that has no
  /// share of its own, in percent: of dark brick for a stair, which belongs
  /// to no masonry cell, and of worn brick for the tower (R627).
  pub(crate) fn state(
    &self,
    role: StrongholdRole,
    p: BlockPos,
    seed: i64,
    share: u8,
  ) -> BlockStateId {
    use StrongholdRole as R;
    match role {
      R::Air | R::Gate { .. } | R::EndOpening => self.air,
      R::Warded { dark } => self.warded(dark, p, seed),
      R::Brick => self.tower[tower_pick(seed, p, share)],
      R::Bedrock | R::Fill => self.bedrock,
      R::Grate => self.grate,
      R::Ward { .. } => self.ward,
      R::Stair { facing } => {
        // A walker goes down toward `facing`, so the step rises on the
        // other side, and a stair block faces the side it rises on.
        let rising = facing_index(facing.opposite());
        if share >= DEEP_STAIRS_FROM {
          self.deep_stairs[usize::from(rising)]
        } else {
          self.stone_stairs[usize::from(rising)]
        }
      }
      R::Paving => self.paving,
      R::Accent => self.accent,
      R::Fire | R::Brazier { .. } => self.brazier,
      R::BedHead { facing } => self.bed_heads[head_slot(facing)],
      R::BedFoot { facing } => self.bed_feet[head_slot(facing)],
      R::ProvisionChest { .. } => self.chest,
      R::Vault { .. } => self.vault,
      R::Lore { .. } => self.lore,
      R::PortalFrame => self.obsidian,
      R::Portal { axis } => self.portals[portal_slot(axis)],
      R::ShrineWall | R::Pier => self.warded_deep[0],
      R::Anchor => self.anchor,
      R::Spawner => self.spawner,
      R::EndFrame => self.end_frame,
      R::Lava => self.lava,
      R::Lamp => self.lamps[0],
      R::ArenaLamp => self.lamps[1],
      R::Relief { dark } => self.warded(dark, p, seed),
      R::Dress { theme, tone } => {
        assert!(
          (1..=THEMES).contains(&theme) && tone < TONES,
          "no dress block for theme {theme} tone {tone}"
        );
        self.dress[usize::from(theme - 1)][usize::from(tone)]
      }
      R::Water => self.water,
      R::BrazierUnlit { .. } => self.brazier_out,
      R::Trim { facing, hanging } => {
        self.trim[usize::from(hanging)][head_slot(facing)]
      }
      R::Ember => self.ember,
    }
  }

  /// The warded brick of the cell `p` at the dark share `dark`.
  fn warded(&self, dark: u8, p: BlockPos, seed: i64) -> BlockStateId {
    let share = u64::from(dark);
    let decay = (100 - share) * DECAY_TOP / 100;
    let dark_roll = hash_block(seed, SALT_DARK, p) % 100;
    let decays = hash_block(seed, SALT_DECAY, p) % 100 < decay;
    if dark_roll < share {
      self.warded_deep[usize::from(decays)]
    } else if !decays {
      self.warded_stone[0]
    } else if hash_block(seed, SALT_KIND, p).is_multiple_of(2) {
      self.warded_stone[1]
    } else {
      self.warded_stone[2]
    }
  }
}

/// The index of a horizontal direction in `Direction::HORIZONTAL`, which
/// is the stored value of `HorizontalFacing`.
///
/// # Panics
///
/// When `d` is up or down.
fn facing_index(d: Direction) -> u8 {
  let i = Direction::HORIZONTAL
    .iter()
    .position(|&h| h == d)
    .unwrap_or_else(|| panic!("{d:?} is not a horizontal facing"));
  u8::try_from(i).expect("four facings fit u8")
}

/// The slot of a facing in the tables of four.
fn head_slot(d: Direction) -> usize {
  usize::from(facing_index(d))
}

/// The slot of a portal axis: x 0, z 1.
///
/// # Panics
///
/// When `axis` is y, which no portal of the plan extends along.
fn portal_slot(axis: Axis) -> usize {
  match axis {
    Axis::X => 0,
    Axis::Z => 1,
    Axis::Y => panic!("a portal does not extend along y"),
  }
}

/// The tower brick of the cell `p`, of which `worn` percent are not whole: 0
/// plain, 1 mossy, 2 cracked.
fn tower_pick(seed: i64, p: BlockPos, worn: u8) -> usize {
  if hash_block(seed, SALT_TOWER, p) % 100 >= u64::from(worn) {
    0
  } else if hash_block(seed, SALT_KIND, p).is_multiple_of(2) {
    1
  } else {
    2
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::StrongholdBlocks;
  use crate::stronghold_role::StrongholdRole;
  use haiku_content::{
    BlockKind, Content, PropertyKey, RockKind, WoodType,
  };
  use haiku_core::{BlockPos, Direction};

  fn table() -> (StrongholdBlocks, &'static Content) {
    let c = Content::get();
    (StrongholdBlocks::new(c), c)
  }

  /// The share of the cells of a 40 by 40 sheet that `kinds` hold, in
  /// percent, for masonry of the dark share `dark`.
  fn share(dark: u8, kinds: &[BlockKind]) -> u32 {
    let (t, c) = table();
    let mut hits = 0;
    for x in 0..40 {
      for z in 0..40 {
        let s = t.state(
          StrongholdRole::Warded { dark },
          BlockPos::new(x, 5, z),
          9,
          dark,
        );
        hits += u32::from(kinds.contains(&c.blocks.kind_of(s)));
      }
    }
    hits * 100 / 1600
  }

  #[test]
  fn r531_the_masonry_darkens_and_decays_by_its_share() {
    let deep = [
      BlockKind::WardedDeepslateBricks,
      BlockKind::WardedCrackedDeepslateBricks,
    ];
    assert_eq!(share(0, &deep), 0, "no dark brick at the top");
    assert_eq!(share(100, &deep), 100, "all of it in the deep hall");
    let (a, b, c) = (share(17, &deep), share(50, &deep), share(83, &deep));
    assert!(a < b && b < c, "the dark share rises: {a} {b} {c}");
    let worn = [
      BlockKind::WardedMossyStoneBricks,
      BlockKind::WardedCrackedStoneBricks,
      BlockKind::WardedCrackedDeepslateBricks,
    ];
    assert_eq!(share(100, &worn), 0, "no decay at the bottom");
    assert!(share(0, &worn) > share(50, &worn), "decay is heavy on top");
    assert!(share(0, &worn) >= 30, "decay near the surface is heavy");
  }

  #[test]
  fn r538_the_shrine_wall_is_the_default_warded_deepslate_brick() {
    // The session writes this state back when it reconciles a shrine
    // (StrongholdCells::shrine_state), so the generator must agree.
    let (t, c) = table();
    let s = t.state(
      StrongholdRole::ShrineWall,
      BlockPos::new(3, 40, 4),
      5,
      100,
    );
    assert_eq!(
      s,
      c.blocks.default_state(BlockKind::WardedDeepslateBricks)
    );
  }

  #[test]
  fn r531_a_stair_block_rises_opposite_to_the_walkers_way_down() {
    let (t, c) = table();
    for d in Direction::HORIZONTAL {
      let s = t.state(
        StrongholdRole::Stair { facing: d },
        BlockPos::new(0, 0, 0),
        1,
        0,
      );
      let value = c.blocks.value(s, PropertyKey::HorizontalFacing);
      let rises = Direction::HORIZONTAL
        .iter()
        .position(|&h| h == d.opposite())
        .map(|i| i as u8);
      assert_eq!(value, rises, "going down {d:?}");
    }
  }

  #[test]
  fn r627_the_bricks_of_the_tower_wear_by_the_share_they_are_given() {
    let (t, c) = table();
    let count = |worn: u8, kind: RockKind| {
      let mut n = 0;
      for x in 0..40 {
        for z in 0..40 {
          let at = BlockPos::new(x, 5, z);
          let s = t.state(StrongholdRole::Brick, at, 9, worn);
          n += u32::from(c.blocks.kind_of(s) == BlockKind::Rock(kind));
        }
      }
      n
    };
    assert_eq!(count(0, RockKind::StoneBricks), 1600, "whole higher up");
    let whole = count(40, RockKind::StoneBricks);
    assert!((880..=1040).contains(&whole), "{whole} whole of 1600");
    let mossy = count(40, RockKind::MossyStoneBricks);
    let cracked = count(40, RockKind::CrackedStoneBricks);
    assert_eq!(whole + mossy + cracked, 1600);
    assert!(mossy > 240 && cracked > 240, "{mossy} and {cracked}");
  }

  #[test]
  fn r627_a_trim_is_a_stair_block_with_its_high_side_where_it_faces() {
    let (t, c) = table();
    let at = BlockPos::new(0, 0, 0);
    for (i, facing) in Direction::HORIZONTAL.into_iter().enumerate() {
      for hanging in [false, true] {
        let role = StrongholdRole::Trim { facing, hanging };
        let s = t.state(role, at, 1, 0);
        let stairs = BlockKind::RockStairs(RockKind::StoneBricks);
        assert_eq!(c.blocks.kind_of(s), stairs);
        let side = c.blocks.value(s, PropertyKey::HorizontalFacing);
        assert_eq!(side, Some(i as u8), "{facing:?}");
        let half = c.blocks.value(s, PropertyKey::Half);
        assert_eq!(half, Some(u8::from(hanging)), "{facing:?}");
      }
    }
    let ember = t.state(StrongholdRole::Ember, at, 1, 0);
    assert_eq!(c.blocks.info(ember).emission, 15);
  }

  #[test]
  fn r668_the_lore_is_a_dark_oak_sign_that_faces_north() {
    let (t, c) = table();
    let role = StrongholdRole::Lore { level: 3 };
    let s = t.state(role, BlockPos::new(1, 2, 3), 1, 0);
    let kind = BlockKind::WoodWallSign(WoodType::DarkOak);
    assert_eq!(c.blocks.kind_of(s), kind);
    let side = c.blocks.value(s, PropertyKey::HorizontalFacing);
    let north = Direction::HORIZONTAL
      .iter()
      .position(|&d| d == Direction::North);
    assert_eq!(side.map(usize::from), north);
    let info = c.blocks.info(s);
    assert_eq!(info.opacity, 0, "the light passes it, as the plan has it");
    let collision = c.blocks.shape(info.collision);
    assert!(collision.is_empty(), "and so does a body");
  }

  #[test]
  fn r531_beds_have_a_head_and_a_foot_with_the_facing() {
    let (t, c) = table();
    let at = BlockPos::new(1, 2, 3);
    let facing = Direction::South;
    let head = t.state(StrongholdRole::BedHead { facing }, at, 1, 0);
    let foot = t.state(StrongholdRole::BedFoot { facing }, at, 1, 0);
    assert_eq!(c.blocks.value(head, PropertyKey::BedPart), Some(1));
    assert_eq!(c.blocks.value(foot, PropertyKey::BedPart), Some(0));
    for s in [head, foot] {
      assert_eq!(c.blocks.value(s, PropertyKey::HorizontalFacing), Some(2));
    }
  }

  #[test]
  fn r531_the_lit_and_unlit_lamps_and_the_charged_anchor() {
    let (t, c) = table();
    let at = BlockPos::new(0, 0, 0);
    let lit = t.state(StrongholdRole::Lamp, at, 1, 0);
    let dark = t.state(StrongholdRole::ArenaLamp, at, 1, 0);
    assert_eq!(c.blocks.info(lit).emission, 15);
    assert_eq!(c.blocks.info(dark).emission, 0);
    let anchor = t.state(StrongholdRole::Anchor, at, 1, 0);
    assert_eq!(c.blocks.value(anchor, PropertyKey::Charges), Some(4));
    let end = t.state(StrongholdRole::EndFrame, at, 1, 0);
    assert_eq!(c.blocks.value(end, PropertyKey::Eye), Some(0), "no eye");
  }
}
