//! TextureId: index of one 16 by 16 tile in the texture atlas (Spec 13.2.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockId, BlockKind};
use haiku_core::{Axis, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Tile role of a side face (structural, R123).
pub const ROLE_SIDE: usize = 0;

/// Tile role of a top face, or of the positive end of a column (R123).
pub const ROLE_TOP: usize = 1;

/// Tile role of a bottom face, or of the negative end of a column (R123).
pub const ROLE_BOTTOM: usize = 2;

/// Tile role of the front face of a block that has a facing, such as a
/// chest or a furnace (R200). A pack without a front file gives the side
/// tile here.
pub const ROLE_FRONT: usize = 3;

/// Tile role of the front face of a lit block, such as a lit furnace (R201).
/// A pack without a lit front file gives the front tile here.
pub const ROLE_FRONT_LIT: usize = 4;

/// Tile role of the sides of a chest's lid, the strips of the chest sheet
/// below its top (R223). A pack without a chest sheet gives the side tile.
pub const ROLE_LID_SIDE: usize = 5;

/// Tile role of the front of a chest's lid, the strip with the latch
/// (R223). A pack without a chest sheet gives the side tile.
pub const ROLE_LID_FRONT: usize = 6;

/// Tile role of the inside of a chest's body, seen when its lid is open
/// (R223). A pack without a chest sheet gives the top tile.
pub const ROLE_INSIDE: usize = 7;

/// Tile role of a rail's curve, the picture of a corner shape (R310, L1534).
/// It shares the number of `ROLE_INSIDE`, as a rail is flat and draws no
/// inside face, as the speleothems and dried ghast share numbers they do not
/// draw. A pack without `rail_corner` shows the rail's own picture here.
pub const ROLE_RAIL_CORNER: usize = 7;

/// Tile role of the top of an End Portal Frame whose eye is in, or of a
/// Composter at level 8: the filled top (R229, R231). A pack without the
/// filled-top file gives the top tile here.
pub const ROLE_TOP_FILLED: usize = 8;

/// Tile role of every face of a block that is lit as a whole, such as a lit
/// Redstone Lamp (R233). A pack without the lit file gives the side tile.
pub const ROLE_LIT: usize = 9;

/// Tile role of the front face of a block whose front faces up or down, such
/// as a Dispenser or Dropper facing up (R234). A pack without the vertical
/// front file gives the front tile here.
pub const ROLE_FRONT_VERTICAL: usize = 10;

/// Tile role of a turtle egg at hatch stage 1, slightly cracked (R238). A
/// pack without its file gives the side tile here.
pub const ROLE_CRACKED_SLIGHT: usize = 11;

/// Tile role of a turtle egg at hatch stage 2, very cracked (R238). A pack
/// without its file gives the side tile here.
pub const ROLE_CRACKED_VERY: usize = 12;

/// Tile role of a horizontal face of a chiseled bookshelf with a slot
/// filled (R239, APPROX). The empty face is `ROLE_SIDE`.
pub const ROLE_FILLED_SIDE: usize = 13;

/// Tile role of the inside floor of a Cauldron, seen from above through its
/// open top (R245, APPROX). A pack without its file shows the side tile.
pub const ROLE_INNER: usize = 14;

/// Tile role of the base of a Brewing Stand, the part its rod stands in
/// (R245, APPROX). A pack without its file shows the side tile.
pub const ROLE_BASE: usize = 15;

/// First tile role of a pointed dripstone or sulfur spike, one tile per
/// state: `ROLE_SPELEOTHEM_FIRST` plus five times the direction plus the
/// thickness (R250, APPROX). Its ten roles are 5 to 14, which are the
/// numbers of the chest, filled-top, lit, egg, bookshelf, and cauldron
/// roles; a speleothem draws none of those faces, so it reuses them.
pub const ROLE_SPELEOTHEM_FIRST: usize = 5;

/// Thicknesses of a speleothem, which is also the number of its tiles for
/// each direction (L1538, R250).
const SPELEOTHEM_THICKNESSES: usize = 5;

/// First tile role of a dried ghast, one tile per hydration state and face:
/// `ROLE_HYDRATION_FIRST` plus three times the hydration plus the face role
/// (`ROLE_SIDE`, `ROLE_TOP`, or `ROLE_BOTTOM`) (R253, APPROX). Its twelve
/// roles are 3 to 14. A dried ghast is a cube, so it draws none of the
/// front, lid, inside, filled, lit, egg, or part faces that share these
/// numbers.
pub const ROLE_HYDRATION_FIRST: usize = 3;

/// Hydration states of a dried ghast, 0 to 3 (L1520, L1687).
const HYDRATION_STATES: usize = 4;

/// First tile role of the states of a bed, of which each has its own
/// picture: the top of the foot and of the head, the foot's east, west and
/// south sides, and the head's east, west and north sides, for a bed whose
/// head points north (R556). Its eight roles are 5 to 12; a bed draws none
/// of the lid, lit, egg or other faces that share these numbers.
pub const ROLE_BED_FIRST: usize = 5;

/// First tile role of the growth stages of a Sweet Berry Bush (0 to 3) and
/// of a Cocoa pod (0 to 2) (R556). Neither draws any of the faces that
/// share these numbers.
pub const ROLE_STAGE_FIRST: usize = 5;

/// Tiles per block, one for each face role (structural, R123, R200, R223,
/// R229, R233, R234, R238, R239, R245).
pub const ROLES_PER_BLOCK: usize = 16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The front of a block that has a facing: the direction it faces, and
/// whether it is lit, as a furnace is while it burns (R201).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Front {
  /// The direction the front faces.
  pub direction: Direction,
  /// Whether the front is lit.
  pub lit: bool,
}

