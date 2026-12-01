//! Rails (Spec 5.12.1, L1534, L2294 to L2299; R310): the shape each rail
//! takes from its neighbours, and the `Powered` flag of the Powered and
//! Activator Rails.
//!
//! A rail links to a rail beside it on the flat, to a rail one block higher
//! beside it when the cell above the rail is open (a climb), and to a rail
//! one block lower beside it when the cell beside it is open (a fall). These
//! are the rules of Redstone Wire (R300); a link reads the same from both
//! ends. A rail takes the straight shape of the axis its links lie on, with
//! the slope its links give, or a curve when it links on two axes at once
//! (APPROX, R310: the spec gives no rule for the shape).
//!
//! A Powered Rail or an Activator Rail is powered when a redstone signal
//! reaches it, or when a rail of its own kind within `CHAIN_REACH` rails
//! along its links, in either direction, receives one (L2295). A rail gives
//! no power, so a changed flag is written with light work only.
//!
//! The Detector Rail gives 15 while its `Powered` flag is set (L2296). Only
//! a cart could set that flag, and no cart exists, so it stays off (gap,
//! R310).
//! The cart effects (the boost and brake, the activation, the detector's
//! reading, and the 20 tick recheck) are gaps.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::redstone::{self, MAX_POWER};
use crate::World;
use haiku_content::{
  BlockKind, BlockStateId, PropertyKey, RailShape, StateFlags,
};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The rails a signal may travel along a chain in each direction (L2295,
/// R310: "within 8 rails in a line").
pub(crate) const CHAIN_REACH: usize = 8;

/// The horizontal sides in the order of the `links` array: north, east,
/// south, west (R310).
const SIDES: [Direction; 4] = [
  Direction::North,
  Direction::East,
  Direction::South,
  Direction::West,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How a rail links to a rail beside it (R310).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Climb {
  /// The other rail is at the same height.
  Flat,
  /// The other rail is one block higher, and this rail climbs to it.
  Up,
  /// The other rail is one block lower, and this rail falls to it.
  Down,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether the cell at `pos` holds a rail of any kind (L1751).
fn is_rail(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos).is_some_and(BlockKind::is_rail)
}

/// Whether the cell at `pos` is a full cube, which holds the cell above a
/// climb and the cell beside a fall closed (`FULL_CUBE`, L2124).
fn is_cube(w: &World, pos: BlockPos) -> bool {
  w.info_at(pos)
    .is_some_and(|i| i.flags.contains(StateFlags::FULL_CUBE))
}

/// The index of side `d` in the `links` array (R310).
///
/// # Panics
///
/// When `d` is up or down; callers pass horizontal sides only.
fn slot(d: Direction) -> usize {
  SIDES
    .iter()
    .position(|&s| s == d)
    .expect("a horizontal side")
}

/// The link of the rail at `pos` toward side `d`: the rail it joins and how
/// (R310). None when no rail joins that side.
fn link(
  w: &World,
  pos: BlockPos,
  d: Direction,
) -> Option<(BlockPos, Climb)> {
  let beside = pos.offset(d);
  if is_rail(w, beside) {
    return Some((beside, Climb::Flat));
  }
  let up = beside.offset(Direction::Up);
  if !is_cube(w, pos.offset(Direction::Up)) && is_rail(w, up) {
    return Some((up, Climb::Up));
  }
  let down = beside.offset(Direction::Down);
  if !is_cube(w, beside) && is_rail(w, down) {
    return Some((down, Climb::Down));
  }
  None
}

/// The links of the rail at `pos`, by side in the `SIDES` order (R310).
fn links(w: &World, pos: BlockPos) -> [Option<Climb>; 4] {
  let mut out = [None; 4];
  for (i, d) in SIDES.iter().copied().enumerate() {
    out[i] = link(w, pos, d).map(|(_, climb)| climb);
  }
  out
}

/// The shape a rail takes from its links (L1534; APPROX, R310). Two links
/// on two axes give the curve that joins them. Otherwise the rail takes the
/// axis of its links (north-south when it has none), and it slopes when one
/// end of that axis climbs or the other end falls.
fn shape_from(ls: [Option<Climb>; 4]) -> RailShape {
  let [n, e, s, w] = ls;
  let count = ls.iter().filter(|l| l.is_some()).count();
  let ns_pair = n.is_some() || s.is_some();
  let ew_pair = e.is_some() || w.is_some();
  if count == 2 && ns_pair && ew_pair {
    return if n.is_some() && e.is_some() {
      RailShape::NorthEast
    } else if n.is_some() {
      RailShape::NorthWest
    } else if e.is_some() {
      RailShape::SouthEast
    } else {
      RailShape::SouthWest
    };
  }
  let ns = n.is_some() && s.is_some();
  let ew = e.is_some() && w.is_some();
  let along_ns = if ns {
    true
  } else if ew {
    false
  } else {
    !ew_pair
  };
  let (plus, minus) = if along_ns { (n, s) } else { (e, w) };
  let up_plus = plus == Some(Climb::Up) || minus == Some(Climb::Down);
  let up_minus = minus == Some(Climb::Up) || plus == Some(Climb::Down);
  match (along_ns, up_plus && !up_minus, up_minus && !up_plus) {
    (true, true, _) => RailShape::AscendingNorth,
    (true, false, true) => RailShape::AscendingSouth,
    (true, false, false) => RailShape::NorthSouth,
    (false, true, _) => RailShape::AscendingEast,
    (false, false, true) => RailShape::AscendingWest,
    (false, false, false) => RailShape::EastWest,
  }
}

/// The sides a rail keeps for its chain: the two sides of its straight axis
/// that it links, or the two sides of its curve (R310). A chain never passes
/// a side that the shape drops.
fn kept_dirs(w: &World, pos: BlockPos) -> Vec<Direction> {
  let ls = links(w, pos);
  let sides: [Direction; 2] = match shape_from(ls) {
    RailShape::NorthSouth
    | RailShape::AscendingNorth
    | RailShape::AscendingSouth => [Direction::North, Direction::South],
    RailShape::EastWest
    | RailShape::AscendingEast
    | RailShape::AscendingWest => [Direction::East, Direction::West],
    RailShape::SouthEast => [Direction::South, Direction::East],
    RailShape::SouthWest => [Direction::South, Direction::West],
    RailShape::NorthWest => [Direction::North, Direction::West],
    RailShape::NorthEast => [Direction::North, Direction::East],
  };
  sides
    .iter()
    .copied()
    .filter(|&d| ls[slot(d)].is_some())
    .collect()
}

/// The rails of `kind` that the chain from `pos` reaches in direction `d`,
/// nearest first, up to `CHAIN_REACH` of them (L2295; R310). The chain
/// follows the links and stops at a rail of another kind, or at one that
/// drops the link back toward the rail before it.
fn chain_from(
  w: &World,
  pos: BlockPos,
  kind: BlockKind,
  d: Direction,
) -> Vec<BlockPos> {
  let mut out = Vec::new();
  let mut cur = pos;
  let mut dir = d;
  while out.len() < CHAIN_REACH {
    let Some((next, _)) = link(w, cur, dir) else {
      break;
    };
    if w.kind_at(next) != Some(kind) {
      break;
    }
    let back = dir.opposite();
    let kept = kept_dirs(w, next);
    if !kept.contains(&back) {
      break;
    }
    out.push(next);
    let Some(&cont) = kept.iter().find(|&&k| k != back) else {
      break;
    };
    cur = next;
    dir = cont;
  }
  out
}

/// Whether a redstone signal reaches the rail at `pos` (L2295; R310): the
/// rail's own cell, or a rail of its kind within its chain, receives power.
fn signal_reaches(w: &World, pos: BlockPos, kind: BlockKind) -> bool {
  if redstone::power_at(w, pos) > 0 {
    return true;
  }
  kept_dirs(w, pos).into_iter().any(|d| {
    chain_from(w, pos, kind, d)
      .into_iter()
      .any(|c| redstone::power_at(w, c) > 0)
  })
}

/// Whether the cell at `pos` holds a Detector Rail (L2150; R310).
pub(crate) fn is_detector(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos).is_some_and(BlockKind::is_detector_rail)
}

/// The power a Detector Rail at `pos` gives (L2296, L2150; R310): 15 while
/// its `Powered` flag is set, and 0 otherwise and for any other cell. Only a
/// cart sets the flag, and no cart exists, so the flag stays off (gap).
pub(crate) fn detector_output(w: &World, pos: BlockPos) -> u8 {
  match w.block(pos) {
    Some(s)
      if w.kind_of(s).is_detector_rail()
        && w.value(s, PropertyKey::Powered) == 1 =>
    {
      MAX_POWER
    }
    _ => 0,
  }
}

/// The block that a Detector Rail at `pos` gives its strong power to: the
/// block beneath it (APPROX, R310, as a pressure plate, R302).
pub(crate) fn detector_mount(pos: BlockPos) -> BlockPos {
  pos.offset(Direction::Down)
}

/// The state `s` of the rail at `pos` with its shape set from its links
/// (L1534; R310).
pub(crate) fn shape(
  w: &World,
  s: BlockStateId,
  pos: BlockPos,
) -> BlockStateId {
  let shape = shape_from(links(w, pos));
  w.with(s, PropertyKey::RailShape, shape.index())
}

/// Settles the `Powered` flags of the chain that `pos` belongs to (L2295;
/// R310): the rail at `pos` and each rail of its kind within `CHAIN_REACH`
/// along its links. A flag that changes is written with light work only, as
/// a rail gives no power and no neighbour needs the change. A cell that is
/// not a Powered or Activator Rail does nothing.
pub(crate) fn settle_chain(w: &mut World, pos: BlockPos) {
  let Some(kind) = w.kind_at(pos) else {
    return;
  };
  if !kind.is_chain_rail() {
    return;
  }
  let mut cells = vec![pos];
  for d in kept_dirs(w, pos) {
    cells.extend(chain_from(w, pos, kind, d));
  }
  for cell in cells {
    let Some(s) = w.block(cell) else {
      continue;
    };
    let want = u8::from(signal_reaches(w, cell, kind));
    if w.value(s, PropertyKey::Powered) != want {
      let next = w.with(s, PropertyKey::Powered, want);
      w.put_quiet(cell, next);
    }
  }
}

/// Queues the rails beside the full cube at `pos` (R310). A cube that a
/// source touches carries the power to a rail beside it (L2124), as it does
/// to the dust beside it (`redstone::wake_wire_beside`).
pub(crate) fn wake_beside(w: &mut World, pos: BlockPos) {
  for d in Direction::ALL {
    let n = pos.offset(d);
    if is_rail(w, n) {
      w.queue_update(n);
    }
  }
}

/// Queues the rails that link through `pos` (R310): the rails one block
/// diagonal from `pos`, one block up or down and one block to the side. A
/// change at `pos` can change the climb or the fall of such a rail, and the
/// six neighbours of `pos` are queued by `World::queue_updates` already.
pub(crate) fn queue_linked_rails(w: &mut World, pos: BlockPos) {
  for d in SIDES {
    for v in [Direction::Up, Direction::Down] {
      let p = pos.offset(d).offset(v);
      if is_rail(w, p) {
        w.queue_update(p);
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind};
  use crate::SetBlockFlags;
  use haiku_content::{MineralKind, RockKind};

  /// The shape of the rail at `pos`.
  fn shape_of(w: &World, pos: BlockPos) -> RailShape {
    let s = w.block(pos).expect("loaded");
    RailShape::from_index(w.value(s, PropertyKey::RailShape))
  }

  /// The `Powered` flag of the rail at `pos`.
  fn powered(w: &World, pos: BlockPos) -> u8 {
    let s = w.block(pos).expect("loaded");
    w.value(s, PropertyKey::Powered)
  }

  /// The Redstone Block kind, a strong source of 15 (L2141).
  fn source() -> BlockKind {
    BlockKind::MineralBlock(MineralKind::Redstone)
  }

  /// The stone kind, a full cube.
  fn stone() -> BlockKind {
    BlockKind::Rock(RockKind::Stone)
  }

  /// Places a Powered Rail at each of `xs`, on the floor row y 64, z 0.
  fn rails_at(w: &mut World, kind: BlockKind, xs: &[i32]) {
    for &x in xs {
      put_kind(w, BlockPos::new(x, 64, 0), kind);
    }
  }

  #[test]
  fn r310_a_lone_rail_is_straight_north_south() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, 0), BlockKind::Rail);
    assert_eq!(shape_of(&w, BlockPos::new(0, 64, 0)), RailShape::NorthSouth);
  }

  #[test]
  fn r310_two_rails_placed_in_a_line_connect() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, 0), BlockKind::Rail);
    put_kind(&mut w, BlockPos::new(1, 64, 0), BlockKind::Rail);
    let a = BlockPos::new(0, 64, 0);
    let b = BlockPos::new(1, 64, 0);
    assert_eq!(shape_of(&w, a), RailShape::EastWest, "the first joins east");
    assert_eq!(
      shape_of(&w, b),
      RailShape::EastWest,
      "the second joins west"
    );
    assert_eq!(link(&w, a, Direction::East).map(|l| l.0), Some(b));
    assert_eq!(link(&w, b, Direction::West).map(|l| l.0), Some(a));
  }

  #[test]
  fn r310_a_rail_that_joins_two_axes_takes_the_curve_between_them() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, 0), BlockKind::Rail);
    put_kind(&mut w, BlockPos::new(1, 64, 0), BlockKind::Rail);
    put_kind(&mut w, BlockPos::new(0, 64, 1), BlockKind::Rail);
    assert_eq!(
      shape_of(&w, BlockPos::new(0, 64, 0)),
      RailShape::SouthEast,
      "east and south make the south-east curve (APPROX)"
    );
  }

  #[test]
  fn r310_a_rail_climbs_to_a_higher_rail_and_the_upper_one_slopes_back() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(1, 64, 0), stone());
    put_kind(&mut w, BlockPos::new(1, 65, 0), BlockKind::Rail);
    put_kind(&mut w, BlockPos::new(0, 64, 0), BlockKind::Rail);
    assert_eq!(
      shape_of(&w, BlockPos::new(0, 64, 0)),
      RailShape::AscendingEast,
      "the lower rail rises east"
    );
    assert_eq!(
      shape_of(&w, BlockPos::new(1, 65, 0)),
      RailShape::AscendingEast,
      "the upper rail rises east too"
    );
  }

  #[test]
  fn r310_a_rail_on_a_cube_with_nothing_open_above_it_does_not_climb() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 65, 0), stone());
    put_kind(&mut w, BlockPos::new(1, 64, 0), stone());
    put_kind(&mut w, BlockPos::new(1, 65, 0), BlockKind::Rail);
    put_kind(&mut w, BlockPos::new(0, 64, 0), BlockKind::Rail);
    assert_eq!(
      shape_of(&w, BlockPos::new(0, 64, 0)),
      RailShape::NorthSouth,
      "a cube above the lower rail stops the climb (APPROX)"
    );
  }

  #[test]
  fn r310_a_rail_needs_a_solid_top_below_it() {
    let mut w = flat_world();
    let high = BlockPos::new(3, 70, 3);
    put_kind(&mut w, high, BlockKind::Rail);
    assert_eq!(w.block(high), Some(BlockStateId::AIR), "no floor, no rail");
  }

  #[test]
  fn r310_a_lever_powers_a_rail_chain_up_to_8_rails_away() {
    let mut w = flat_world();
    let lever = BlockPos::new(0, 64, 0);
    put_kind(&mut w, lever, BlockKind::Lever);
    rails_at(&mut w, BlockKind::PoweredRail, &(1..=9).collect::<Vec<_>>());
    assert_eq!(powered(&w, BlockPos::new(9, 64, 0)), 0, "the lever is off");
    assert!(w.use_switch(lever), "the lever takes the use");
    assert_eq!(powered(&w, BlockPos::new(1, 64, 0)), 1, "beside the lever");
    assert_eq!(
      powered(&w, BlockPos::new(9, 64, 0)),
      1,
      "eight rails along the chain"
    );
    assert!(w.use_switch(lever));
    assert_eq!(powered(&w, BlockPos::new(9, 64, 0)), 0, "released");
  }

  #[test]
  fn r310_a_powered_rail_nine_rails_from_the_signal_is_not_powered() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, 0), BlockKind::Lever);
    rails_at(&mut w, BlockKind::PoweredRail, &(1..=10).collect::<Vec<_>>());
    assert!(w.use_switch(BlockPos::new(0, 64, 0)));
    assert_eq!(powered(&w, BlockPos::new(9, 64, 0)), 1, "eighth rail");
    assert_eq!(powered(&w, BlockPos::new(10, 64, 0)), 0, "ninth rail");
  }

  #[test]
  fn r310_a_chain_passes_only_through_rails_of_its_own_kind() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, 0), BlockKind::Lever);
    put_kind(&mut w, BlockPos::new(1, 64, 0), BlockKind::PoweredRail);
    put_kind(&mut w, BlockPos::new(2, 64, 0), BlockKind::ActivatorRail);
    put_kind(&mut w, BlockPos::new(3, 64, 0), BlockKind::PoweredRail);
    assert!(w.use_switch(BlockPos::new(0, 64, 0)));
    assert_eq!(powered(&w, BlockPos::new(1, 64, 0)), 1, "beside the lever");
    assert_eq!(
      powered(&w, BlockPos::new(3, 64, 0)),
      0,
      "the activator rail breaks the chain (APPROX)"
    );
  }

  #[test]
  fn r310_a_powered_rail_beside_a_carrying_cube_is_powered() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(6, 64, 0), BlockKind::PoweredRail);
    put_kind(&mut w, BlockPos::new(5, 64, 0), stone());
    assert_eq!(powered(&w, BlockPos::new(6, 64, 0)), 0, "no source yet");
    put_kind(&mut w, BlockPos::new(5, 65, 0), source());
    assert_eq!(
      powered(&w, BlockPos::new(6, 64, 0)),
      1,
      "the cube carries the strong power to the rail beside it (L2124)"
    );
  }

  #[test]
  fn r310_the_detector_rail_outputs_0_without_a_cart() {
    let mut w = flat_world();
    let detector = BlockPos::new(0, 64, 0);
    let dust = BlockPos::new(1, 64, 0);
    put_kind(&mut w, dust, BlockKind::RedstoneWire);
    put_kind(&mut w, detector, BlockKind::DetectorRail);
    assert_eq!(powered(&w, detector), 0, "no cart, so the flag is off");
    assert_eq!(detector_output(&w, detector), 0, "the output is 0");
    assert_eq!(w.power_at(dust), 0, "the dust beside it is unpowered");
  }

  #[test]
  fn r310_a_detector_flag_gives_15_to_the_dust_beside_it() {
    let mut w = flat_world();
    let detector = BlockPos::new(0, 64, 0);
    let dust = BlockPos::new(1, 64, 0);
    put_kind(&mut w, dust, BlockKind::RedstoneWire);
    put_kind(&mut w, detector, BlockKind::DetectorRail);
    let s = w.state_of(BlockKind::DetectorRail);
    let on = w.with(s, PropertyKey::Powered, 1);
    w.set_block(detector, on, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
    assert_eq!(w.power_at(dust), 15, "the flag gives 15 (L2296)");
  }
}
