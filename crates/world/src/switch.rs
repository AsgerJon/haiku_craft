//! Levers and buttons: a use toggles a lever or presses a button, and a
//! scheduled tick releases a pressed button (Spec 5.7.2; R301). Each of
//! these clicks, by `WorldEvent::PartMoved` (L6277; R612).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::block_updates::solid_face;
use crate::door;
use crate::fence_gate;
use crate::trapdoor;
use crate::World;
use haiku_content::{AttachFace, BlockKind, BlockStateId, PropertyKey};
use haiku_core::{BlockPos, Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks a Stone or Polished Blackstone Button stays pressed: 20 ticks,
/// 1.0 s (L2135). The polished blackstone value is inferred (L2345).
pub(crate) const STONE_HOLD_TICKS: u32 = 20;

/// Ticks a wooden button stays pressed: 30 ticks, 1.5 s (L2136).
pub(crate) const WOOD_HOLD_TICKS: u32 = 30;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The direction a switch in state `s` points out of its mount: up from a
/// floor, down from a ceiling, and the horizontal facing from a wall
/// (L1529, R301).
pub(crate) fn outward(w: &World, s: BlockStateId) -> Direction {
  let face = w.value(s, PropertyKey::AttachFace);
  match AttachFace::from_index(face) {
    AttachFace::Floor => Direction::Up,
    AttachFace::Ceiling => Direction::Down,
    AttachFace::Wall => {
      let facing = w.value(s, PropertyKey::HorizontalFacing);
      Direction::HORIZONTAL[usize::from(facing)]
    }
  }
}

/// The block that the switch in state `s` at `pos` is mounted on (R301).
pub(crate) fn mount(w: &World, pos: BlockPos, s: BlockStateId) -> BlockPos {
  pos.offset(outward(w, s).opposite())
}

/// The mount of the switch at `pos`, or `None` when `pos` holds no switch
/// or lies in an unloaded chunk (R301).
pub(crate) fn mount_of(w: &World, pos: BlockPos) -> Option<BlockPos> {
  let s = w.block(pos)?;
  if !w.kind_of(s).is_switch() {
    return None;
  }
  Some(mount(w, pos, s))
}

/// Whether the switch in state `s` at `pos` has the solid face it needs
/// on its mount (L1529, L1564; R301).
pub(crate) fn supported(w: &World, s: BlockStateId, pos: BlockPos) -> bool {
  let out = outward(w, s);
  solid_face(w, pos.offset(out.opposite()), out)
}

/// Whether the switch at `pos` is on (a lever) or pressed (a button). A
/// cell that holds no switch is not powered (R301).
pub(crate) fn is_powered(w: &World, pos: BlockPos) -> bool {
  let Some(s) = w.block(pos) else {
    return false;
  };
  w.kind_of(s).is_switch() && w.value(s, PropertyKey::Powered) == 1
}

/// The ticks a button of `kind` stays pressed, or `None` for any other
/// kind (L2135, L2136).
fn hold_ticks(kind: BlockKind) -> Option<u32> {
  match kind {
    BlockKind::StoneButton | BlockKind::PolishedBlackstoneButton => {
      Some(STONE_HOLD_TICKS)
    }
    BlockKind::WoodButton(_) => Some(WOOD_HOLD_TICKS),
    _ => None,
  }
}

/// Takes a use on the switch at `pos` (L2134, L2135; R301). A lever
/// toggles. A button that is not pressed is pressed, and its release is
/// scheduled for its hold time; a pressed button takes the use and keeps
/// its release. A wooden or copper door toggles with both of its halves
/// (L1655; R372, R420), and the Iron Door takes no use. A wooden or copper
/// trapdoor toggles (L1657; R373, R420), and the Iron Trapdoor takes no
/// use. Returns `false` when `pos` holds none of these.
pub(crate) fn use_at(w: &mut World, pos: BlockPos) -> bool {
  let Some(s) = w.block(pos) else {
    return false;
  };
  let kind = w.kind_of(s);
  if kind.is_hand_door() {
    door::toggle(w, pos, s);
    return true;
  }
  if kind.is_hand_trapdoor() {
    trapdoor::toggle(w, pos, s);
    return true;
  }
  if kind == BlockKind::Lever {
    let on = w.value(s, PropertyKey::Powered);
    w.part_moved(pos.center(), s, on == 0);
    let next = w.with(s, PropertyKey::Powered, 1 - on);
    w.put(pos, next);
    return true;
  }
  let Some(hold) = hold_ticks(kind) else {
    return false;
  };
  if w.value(s, PropertyKey::Powered) == 0 {
    w.part_moved(pos.center(), s, true);
    let next = w.with(s, PropertyKey::Powered, 1);
    w.put(pos, next);
    w.schedule_state(pos, next, hold);
  }
  true
}

/// The other half of the wooden door at `pos`, or `None` for any other
/// cell (R372).
fn door_pair(w: &World, pos: BlockPos) -> Option<BlockPos> {
  let s = w.block(pos)?;
  if !w.kind_of(s).is_wood_door() {
    return None;
  }
  door::partner(w, pos, s)
}

/// Whether the cell at `pos` holds a copper door or trapdoor, which a hand
/// and power open, but a wind burst does not (R420).
fn is_copper_hand_only(w: &World, pos: BlockPos) -> bool {
  w.block(pos).is_some_and(|s| {
    let kind = w.kind_of(s);
    kind.is_copper_door() || kind.is_copper_trapdoor()
  })
}

/// Takes a wind charge's burst at `centre` on every switch whose cell
/// centre lies within `radius` (L2085, L2134; R367). Each switch takes
/// the use a player's use would give it, so a wooden door takes the burst
/// (R372), and so does a wooden trapdoor (R373). A copper door or trapdoor
/// does not: the spec names only the wood door for wind charges (L1655,
/// L2162; R420). A door's two halves take it once, and the burst does not
/// toggle a door twice. A fence gate takes it too (L2085, L2162; R625), and
/// opens away from `centre`. Returns how many took it.
pub(crate) fn burst_at(w: &mut World, centre: Vec3, radius: f64) -> u32 {
  let reach = Vec3::new(radius, radius, radius);
  let low = BlockPos::containing(centre - reach);
  let high = BlockPos::containing(centre + reach);
  let mut used = 0;
  let mut done: Vec<BlockPos> = Vec::new();
  for x in low.x..=high.x {
    for y in low.y..=high.y {
      for z in low.z..=high.z {
        let pos = BlockPos::new(x, y, z);
        if (pos.center() - centre).length() > radius {
          continue;
        }
        if done.contains(&pos) || is_copper_hand_only(w, pos) {
          continue;
        }
        let pair = door_pair(w, pos);
        if fence_gate::use_at(w, pos, centre) || use_at(w, pos) {
          used += 1;
          done.push(pos);
          done.extend(pair);
        }
      }
    }
  }
  used
}

/// Releases the button at `pos` when its scheduled tick runs (L2135,
/// L2136; R301). The cell is checked again: a cell that no longer holds a
/// pressed button does nothing.
pub(crate) fn release_tick(w: &mut World, pos: BlockPos) {
  let Some(s) = w.block(pos) else {
    return;
  };
  if !w.kind_of(s).is_button() {
    return;
  }
  if w.value(s, PropertyKey::Powered) == 1 {
    w.part_moved(pos.center(), s, false);
    let next = w.with(s, PropertyKey::Powered, 0);
    w.put(pos, next);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, moved, put_kind};
  use crate::SetBlockFlags;
  use haiku_content::{CopperStage, WoodType};

  /// Places a lever on a wall: `facing` is the horizontal index that
  /// points away from the wall.
  fn wall_lever(w: &mut World, pos: BlockPos, facing: u8) {
    let s = w.state_of(BlockKind::Lever);
    let s = w.with(s, PropertyKey::AttachFace, AttachFace::Wall.index());
    let s = w.with(s, PropertyKey::HorizontalFacing, facing);
    w.set_block(pos, s, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
  }

  /// Whether the button at `pos` is pressed.
  fn pressed(w: &World, pos: BlockPos) -> bool {
    is_powered(w, pos)
  }

  /// Advances `n` game ticks, running the due scheduled ticks.
  fn run_ticks(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  #[test]
  fn r301_toggling_a_lever_changes_its_power() {
    let mut w = flat_world();
    let lever = BlockPos::new(0, 64, 0);
    let beside = BlockPos::new(1, 64, 0);
    put_kind(&mut w, lever, BlockKind::Lever);
    assert_eq!(w.power_at(beside), 0, "off");
    assert!(use_at(&mut w, lever), "the lever takes the use");
    assert_eq!(w.power_at(beside), 15, "on");
    assert!(use_at(&mut w, lever));
    assert_eq!(w.power_at(beside), 0, "off again");
  }

  #[test]
  fn r301_a_lever_powers_an_adjacent_dust_cell() {
    let mut w = flat_world();
    let lever = BlockPos::new(0, 64, 0);
    put_kind(&mut w, BlockPos::new(1, 64, 0), BlockKind::RedstoneWire);
    put_kind(&mut w, BlockPos::new(2, 64, 0), BlockKind::RedstoneWire);
    put_kind(&mut w, lever, BlockKind::Lever);
    assert_eq!(w.power_at(BlockPos::new(1, 64, 0)), 0, "dust is off");
    use_at(&mut w, lever);
    assert_eq!(w.power_at(BlockPos::new(1, 64, 0)), 15, "beside");
    assert_eq!(w.power_at(BlockPos::new(2, 64, 0)), 14, "one step on");
    use_at(&mut w, lever);
    assert_eq!(w.power_at(BlockPos::new(1, 64, 0)), 0, "released");
  }

  #[test]
  fn r301_a_wall_lever_powers_the_cube_it_is_mounted_on() {
    let mut w = flat_world();
    let mount = BlockPos::new(3, 64, 0);
    put_kind(&mut w, mount, BlockKind::Rock(haiku_content::RockKind::Stone));
    let lever = BlockPos::new(4, 64, 0);
    wall_lever(&mut w, lever, 1);
    let above = BlockPos::new(3, 65, 0);
    put_kind(&mut w, above, BlockKind::RedstoneWire);
    assert_eq!(w.power_at(above), 0, "off");
    use_at(&mut w, lever);
    assert_eq!(w.power_at(mount), 15, "the mount is strongly powered");
    assert_eq!(w.power_at(above), 15, "the cube carries it to dust");
  }

  #[test]
  fn r301_a_wall_lever_pops_when_its_mount_is_removed() {
    let mut w = flat_world();
    let mount = BlockPos::new(3, 64, 0);
    put_kind(&mut w, mount, BlockKind::Rock(haiku_content::RockKind::Stone));
    let lever = BlockPos::new(4, 64, 0);
    wall_lever(&mut w, lever, 1);
    assert_eq!(w.kind_at(lever), Some(BlockKind::Lever));
    w.set_block(mount, BlockStateId::AIR, SetBlockFlags::DEFAULT)
      .expect("loaded");
    assert_eq!(w.kind_at(lever), Some(BlockKind::Air), "the lever pops");
  }

  #[test]
  fn r301_a_stone_button_releases_after_exactly_20_ticks() {
    let mut w = flat_world();
    let button = BlockPos::new(0, 64, 0);
    let beside = BlockPos::new(1, 64, 0);
    put_kind(&mut w, button, BlockKind::StoneButton);
    assert!(use_at(&mut w, button));
    assert!(pressed(&w, button));
    assert_eq!(w.power_at(beside), 15, "pressed gives 15");
    run_ticks(&mut w, 19);
    assert!(pressed(&w, button), "still pressed after 19 ticks");
    run_ticks(&mut w, 1);
    assert!(!pressed(&w, button), "released after 20 ticks");
    assert_eq!(w.power_at(beside), 0, "and gives nothing");
  }

  #[test]
  fn r301_a_polished_blackstone_button_also_holds_20_ticks() {
    let mut w = flat_world();
    let button = BlockPos::new(0, 64, 0);
    put_kind(&mut w, button, BlockKind::PolishedBlackstoneButton);
    use_at(&mut w, button);
    run_ticks(&mut w, 19);
    assert!(pressed(&w, button), "still pressed after 19 ticks");
    run_ticks(&mut w, 1);
    assert!(!pressed(&w, button), "released after 20 ticks");
  }

  #[test]
  fn r301_a_wooden_button_releases_after_exactly_30_ticks() {
    let mut w = flat_world();
    let button = BlockPos::new(0, 64, 0);
    put_kind(&mut w, button, BlockKind::WoodButton(WoodType::Oak));
    assert!(use_at(&mut w, button));
    run_ticks(&mut w, 29);
    assert!(pressed(&w, button), "still pressed after 29 ticks");
    run_ticks(&mut w, 1);
    assert!(!pressed(&w, button), "released after 30 ticks");
  }

  #[test]
  fn r301_a_press_on_a_pressed_button_keeps_the_first_release() {
    let mut w = flat_world();
    let button = BlockPos::new(0, 64, 0);
    put_kind(&mut w, button, BlockKind::StoneButton);
    use_at(&mut w, button);
    run_ticks(&mut w, 5);
    assert!(use_at(&mut w, button), "a pressed button takes the use");
    run_ticks(&mut w, 14);
    assert!(pressed(&w, button), "the first press still holds at 19");
    run_ticks(&mut w, 1);
    assert!(!pressed(&w, button), "released at 20, not 25");
  }

  #[test]
  fn r301_breaking_a_pressed_button_drops_its_old_release() {
    let mut w = flat_world();
    let button = BlockPos::new(0, 64, 0);
    put_kind(&mut w, button, BlockKind::StoneButton);
    use_at(&mut w, button);
    run_ticks(&mut w, 5);
    put_kind(&mut w, button, BlockKind::Air);
    put_kind(&mut w, button, BlockKind::StoneButton);
    run_ticks(&mut w, 1);
    // The first press is due at 20; the new press at tick 6 is due at 26.
    use_at(&mut w, button);
    run_ticks(&mut w, 14);
    assert!(pressed(&w, button), "the old release did not fire early");
    run_ticks(&mut w, 6);
    assert!(!pressed(&w, button), "the new press releases at its own 20");
  }

  #[test]
  fn r301_a_switch_is_not_powered_when_its_cell_holds_no_switch() {
    let mut w = flat_world();
    let air = BlockPos::new(5, 64, 5);
    assert!(!is_powered(&w, air));
    assert!(!use_at(&mut w, air), "air takes no use");
    put_kind(&mut w, air, BlockKind::Rock(haiku_content::RockKind::Stone));
    assert!(!use_at(&mut w, air), "stone takes no use");
  }

  #[test]
  fn r367_a_wind_burst_toggles_a_lever_within_reach() {
    let mut w = flat_world();
    let lever = BlockPos::new(0, 64, 0);
    put_kind(&mut w, lever, BlockKind::Lever);
    let centre = lever.center();
    assert_eq!(burst_at(&mut w, centre, 1.2), 1, "the lever takes it");
    assert_eq!(w.power_at(BlockPos::new(1, 64, 0)), 15, "the lever is on");
  }

  /// Places a door of `kind` with its lower cell at `lower` and its upper
  /// cell above, settling both before any update runs (R372).
  fn put_door_pair(w: &mut World, lower: BlockPos, kind: BlockKind) {
    let s = w.state_of(kind);
    let upper = lower.offset(haiku_core::Direction::Up);
    let up = w.with(s, PropertyKey::DoubleBlockHalf, 1);
    w.put_quiet(lower, s);
    w.put_quiet(upper, up);
    w.notify(&[lower, upper]);
    w.process_light(usize::MAX);
  }

  #[test]
  fn r372_a_wind_burst_toggles_a_wooden_door_once() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    put_door_pair(&mut w, lower, BlockKind::WoodDoor(WoodType::Oak));
    let upper = BlockPos::new(0, 65, 0);
    assert_eq!(burst_at(&mut w, lower.center(), 1.2), 1, "one door");
    let open_lower = w.block(lower).expect("loaded");
    assert_eq!(w.value(open_lower, PropertyKey::Open), 1, "lower open");
    let open_upper = w.block(upper).expect("loaded");
    assert_eq!(w.value(open_upper, PropertyKey::Open), 1, "upper open");
  }

  #[test]
  fn r372_a_wind_burst_leaves_the_iron_door_shut() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    put_door_pair(&mut w, lower, BlockKind::IronDoor);
    assert_eq!(burst_at(&mut w, lower.center(), 1.2), 0, "no toggle");
    let s = w.block(lower).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Open), 0, "still shut");
  }

  #[test]
  fn r373_a_use_opens_and_closes_a_wooden_trapdoor() {
    let mut w = flat_world();
    let trap = BlockPos::new(0, 64, 0);
    put_kind(&mut w, trap, BlockKind::WoodTrapdoor(WoodType::Oak));
    assert!(use_at(&mut w, trap), "the use takes it");
    let s = w.block(trap).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Open), 1, "open");
    assert!(use_at(&mut w, trap), "a second use takes it too");
    let s = w.block(trap).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Open), 0, "shut again");
  }

  #[test]
  fn r373_the_iron_trapdoor_takes_no_use() {
    let mut w = flat_world();
    let trap = BlockPos::new(0, 64, 0);
    put_kind(&mut w, trap, BlockKind::IronTrapdoor);
    assert!(!use_at(&mut w, trap), "no hand opens it");
    let s = w.block(trap).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Open), 0, "still shut");
  }

  #[test]
  fn r373_a_wind_burst_toggles_a_wooden_trapdoor_once() {
    let mut w = flat_world();
    let trap = BlockPos::new(0, 64, 0);
    put_kind(&mut w, trap, BlockKind::WoodTrapdoor(WoodType::Birch));
    assert_eq!(burst_at(&mut w, trap.center(), 1.2), 1, "one trapdoor");
    let s = w.block(trap).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Open), 1, "open");
  }

  #[test]
  fn r373_a_wind_burst_leaves_the_iron_trapdoor_shut() {
    let mut w = flat_world();
    let trap = BlockPos::new(0, 64, 0);
    put_kind(&mut w, trap, BlockKind::IronTrapdoor);
    assert_eq!(burst_at(&mut w, trap.center(), 1.2), 0, "no toggle");
    let s = w.block(trap).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Open), 0, "still shut");
  }

  #[test]
  fn r420_a_wind_burst_leaves_a_copper_door_shut() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    let kind = BlockKind::CopperDoor(CopperStage::Unaffected);
    put_door_pair(&mut w, lower, kind);
    assert_eq!(burst_at(&mut w, lower.center(), 1.2), 0, "no toggle");
    let s = w.block(lower).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Open), 0, "still shut");
  }

  #[test]
  fn r423_a_wind_burst_leaves_a_waxed_copper_door_shut() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    let kind = BlockKind::WaxedCopperDoor(CopperStage::Exposed);
    put_door_pair(&mut w, lower, kind);
    assert_eq!(burst_at(&mut w, lower.center(), 1.2), 0, "no toggle");
    let s = w.block(lower).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Open), 0, "still shut");
  }

  #[test]
  fn r420_a_use_opens_a_copper_trapdoor_and_a_wind_burst_passes_it() {
    let mut w = flat_world();
    let trap = BlockPos::new(0, 64, 0);
    let kind = BlockKind::CopperTrapdoor(CopperStage::Exposed);
    put_kind(&mut w, trap, kind);
    assert_eq!(burst_at(&mut w, trap.center(), 1.2), 0, "the burst passes");
    let s = w.block(trap).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Open), 0, "still shut");
    assert!(use_at(&mut w, trap), "a use takes it");
    let s = w.block(trap).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Open), 1, "open");
  }

  #[test]
  fn r367_a_wind_burst_leaves_a_lever_out_of_reach() {
    let mut w = flat_world();
    let lever = BlockPos::new(5, 64, 5);
    put_kind(&mut w, lever, BlockKind::Lever);
    let centre = BlockPos::new(0, 64, 0).center();
    assert_eq!(burst_at(&mut w, centre, 1.2), 0, "too far for the burst");
    assert_eq!(w.power_at(BlockPos::new(6, 64, 5)), 0, "still off");
  }

  #[test]
  fn r612_a_button_clicks_when_it_is_pressed_and_when_it_is_released() {
    let mut w = flat_world();
    let button = BlockPos::new(0, 64, 0);
    put_kind(&mut w, button, BlockKind::StoneButton);
    w.drain_events();
    use_at(&mut w, button);
    use_at(&mut w, button);
    let kind = BlockKind::StoneButton;
    assert_eq!(moved(&mut w), [(kind, true)], "one click for two uses");
    run_ticks(&mut w, 19);
    assert!(moved(&mut w).is_empty(), "it is held");
    run_ticks(&mut w, 1);
    assert_eq!(moved(&mut w), [(kind, false)], "released");
  }

  #[test]
  fn r612_a_wind_burst_is_heard_at_the_door_and_the_lever_it_moves() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    let door = BlockKind::WoodDoor(WoodType::Oak);
    put_door_pair(&mut w, lower, door);
    w.drain_events();
    burst_at(&mut w, lower.center(), 1.2);
    assert_eq!(moved(&mut w), [(door, true)], "both halves in reach");
    let lever = BlockPos::new(5, 64, 5);
    put_kind(&mut w, lever, BlockKind::Lever);
    burst_at(&mut w, lever.center(), 1.2);
    assert_eq!(moved(&mut w), [(BlockKind::Lever, true)]);
  }
}