/// One tile of the texture atlas, by its index.
///
/// The index is `block.index() * ROLES_PER_BLOCK + role`, so every block
/// owns one tile per face role (architecture section 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureId(u16);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether `kind` has a six-way front, which its facing can point up or
/// down: a barrel's lid (R223), the front of a Dispenser, Dropper, or
/// Observer (R234), the front of a Crafter (R244), or a shulker box's front
/// (R237).
pub fn has_six_way_front(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::Barrel
      | BlockKind::Dispenser
      | BlockKind::Dropper
      | BlockKind::Crafter
      | BlockKind::Observer
      | BlockKind::ShulkerBox
      | BlockKind::DyedShulkerBox(_)
  )
}

impl TextureId {
  /// The tile of `block` seen on a face pointing `face`.
  ///
  /// `column` is the axis of a log-like block (`BlockModel::Column`).
  /// Its faces across that axis show the rings of the ends, and the
  /// other four faces show the bark. Other blocks pass `None`.
  ///
  /// # Panics
  ///
  /// When the atlas index does not fit in `u16`.
  pub fn for_face(
    block: BlockId,
    face: Direction,
    column: Option<Axis>,
  ) -> TextureId {
    TextureId::for_oriented(block, face, column, None)
  }

  /// The tile of `block` seen on a face pointing `face`, for a block whose
  /// front faces `front` (R200). The front face shows the front tile, and
  /// the other faces show what `for_face` gives for `column`.
  ///
  /// # Panics
  ///
  /// When the atlas index does not fit in `u16`.
  pub fn for_oriented(
    block: BlockId,
    face: Direction,
    column: Option<Axis>,
    front: Option<Front>,
  ) -> TextureId {
    let role = match front {
      Some(front) if front.direction == face => {
        if front.lit {
          ROLE_FRONT_LIT
        } else if matches!(front.direction, Direction::Up | Direction::Down)
        {
          ROLE_FRONT_VERTICAL
        } else {
          ROLE_FRONT
        }
      }
      _ => face_role(face, column),
    };
    TextureId::from_index(block.index() * ROLES_PER_BLOCK + role)
  }

  /// The tile of the inside of a chest's body, seen on its top face when
  /// the lid is open (R223).
  ///
  /// # Panics
  ///
  /// When the atlas index does not fit in `u16`.
  pub fn for_inside(block: BlockId) -> TextureId {
    TextureId::from_index(block.index() * ROLES_PER_BLOCK + ROLE_INSIDE)
  }

  /// The tile of the filled top of an End Portal Frame, seen on its top
  /// face while its eye is in, or of a Composter at level 8 (R229, R231).
  ///
  /// # Panics
  ///
  /// When the atlas index does not fit in `u16`.
  pub fn for_filled_top(block: BlockId) -> TextureId {
    TextureId::from_index(block.index() * ROLES_PER_BLOCK + ROLE_TOP_FILLED)
  }

  /// The cracked tile of a turtle egg at hatch stage `hatch`, seen on any
  /// face (R238). Stage 0 is whole, so it has no cracked tile and gives
  /// `None`; the caller then shows the plain face.
  ///
  /// # Panics
  ///
  /// When the atlas index does not fit in `u16`.
  pub fn for_cracked(block: BlockId, hatch: u8) -> Option<TextureId> {
    let role = match hatch {
      1 => ROLE_CRACKED_SLIGHT,
      2 => ROLE_CRACKED_VERY,
      _ => return None,
    };
    let index = block.index() * ROLES_PER_BLOCK + role;
    Some(TextureId::from_index(index))
  }

  /// The tile of a block that is lit as a whole, seen on any face, such as
  /// a lit Redstone Lamp (R233).
  ///
  /// # Panics
  ///
  /// When the atlas index does not fit in `u16`.
  pub fn for_lit(block: BlockId) -> TextureId {
    TextureId::from_index(block.index() * ROLES_PER_BLOCK + ROLE_LIT)
  }

  /// The tile of a horizontal face of a chiseled bookshelf with a slot
  /// filled (R239, APPROX). The empty face shows `ROLE_SIDE`.
  ///
  /// # Panics
  ///
  /// When the atlas index does not fit in `u16`.
  pub fn for_filled_side(block: BlockId) -> TextureId {
    TextureId::from_index(block.index() * ROLES_PER_BLOCK + ROLE_FILLED_SIDE)
  }

  /// The tile of a part of a block that has its own picture, such as the
  /// inside floor of a Cauldron (`ROLE_INNER`) or the base of a Brewing
  /// Stand (`ROLE_BASE`), seen on any face of that part (R245).
  ///
  /// # Panics
  ///
  /// When the atlas index does not fit in `u16`.
  pub fn for_part(block: BlockId, role: usize) -> TextureId {
    TextureId::from_index(block.index() * ROLES_PER_BLOCK + role)
  }

  /// The tile of a pointed dripstone or sulfur spike in the state with
  /// `thickness` (0 to 4, tip merge to base) and `direction` (0 up, 1
  /// down), seen on any face (R250, APPROX). Each state has its own tile,
  /// from `ROLE_SPELEOTHEM_FIRST`.
  ///
  /// # Panics
  ///
  /// When `thickness` is above 4, `direction` is above 1, or the atlas
  /// index does not fit in `u16`.
  pub fn for_speleothem(
    block: BlockId,
    thickness: u8,
    direction: u8,
  ) -> TextureId {
    assert!(
      usize::from(thickness) < SPELEOTHEM_THICKNESSES,
      "a speleothem thickness is 0 to 4, not {thickness}"
    );
    assert!(
      direction <= 1,
      "a speleothem direction is 0 or 1, not {direction}"
    );
    let role = ROLE_SPELEOTHEM_FIRST
      + usize::from(direction) * SPELEOTHEM_THICKNESSES
      + usize::from(thickness);
    TextureId::from_index(block.index() * ROLES_PER_BLOCK + role)
  }

  /// The tile of a dried ghast in the state with `hydration` (0 to 3) seen
  /// on the face role `face_role` (`ROLE_SIDE`, `ROLE_TOP`, or
  /// `ROLE_BOTTOM`) (R253, APPROX). Each state and face has its own tile,
  /// from `ROLE_HYDRATION_FIRST`.
  ///
  /// # Panics
  ///
  /// When `hydration` is above 3, `face_role` is not a cube face role, or
  /// the atlas index does not fit in `u16`.
  pub fn for_hydration(
    block: BlockId,
    hydration: u8,
    face_role: usize,
  ) -> TextureId {
    assert!(
      usize::from(hydration) < HYDRATION_STATES,
      "a hydration is 0 to 3, not {hydration}"
    );
    assert!(
      face_role <= ROLE_BOTTOM,
      "a cube face role is side, top, or bottom, not {face_role}"
    );
    let role = ROLE_HYDRATION_FIRST
      + usize::from(hydration) * 3
      + face_role;
    TextureId::from_index(block.index() * ROLES_PER_BLOCK + role)
  }

  /// The tile of a chest's lid seen on a face pointing `face`, for a lid
  /// whose front faces `front` (R223). The top is the lid's top, the front
  /// shows the latch strip, and the other sides show the lid's sides.
  ///
  /// # Panics
  ///
  /// When the atlas index does not fit in `u16`.
  pub fn for_chest_lid(
    block: BlockId,
    face: Direction,
    front: Direction,
  ) -> TextureId {
    let role = match face {
      Direction::Up => ROLE_TOP,
      _ if face == front => ROLE_LID_FRONT,
      _ => ROLE_LID_SIDE,
    };
    TextureId::from_index(block.index() * ROLES_PER_BLOCK + role)
  }

  /// The tile at atlas index `index`.
  ///
  /// # Panics
  ///
  /// When `index` does not fit in `u16`.
  pub fn from_index(index: usize) -> TextureId {
    let v = u16::try_from(index).expect("texture index fits in u16");
    TextureId(v)
  }

  /// The position of this tile in the atlas tile list.
  pub fn index(self) -> usize {
    usize::from(self.0)
  }
}

/// Whether `face` points towards the positive end of its axis.
fn is_positive(face: Direction) -> bool {
  let (dx, dy, dz) = face.offset();
  dx + dy + dz > 0
}

/// The tile role of `face`, given the axis of a column block if any.
fn face_role(face: Direction, column: Option<Axis>) -> usize {
  match column {
    Some(axis) => {
      if face.axis() != axis {
        ROLE_SIDE
      } else if is_positive(face) {
        ROLE_TOP
      } else {
        ROLE_BOTTOM
      }
    }
    None => match face {
      Direction::Up => ROLE_TOP,
      Direction::Down => ROLE_BOTTOM,
      Direction::North
      | Direction::South
      | Direction::West
      | Direction::East => ROLE_SIDE,
    },
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn tile_index_is_block_times_roles_plus_role() {
    let block = BlockId(7);
    let up = TextureId::for_face(block, Direction::Up, None);
    let side = TextureId::for_face(block, Direction::North, None);
    let down = TextureId::for_face(block, Direction::Down, None);
    assert_eq!(up.index(), 7 * ROLES_PER_BLOCK + ROLE_TOP);
    assert_eq!(side.index(), 7 * ROLES_PER_BLOCK + ROLE_SIDE);
    assert_eq!(down.index(), 7 * ROLES_PER_BLOCK + ROLE_BOTTOM);
  }

  #[test]
  fn column_ends_show_rings_and_sides_show_bark() {
    let block = BlockId(2);
    let end = TextureId::for_face(block, Direction::Up, Some(Axis::Y));
    let bark = TextureId::for_face(block, Direction::East, Some(Axis::Y));
    let x_end = TextureId::for_face(block, Direction::West, Some(Axis::X));
    assert_eq!(end.index(), 2 * ROLES_PER_BLOCK + ROLE_TOP);
    assert_eq!(bark.index(), 2 * ROLES_PER_BLOCK + ROLE_SIDE);
    assert_eq!(x_end.index(), 2 * ROLES_PER_BLOCK + ROLE_BOTTOM);
  }

  #[test]
  fn from_index_round_trips() {
    let id = TextureId::from_index(513);
    assert_eq!(id.index(), 513);
  }

  #[test]
  fn a_front_face_takes_the_front_tile_and_the_rest_the_side() {
    let block = BlockId(5);
    let north = Direction::North;
    let facing = Some(Front {
      direction: north,
      lit: false,
    });
    let front = TextureId::for_oriented(block, north, None, facing);
    let back =
      TextureId::for_oriented(block, Direction::South, None, facing);
    assert_eq!(front.index(), 5 * ROLES_PER_BLOCK + ROLE_FRONT);
    assert_eq!(back.index(), 5 * ROLES_PER_BLOCK + ROLE_SIDE);
  }

  #[test]
  fn r229_the_filled_top_is_its_own_role_after_the_others() {
    let block = BlockId(3);
    let filled = TextureId::for_filled_top(block);
    assert_eq!(filled.index(), 3 * ROLES_PER_BLOCK + ROLE_TOP_FILLED);
    assert_eq!(ROLE_TOP_FILLED + 1, ROLE_LIT);
    assert_ne!(filled, TextureId::for_face(block, Direction::Up, None));
  }

  #[test]
  fn r233_the_lit_tile_is_its_own_role_and_shows_on_every_face() {
    let block = BlockId(4);
    let lit = TextureId::for_lit(block);
    assert_eq!(lit.index(), 4 * ROLES_PER_BLOCK + ROLE_LIT);
    // R234 adds the vertical front after it, so lit is no longer last.
    assert_eq!(ROLE_LIT + 1, ROLE_FRONT_VERTICAL);
    assert_ne!(lit, TextureId::for_face(block, Direction::Up, None));
  }

  #[test]
  fn r234_a_front_facing_up_or_down_takes_the_vertical_role() {
    let block = BlockId(6);
    let up = Front {
      direction: Direction::Up,
      lit: false,
    };
    let top = TextureId::for_oriented(block, Direction::Up, None, Some(up));
    assert_eq!(top.index(), 6 * ROLES_PER_BLOCK + ROLE_FRONT_VERTICAL);
    let side =
      TextureId::for_oriented(block, Direction::North, None, Some(up));
    assert_eq!(side.index(), 6 * ROLES_PER_BLOCK + ROLE_SIDE);
    let north = Front {
      direction: Direction::North,
      lit: false,
    };
    let front =
      TextureId::for_oriented(block, Direction::North, None, Some(north));
    assert_eq!(front.index(), 6 * ROLES_PER_BLOCK + ROLE_FRONT);
    // R238 adds the two cracked roles after it, so it is no longer last.
    assert_eq!(ROLE_FRONT_VERTICAL + 1, ROLE_CRACKED_SLIGHT);
  }

  #[test]
  fn r238_the_cracked_roles_follow_the_vertical_front() {
    let block = BlockId(9);
    assert_eq!(ROLE_CRACKED_SLIGHT + 1, ROLE_CRACKED_VERY);
    // R239 adds the filled side after it, so it is no longer last.
    assert_eq!(ROLE_CRACKED_VERY + 1, ROLE_FILLED_SIDE);
    assert_eq!(TextureId::for_cracked(block, 0), None, "stage 0 is whole");
    let slight = TextureId::for_cracked(block, 1).expect("stage 1");
    assert_eq!(slight.index(), 9 * ROLES_PER_BLOCK + ROLE_CRACKED_SLIGHT);
    let very = TextureId::for_cracked(block, 2).expect("stage 2");
    assert_eq!(very.index(), 9 * ROLES_PER_BLOCK + ROLE_CRACKED_VERY);
    assert_ne!(slight, very);
  }

  #[test]
  fn r237_a_shulker_box_has_a_six_way_front_and_a_dyed_one_too() {
    assert!(has_six_way_front(BlockKind::ShulkerBox));
    assert!(has_six_way_front(BlockKind::DyedShulkerBox(
      haiku_content::DyeColor::Purple
    )));
  }

  #[test]
  fn r234_the_six_way_fronts_are_the_barrel_and_the_three_new_kinds() {
    for kind in [
      BlockKind::Barrel,
      BlockKind::Dispenser,
      BlockKind::Dropper,
      BlockKind::Observer,
    ] {
      assert!(has_six_way_front(kind), "{kind:?}");
    }
    assert!(!has_six_way_front(BlockKind::Furnace), "furnaces face four");
  }

  #[test]
  fn r244_the_crafter_has_a_six_way_front_and_the_furnace_does_not() {
    assert!(has_six_way_front(BlockKind::Crafter));
    assert!(!has_six_way_front(BlockKind::EnchantingTable));
    assert!(!has_six_way_front(BlockKind::Furnace));
  }

  #[test]
  fn r239_the_filled_side_is_a_role_and_its_own_tile() {
    let block = BlockId(5);
    // R245 adds the inner and base roles after it, so it is no longer last.
    let filled = TextureId::for_filled_side(block);
    assert_eq!(filled.index(), 5 * ROLES_PER_BLOCK + ROLE_FILLED_SIDE);
    // The role must land inside the block's own run of tiles.
    assert!(filled.index() < (block.index() + 1) * ROLES_PER_BLOCK);
    assert_ne!(filled, TextureId::for_face(block, Direction::North, None));
  }

  #[test]
  fn r245_the_inner_and_base_are_their_own_tiles_of_each_block() {
    let block = BlockId(4);
    let inner = TextureId::for_part(block, ROLE_INNER);
    let base = TextureId::for_part(block, ROLE_BASE);
    assert_eq!(inner.index(), 4 * ROLES_PER_BLOCK + ROLE_INNER);
    assert_eq!(base.index(), 4 * ROLES_PER_BLOCK + ROLE_BASE);
    assert_ne!(inner, base);
    assert_ne!(base, TextureId::for_face(block, Direction::North, None));
    // The base is a role of the block: its tile stays inside the block.
    assert!(base.index() < (block.index() + 1) * ROLES_PER_BLOCK);
  }

  #[test]
  fn r250_each_speleothem_state_has_its_own_tile_inside_its_block() {
    let block = BlockId(7);
    let mut seen = std::collections::HashSet::new();
    for direction in 0..2 {
      for thickness in 0..5 {
        let tile = TextureId::for_speleothem(block, thickness, direction);
        assert!(seen.insert(tile), "{thickness}, {direction} repeats");
        let run = 7 * ROLES_PER_BLOCK..8 * ROLES_PER_BLOCK;
        assert!(run.contains(&tile.index()), "{thickness}, {direction}");
      }
    }
    assert_eq!(seen.len(), 10);
    let first = TextureId::for_speleothem(block, 0, 0);
    assert_eq!(first.index(), 7 * ROLES_PER_BLOCK + ROLE_SPELEOTHEM_FIRST);
    let last = TextureId::for_speleothem(block, 4, 1);
    assert_eq!(last.index(), 7 * ROLES_PER_BLOCK + 14);
  }

  #[test]
  #[should_panic(expected = "a speleothem thickness is 0 to 4")]
  fn r250_a_speleothem_thickness_above_four_is_refused() {
    let _ = TextureId::for_speleothem(BlockId(1), 5, 0);
  }

  #[test]
  fn r253_each_hydration_state_and_face_has_its_own_tile_inside_its_block() {
    let block = BlockId(9);
    let mut seen = std::collections::HashSet::new();
    for hydration in 0..4 {
      for face in [ROLE_SIDE, ROLE_TOP, ROLE_BOTTOM] {
        let tile = TextureId::for_hydration(block, hydration, face);
        assert!(seen.insert(tile), "{hydration}, {face} repeats");
        let run = 9 * ROLES_PER_BLOCK..10 * ROLES_PER_BLOCK;
        assert!(run.contains(&tile.index()), "{hydration}, {face}");
      }
    }
    assert_eq!(seen.len(), 12);
    let first = TextureId::for_hydration(block, 0, ROLE_SIDE);
    assert_eq!(first.index(), 9 * ROLES_PER_BLOCK + ROLE_HYDRATION_FIRST);
    let last = TextureId::for_hydration(block, 3, ROLE_BOTTOM);
    assert_eq!(last.index(), 9 * ROLES_PER_BLOCK + 14);
  }

  #[test]
  #[should_panic(expected = "a hydration is 0 to 3")]
  fn r253_a_hydration_above_three_is_refused() {
    let _ = TextureId::for_hydration(BlockId(1), 4, ROLE_SIDE);
  }
}
