//! StepRules: which steps a creature takes on its way (R574, R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, Direction};

use crate::drop_rule::DropRule;
use crate::nav_block::PX;
use crate::nav_traits::NavTraits;
use crate::nav_view::{cell_of, NavView};
use crate::purpose::Purpose;
use crate::route_step::RouteStep;
use crate::stand::{head_room, Stand, FLOOR_PX};
use crate::step_kind::{StepKind, RISE_PX, STEP_PX, SWIM_RISE_PX};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The steps that may lead out of a place: one through each side of its
/// column, and one up and one down a ladder (R577).
const STEPS: usize = 6;

/// The deepest drop of a step, in pixels: 3 cells, which the game's
/// villagers accept (villager document, 16.2).
const DROP_PX: i32 = 48;

/// The cost of a level step, the unit of the others (APPROX, as they are).
pub(crate) const WALK_COST: u32 = 10;

/// What a jump up adds to it.
const CLIMB_COST: u32 = 10;

/// What each cell of a drop adds to it.
const DROP_COST: u32 = 5;

/// What deep water adds to it: swimming is slower than walking.
const SWIM_COST: u32 = 20;

/// What a door that has to be opened adds to it.
const DOOR_COST: u32 = 20;

/// How much higher than a jump a body bobs that climbs out of water, in
/// pixels: 0.3 blocks a tick is 4.8. Under a ceiling less than that over its
/// head it never comes to rest on the bank (R577).
const POP_PX: i32 = 5;

/// What a jump that starts on farmland adds under the careful rules: a
/// jump that falls short comes down on the field (APPROX; R577).
const FIELD_COST: u32 = 40;

/// The cost of a step along a ladder, onto it or off it (APPROX; R577).
const RUNG_COST: u32 = 20;

/// What a cell adds that is used only if no other way exists: a cobweb, or
/// one beside lava (villager document, 16.3; R577). A way without such a
/// cell costs less however long it is, and 4,096 cells with both still fit
/// a `u32`.
const LAST_RESORT: u32 = 500_000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The rules for a step into a neighbour column (R574): which drops it may
/// take, and the room the body needs. A walker opens wooden and copper
/// doors (villager document, 4.2), swims, and keeps out of shunned cells.
///
/// Steps go north, east, south and west only, so that a body on the line
/// between two middles of cells touches no third cell. On a ladder they go
/// up and down as well (R577).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StepRules {
  /// Whether it takes a step that nothing leads back from (R577).
  drops: DropRule,
  /// Whether it goes onto ladders (villager document, 16.4; R577).
  climbs: bool,
  /// Whether it moves the doors that stand in its way. Only a look at a
  /// shelter does not (villager document, 16.1; R577).
  doors: bool,
  /// The room over the floor that the body needs, in pixels.
  head: i32,
  /// Whether the rules of the switch "Smarter villagers" hold (villager
  /// document, 16.2 and 16.3; R577).
  careful: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The side of the column of `a` on which the column of `b` lies next to
/// it, by its index in `Direction::HORIZONTAL`, whatever their heights.
pub(crate) fn side_between(a: BlockPos, b: BlockPos) -> Option<usize> {
  Direction::HORIZONTAL.iter().position(|side| {
    let (dx, _, dz) = side.offset();
    (b.x - a.x, b.z - a.z) == (dx, dz)
  })
}

impl StepRules {
  /// The rules without the switch "Smarter villagers" for a body `height`
  /// blocks high.
  pub(crate) fn plain(height: f64) -> StepRules {
    StepRules {
      drops: DropRule::Free,
      climbs: false,
      doors: true,
      head: head_room(height),
      careful: false,
    }
  }

  /// The rules with that switch on, for a body `height` blocks high: no
  /// step is taken that nothing leads back from, nothing jumps or falls
  /// onto farmland, cobwebs and the cells beside lava are the last resort,
  /// and no way leads over the top of a fence, on which a body finds no
  /// hold (villager document, 16.2, 16.3 and 16.10; R577). `bound_for` adds
  /// what an errand allows.
  pub(crate) fn careful(height: f64) -> StepRules {
    StepRules {
      drops: DropRule::Never,
      climbs: false,
      doors: true,
      head: head_room(height),
      careful: true,
    }
  }

  /// These rules for a walk with the purpose `purpose`. Under the careful
  /// ones a villager that needs to be somewhere, or that flees, climbs
  /// ladders (villager document, 16.4), and drops where the landing is no
  /// trap (16.2, rule 2; R577).
  ///
  /// APPROX: a stroll takes no drop at all, though rule 2 allows a safe one:
  /// the look at the landing costs as much as another search.
  pub(crate) fn bound_for(self, purpose: Purpose) -> StepRules {
    if !self.careful || purpose == Purpose::Stroll {
      return self;
    }
    StepRules {
      drops: DropRule::Checked,
      climbs: true,
      ..self
    }
  }

  /// These rules without the steps that nothing leads back from: what a
  /// villager can walk to and return from (villager document, 16.2; R577).
  pub(crate) fn two_way(self) -> StepRules {
    StepRules {
      drops: DropRule::Never,
      ..self
    }
  }

  /// These rules without ladders, for a walk that is neither to a claimed
  /// place nor a flight (villager document, 16.4; R577).
  pub(crate) fn on_foot(self) -> StepRules {
    StepRules {
      climbs: false,
      ..self
    }
  }

  /// These rules with every drop of up to 3 cells, for "a villager with a
  /// threat within 3 cells and no other way out" (villager document, 16.2,
  /// rule 6; R577).
  pub(crate) fn desperate(self) -> StepRules {
    StepRules {
      drops: DropRule::Free,
      ..self
    }
  }

  /// The steps by which a body can leave a space whose doors stay as they
  /// are: all that these rules know, with drops and ladders (villager
  /// document, 16.1, Shelter; R577).
  pub(crate) fn enclosing(self) -> StepRules {
    StepRules {
      drops: DropRule::Free,
      climbs: true,
      doors: false,
      ..self
    }
  }

  /// Whether these are the rules of the switch "Smarter villagers" (R577).
  pub(crate) fn is_careful(self) -> bool {
    self.careful
  }

  /// The steps from `from` through the four sides, in the order of
  /// `Direction::HORIZONTAL`, then those up and down a ladder. Beside lava
  /// each of them costs so much that a way leads past only if there is no
  /// other (villager document, 16.3; R577).
  pub(crate) fn steps_from(
    self,
    view: &NavView<'_>,
    from: Stand,
  ) -> [Option<RouteStep>; STEPS] {
    let dread = if self.careful && from.beside_lava(view) {
      LAST_RESORT
    } else {
      0
    };
    let steps = [
      self.step_into(view, from, 0),
      self.step_into(view, from, 1),
      self.step_into(view, from, 2),
      self.step_into(view, from, 3),
      self.climb(view, from, true),
      self.climb(view, from, false),
    ];
    steps.map(|step| {
      let step = step?;
      let cost = step.cost + dread;
      Some(RouteStep { cost, ..step })
    })
  }

  /// The step from `from` to `to`, two places that lie next to each other,
  /// or `None` when no step leads there (R577).
  pub(crate) fn step_between(
    self,
    view: &NavView<'_>,
    from: Stand,
    to: Stand,
  ) -> Option<RouteStep> {
    let step = match side_between(from.cell, to.cell) {
      Some(side) => self.step_into(view, from, side),
      None => self.climb(view, from, to.floor > from.floor),
    };
    step.filter(|step| step.to == to)
  }

  /// The step from `from` one cell `up` or down the ladder that hangs in its
  /// cell, or `None` when it does not lead on (villager document, 16.4;
  /// R577). One that hangs on a ladder already goes on along it whatever
  /// its errand is.
  ///
  /// APPROX: scaffolding is a floor in this game, through whose top no body
  /// passes, so nobody climbs in it.
  pub(crate) fn climb(
    self,
    view: &NavView<'_>,
    from: Stand,
    up: bool,
  ) -> Option<RouteStep> {
    let able = self.careful && (self.climbs || from.clings);
    if !able || !view.block(from.cell).has(NavTraits::LADDER) {
      return None;
    }
    let next = from.cell.add(0, if up { 1 } else { -1 }, 0);
    let to = Stand::rung(view, next)?;
    let band = (to.floor, from.floor.max(to.floor) + self.head);
    let (x, z) = (next.x, next.z);
    let free = view.is_clear(x, z, band)
      && view.is_safe(x, z, band)
      && !view.holds(x, z, band, NavTraits::WATER)
      && !view.holds(x, z, band, NavTraits::COBWEB);
    free.then_some(RouteStep {
      to,
      cost: RUNG_COST,
      door: None,
      one_way: false,
    })
  }

  /// The step from `from` through its side `side` (an index in
  /// `Direction::HORIZONTAL`) into the next column, or `None` when no step
  /// goes there.
  pub(crate) fn step_into(
    self,
    view: &NavView<'_>,
    from: Stand,
    side: usize,
  ) -> Option<RouteStep> {
    let (dx, _, dz) = Direction::HORIZONTAL[side].offset();
    let here = (from.cell.x, from.cell.z);
    let there = (here.0 + dx, here.1 + dz);
    let rung = if self.climbs {
      onto_ladder(view, from, there)
    } else {
      None
    };
    let to = match rung {
      Some(rung) => rung,
      None if from.clings => off_ladder(view, from, there)?,
      None => landing(view, from, there, !self.careful)?,
    };
    let one_way = self.drops != DropRule::Free && is_one_way(view, from, to);
    if one_way && self.drops == DropRule::Never {
      return None;
    }
    // The body crosses the border at the height of the higher end.
    let base = from.floor.max(to.floor);
    let band = (base, base + self.head);
    let free = view.is_clear(here.0, here.1, band)
      && view.is_clear(there.0, there.1, band)
      && view.is_safe(there.0, there.1, (to.floor, band.1));
    if !free {
      return None;
    }
    let mut door = None;
    let open = passes(view, here, side, band, &mut door)
      && passes(view, there, (side + 2) % 4, band, &mut door);
    if !open || (door.is_some() && !self.doors) {
      return None;
    }
    let cost = if self.careful {
      careful_cost(view, (from, to), band, self.climbs)?
    } else {
      step_cost(from, to)
    };
    let cost = cost + if door.is_some() { DOOR_COST } else { 0 };
    Some(RouteStep {
      to,
      cost,
      door,
      one_way,
    })
  }
}

/// The rung that a body takes hold of which leaves the floor at `from` for
/// the column `there`: the one at the level of its feet, or the top one of a
/// ladder that ends under them (villager document, 16.4; R577). `None` when
/// no ladder hangs there, and at the foot of one, which is a floor.
fn onto_ladder(
  view: &NavView<'_>,
  from: Stand,
  there: (i32, i32),
) -> Option<Stand> {
  if from.afloat || from.clings {
    return None;
  }
  let level = BlockPos::new(there.0, from.cell.y, there.1);
  let beside = view.block(level);
  let cell = if beside.has(NavTraits::LADDER) {
    level
  } else if beside.top == 0 {
    level.add(0, -1, 0)
  } else {
    return None;
  };
  Stand::rung(view, cell).filter(|rung| rung.clings)
}

/// The floor in the column `there` onto which a body steps from the rung
/// `from`: one at the bottom of its cell, at the top, or between them
/// (villager document, 16.4; R577).
fn off_ladder(
  view: &NavView<'_>,
  from: Stand,
  there: (i32, i32),
) -> Option<Stand> {
  let to = landing(view, from, there, false)?;
  let reach = from.floor..=from.floor + PX;
  (!to.afloat && reach.contains(&to.floor)).then_some(to)
}

/// Where a body lands that leaves `from` for the column `there`: on the
/// highest floor it can climb to, on a lower one, or in deep water. `None`
/// for a wall, a drop of more than 3 cells, or a shunned cell, and for the
/// top of a fence unless `fences` are floors.
fn landing(
  view: &NavView<'_>,
  from: Stand,
  there: (i32, i32),
  fences: bool,
) -> Option<Stand> {
  let rise = if from.afloat { SWIM_RISE_PX } else { RISE_PX };
  let (highest, lowest) = (from.floor + rise, from.floor - DROP_PX);
  for y in (cell_of(lowest - 1)..=cell_of(highest - 1)).rev() {
    let at = BlockPos::new(there.0, y, there.1);
    let block = view.block(at);
    if block.has(NavTraits::SHUNNED) {
      return None;
    }
    let floor = y * PX + i32::from(block.top);
    if block.top > 0 && floor <= highest {
      let holds = fences || block.top <= FLOOR_PX;
      let ground = Stand::ground(there.0, floor, there.1);
      return (holds && floor >= lowest).then_some(ground);
    }
    if block.has(NavTraits::WATER) && block.top == 0 {
      if view.block(at.add(0, 1, 0)).has(NavTraits::WATER) {
        return None;
      }
      if view.is_deep(at) {
        let surface = Stand::afloat(at);
        let level = lowest..=highest;
        return level.contains(&surface.floor).then_some(surface);
      }
    }
  }
  None
}

/// Whether the careful rules lead nowhere back from `to` to `from`: a drop
/// of more than a cell, and a step down from farmland, onto which nobody
/// jumps back up. So a ditch in a field is no place to step into (villager
/// document, 16.1 to 16.3; R577).
pub(crate) fn is_one_way(
  view: &NavView<'_>,
  from: Stand,
  to: Stand,
) -> bool {
  match StepKind::between(from, to) {
    StepKind::Drop => true,
    StepKind::Down | StepKind::Swim => on_farmland(view, from),
    StepKind::Walk | StepKind::Up | StepKind::Climb => false,
  }
}

/// Whether the floor at `at` is farmland.
fn on_farmland(view: &NavView<'_>, at: Stand) -> bool {
  at.ground_block(view).has(NavTraits::FARMLAND)
}

/// The cost of the step `ends.0` to `ends.1` under the careful rules,
/// without that of a door, for a body between the heights `band.0` and
/// `band.1` that `climbs` ladders or not. `None` when they do not allow it
/// (villager document, 16.3; R577).
///
/// APPROX: the figures are ours. In a cobweb a body neither jumps nor falls
/// at a pace worth waiting for, so only a level step leads through one. On a
/// ladder or vines a jump rises no faster than a climb and falls short: from
/// the foot of a ladder a body climbs up to a floor beside it.
fn careful_cost(
  view: &NavView<'_>,
  ends: (Stand, Stand),
  band: (i32, i32),
  climbs: bool,
) -> Option<u32> {
  let (from, to) = ends;
  let kind = StepKind::between(from, to);
  let web = |at: Stand| {
    let room = (at.floor, band.1);
    view.holds(at.cell.x, at.cell.z, room, NavTraits::COBWEB)
  };
  let webbed = web(to);
  let level = kind == StepKind::Walk;
  if !level && (webbed || web(from) || on_farmland(view, to)) {
    return None;
  }
  let foot = view.block(from.cell);
  let (up, wet) = (kind == StepKind::Up, foot.has(NavTraits::WATER));
  let held = climbs
    && foot.has(NavTraits::LADDER)
    && to.floor - from.floor <= PX;
  if up && !wet && foot.has(NavTraits::CLIMBABLE) && !held {
    return None;
  }
  let ashore = !to.afloat && (from.afloat || (up && wet));
  let high = (band.0, band.1 + POP_PX);
  let roomy = |at: Stand| view.is_clear(at.cell.x, at.cell.z, high);
  if ashore && !(roomy(from) && roomy(to)) {
    return None;
  }
  let cost = match kind {
    StepKind::Walk => WALK_COST,
    StepKind::Up => 15,
    StepKind::Down => 12,
    StepKind::Drop => 60,
    StepKind::Swim => 27,
    StepKind::Climb => RUNG_COST,
  };
  let field = if up && on_farmland(view, from) { FIELD_COST } else { 0 };
  let last = if webbed { LAST_RESORT } else { 0 };
  Some(cost + field + last)
}

/// Whether a body between the heights `band.0` and `band.1` crosses the side
/// `side` of the column `column`, which panels such as doors may close.
///
/// A panel of a door that a villager can move out of the way is noted in
/// `door`. A step that would need two doors is not possible (APPROX).
fn passes(
  view: &NavView<'_>,
  column: (i32, i32),
  side: usize,
  band: (i32, i32),
  door: &mut Option<BlockPos>,
) -> bool {
  for y in cell_of(band.0)..=cell_of(band.1 - 1) {
    let at = BlockPos::new(column.0, y, column.1);
    if !view.block(at).blocks_side(side) {
      continue;
    }
    // Both halves of a door move together.
    if door.is_some_and(|half| (half.x, half.z) == column) {
      continue;
    }
    let opens =
      view.toggled(at).is_some_and(|other| !other.blocks_side(side));
    if !opens || door.is_some() {
      return false;
    }
    *door = Some(at);
  }
  true
}

/// The cost of the step from `from` to `to` under the plain rules, without
/// that of a door.
fn step_cost(from: Stand, to: Stand) -> u32 {
  let rise = to.floor - from.floor;
  let mut cost = WALK_COST;
  if to.afloat {
    cost += SWIM_COST;
  }
  if rise > STEP_PX {
    cost += CLIMB_COST;
  }
  if rise < -STEP_PX {
    let cells = u32::try_from(-rise / PX).expect("a drop has a depth");
    cost += DROP_COST * cells;
  }
  cost
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod tests {
  use super::*;
  use crate::stand::tests::{put, put_state, room};
  use haiku_content::{BlockKind, Content, PropertyKey, RockKind, WoodType};
  use haiku_world::World;

  /// The index of the east side.
  const EAST: usize = 1;

  /// The block the tests build with.
  const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);

  /// The step of an adult from the cell (3, `y`, 3) of `w` to the east.
  fn east_from(w: &World, y: i32) -> Option<RouteStep> {
    let view = NavView::new(w);
    let from = Stand::ground(3, y * PX, 3);
    StepRules::plain(1.95).step_into(&view, from, EAST)
  }

  /// The two halves of a door of `kind` in the column (`x`, 3), closed and
  /// facing `facing`, with its hinge on the left.
  pub(crate) fn put_door(
    w: &mut World,
    x: i32,
    kind: BlockKind,
    facing: u8,
  ) {
    let blocks = &Content::get().blocks;
    let mut s = blocks.default_state(kind);
    for (key, value) in [
      (PropertyKey::HorizontalFacing, facing),
      (PropertyKey::Hinge, 0),
      (PropertyKey::Open, 0),
    ] {
      s = blocks.with_value(s, key, value);
    }
    let half = PropertyKey::DoubleBlockHalf;
    put_state(w, (x, 64, 3), blocks.with_value(s, half, 0));
    put_state(w, (x, 65, 3), blocks.with_value(s, half, 1));
  }

  #[test]
  fn r574_the_halves_of_a_door_are_lower_and_upper() {
    use haiku_content::DoubleBlockHalf;
    assert_eq!(DoubleBlockHalf::Lower.index(), 0);
    assert_eq!(DoubleBlockHalf::Upper.index(), 1);
  }

  #[test]
  fn r574_a_step_climbs_one_cell_and_not_two() {
    let mut w = room();
    let level = east_from(&w, 64).expect("a level step");
    assert_eq!((level.to.floor, level.cost), (64 * PX, WALK_COST));
    put(&mut w, (4, 64, 3), STONE);
    let up = east_from(&w, 64).expect("a jump");
    assert_eq!(up.to.cell, BlockPos::new(4, 65, 3));
    assert_eq!(up.cost, WALK_COST + CLIMB_COST);
    // A stone over the head stops the jump.
    put(&mut w, (3, 66, 3), STONE);
    assert_eq!(east_from(&w, 64), None);
    put(&mut w, (3, 66, 3), BlockKind::Air);
    put(&mut w, (4, 65, 3), STONE);
    assert_eq!(east_from(&w, 64), None, "a wall of two");
  }

  #[test]
  fn r574_a_step_drops_three_cells_and_not_four() {
    let mut w = room();
    put(&mut w, (4, 63, 3), BlockKind::Air);
    put(&mut w, (4, 62, 3), BlockKind::Air);
    assert_eq!(east_from(&w, 64), None, "there is no floor below");
    put(&mut w, (4, 60, 3), STONE);
    let down = east_from(&w, 64).expect("a drop of three");
    assert_eq!(down.to.cell, BlockPos::new(4, 61, 3));
    assert_eq!(down.cost, WALK_COST + 3 * DROP_COST);
    put(&mut w, (4, 60, 3), BlockKind::Air);
    put(&mut w, (4, 59, 3), STONE);
    assert_eq!(east_from(&w, 64), None, "a drop of four");
  }

  #[test]
  fn r574_a_fence_and_what_hurts_are_walls() {
    for kind in [
      BlockKind::Fence(WoodType::Oak),
      BlockKind::Lava,
      BlockKind::Cactus,
      BlockKind::Composter,
      BlockKind::NetherPortal,
    ] {
      let mut w = room();
      put(&mut w, (4, 64, 3), kind);
      assert_eq!(east_from(&w, 64), None, "{kind:?}");
    }
    // Lava in a hole is not stepped over, and a lintel is passed under.
    let mut w = room();
    put(&mut w, (4, 63, 3), BlockKind::Lava);
    assert_eq!(east_from(&w, 64), None);
    let mut w = room();
    put(&mut w, (4, 66, 3), STONE);
    assert!(east_from(&w, 64).is_some());
    put(&mut w, (4, 65, 3), STONE);
    assert_eq!(east_from(&w, 64), None, "one cell of room");
  }

  #[test]
  fn r574_a_wooden_door_is_opened_and_an_iron_one_stops_the_way() {
    // Villager document 4.2. A closed door that faces west has its panel
    // at the east side of its own cell.
    let west = 3;
    let mut w = room();
    put_door(&mut w, 4, BlockKind::WoodDoor(WoodType::Oak), west);
    let free = east_from(&w, 64).expect("the west side is open");
    assert_eq!(free.door, None);
    let view = NavView::new(&w);
    let inside = Stand::ground(4, 64 * PX, 3);
    let rules = StepRules::plain(1.95);
    let out = rules.step_into(&view, inside, EAST).expect("it opens");
    assert_eq!(out.door, Some(BlockPos::new(4, 64, 3)));
    assert_eq!(out.cost, WALK_COST + DOOR_COST);
    let mut w = room();
    put_door(&mut w, 4, BlockKind::IronDoor, west);
    let view = NavView::new(&w);
    assert_eq!(rules.step_into(&view, inside, EAST), None);
  }

  #[test]
  fn r574_deep_water_is_swum_and_left_at_a_level_bank() {
    // A pool two cells deep with its surface cell at y 63.
    let mut w = room();
    for x in [4, 5] {
      put(&mut w, (x, 63, 3), BlockKind::Water);
      put(&mut w, (x, 62, 3), BlockKind::Water);
    }
    let dip = east_from(&w, 64).expect("into the pool");
    assert_eq!(dip.to, Stand::afloat(BlockPos::new(4, 63, 3)));
    assert_eq!(dip.cost, WALK_COST + SWIM_COST);
    let view = NavView::new(&w);
    let rules = StepRules::plain(1.95);
    let far = rules.step_into(&view, dip.to, EAST).expect("it swims on");
    assert_eq!(far.to.cell, BlockPos::new(5, 63, 3));
    let bank = rules.step_into(&view, far.to, EAST).expect("a level bank");
    assert_eq!(bank.to, Stand::ground(6, 64 * PX, 3));
    let mut w = room();
    put(&mut w, (4, 63, 3), BlockKind::Water);
    put(&mut w, (4, 62, 3), BlockKind::Water);
    put(&mut w, (5, 64, 3), STONE);
    let view = NavView::new(&w);
    assert_eq!(rules.step_into(&view, dip.to, EAST), None, "too high");
  }

  /// The step of a careful adult from the floor at the height `floor`, in
  /// pixels, in the column (3, 3) of `w` to the east.
  fn careful_from(w: &World, floor: i32) -> Option<RouteStep> {
    let view = NavView::new(w);
    let from = Stand::ground(3, floor, 3);
    StepRules::careful(1.95).step_into(&view, from, EAST)
  }

  /// The top of the floor of the test room, in pixels.
  const FLOOR: i32 = 64 * PX;

  #[test]
  fn r577_a_careful_step_goes_down_one_cell_and_not_two() {
    // Villager document 16.2, rules 1 to 3. Without an errand that needs it
    // no drop is taken, whether it leads into a trap or not.
    let mut w = room();
    put(&mut w, (4, 63, 3), BlockKind::Air);
    let down = careful_from(&w, FLOOR).expect("one cell down");
    assert_eq!((down.to.floor, down.cost), (FLOOR - PX, 12));
    put(&mut w, (4, 62, 3), BlockKind::Air);
    put(&mut w, (4, 61, 3), STONE);
    assert_eq!(careful_from(&w, FLOOR), None, "two cells down");
    assert!(east_from(&w, 64).is_some(), "the plain rules allow it");
    // Back up it is one cell and not two.
    let mut w = room();
    put(&mut w, (4, 64, 3), STONE);
    let up = careful_from(&w, FLOOR).expect("one cell up");
    assert_eq!(up.cost, 15);
    put(&mut w, (4, 65, 3), STONE);
    assert_eq!(careful_from(&w, FLOOR), None);
  }

  #[test]
  fn r577_a_drop_is_taken_on_an_errand_and_marked_as_one_way() {
    // Villager document 16.2, rules 2 and 3.
    let mut w = room();
    for y in [63, 62] {
      put(&mut w, (4, y, 3), BlockKind::Air);
    }
    put(&mut w, (4, 60, 3), STONE);
    let from = Stand::ground(3, FLOOR, 3);
    let drop = |w: &World, purpose: Purpose| {
      let rules = StepRules::careful(1.95).bound_for(purpose);
      rules.step_into(&NavView::new(w), from, EAST)
    };
    assert_eq!(drop(&w, Purpose::Stroll), None);
    for purpose in [Purpose::Claimed, Purpose::Flight] {
      let step = drop(&w, purpose).expect("a drop of three cells");
      assert_eq!((step.to.floor, step.cost), (FLOOR - 3 * PX, 60));
      assert!(step.one_way);
    }
    put(&mut w, (4, 60, 3), BlockKind::Air);
    put(&mut w, (4, 59, 3), STONE);
    assert_eq!(drop(&w, Purpose::Claimed), None, "four cells");
    put(&mut w, (4, 62, 3), STONE);
    let step = drop(&w, Purpose::Claimed).expect("one cell down");
    assert!(!step.one_way, "an ordinary step");
    let plain = StepRules::plain(1.95);
    assert_eq!(plain.bound_for(Purpose::Claimed), plain);
  }

  #[test]
  fn r577_a_ladder_is_climbed_on_an_errand_and_not_on_a_stroll() {
    // Villager document 16.4. The ladder hangs at the south side of its
    // cells, from the floor of a shaft two cells deep up to the level of the
    // floor around it.
    let mut w = room();
    put(&mut w, (4, 61, 3), STONE);
    put(&mut w, (4, 62, 3), BlockKind::Ladder);
    put(&mut w, (4, 63, 3), BlockKind::Ladder);
    let view = NavView::new(&w);
    let strolls = StepRules::careful(1.95);
    let rules = strolls.bound_for(Purpose::Claimed);
    let rim = Stand::ground(3, FLOOR, 3);
    assert_eq!(strolls.step_into(&view, rim, EAST), None);
    let on = rules.step_into(&view, rim, EAST).expect("onto the ladder");
    let top = on.to;
    assert_eq!(top.cell, BlockPos::new(4, 63, 3));
    assert_eq!((top.clings, on.cost, on.one_way), (true, 20, false));
    let down = rules.climb(&view, top, false).expect("down the ladder");
    let foot = Stand::ground(4, 62 * PX, 3);
    assert_eq!(down.to, foot);
    assert_eq!(rules.climb(&view, top, true), None, "it ends there");
    // Off it onto the floor at every side, the wall side included.
    for side in 0..4 {
      let off = rules.step_into(&view, top, side).expect("off the ladder");
      assert_eq!(off.to.floor, FLOOR, "side {side}");
      let back = rules.step_between(&view, top, off.to);
      assert_eq!(back, Some(off));
    }
    // From the foot only an errand leads up. One that hangs there goes on.
    let up = rules.climb(&view, foot, true).expect("up the ladder");
    assert_eq!(up.to, top);
    assert_eq!(strolls.climb(&view, foot, true), None);
    assert!(strolls.climb(&view, top, false).is_some());
    // A lid over the shaft closes it.
    put(&mut w, (4, 64, 3), STONE);
    let view = NavView::new(&w);
    assert_eq!(rules.step_into(&view, top, EAST), None);
  }

  #[test]
  fn r577_a_floor_beside_the_foot_of_a_ladder_is_climbed_to() {
    // A jump at a ladder falls short, and a climb does not.
    let mut w = room();
    put(&mut w, (3, 64, 3), BlockKind::Ladder);
    put(&mut w, (4, 64, 3), STONE);
    let view = NavView::new(&w);
    let from = Stand::ground(3, FLOOR, 3);
    let strolls = StepRules::careful(1.95);
    assert_eq!(strolls.step_into(&view, from, EAST), None);
    let rules = strolls.bound_for(Purpose::Claimed);
    let up = rules.step_into(&view, from, EAST).expect("up the ladder");
    assert_eq!(up.to.floor, FLOOR + PX);
  }

  #[test]
  fn r577_farmland_is_walked_on_and_never_jumped_or_dropped_onto() {
    // Villager document 16.3.
    let field = BlockKind::Farmland;
    let mut w = room();
    put(&mut w, (4, 63, 3), field);
    let level = careful_from(&w, FLOOR).expect("a level step");
    assert_eq!((level.to.floor, level.cost), (FLOOR - 1, WALK_COST));
    assert_eq!(careful_from(&w, FLOOR + PX), None, "a cell down onto it");
    assert!(east_from(&w, 65).is_some(), "the plain rules allow it");
    put(&mut w, (4, 64, 3), field);
    assert_eq!(careful_from(&w, FLOOR), None, "a cell up onto it");
    assert!(east_from(&w, 64).is_some(), "the plain rules allow it");
    // Out of a field that lies a cell lower it jumps only if it must.
    put(&mut w, (3, 63, 3), field);
    put(&mut w, (4, 64, 3), STONE);
    let up = careful_from(&w, FLOOR - 1).expect("up from the field");
    assert_eq!(up.cost, 15 + FIELD_COST);
    // Nobody comes back onto the field out of a ditch.
    put(&mut w, (4, 64, 3), BlockKind::Air);
    put(&mut w, (4, 63, 3), BlockKind::Air);
    assert_eq!(careful_from(&w, FLOOR - 1), None, "into a ditch");
  }

  #[test]
  fn r577_cobwebs_and_the_cells_beside_lava_are_the_last_resort() {
    // Villager document 16.3.
    let mut w = room();
    put(&mut w, (4, 65, 3), BlockKind::Cobweb);
    let web = careful_from(&w, FLOOR).expect("through the cobweb");
    assert_eq!(web.cost, WALK_COST + LAST_RESORT);
    assert_eq!(east_from(&w, 64).map(|step| step.cost), Some(WALK_COST));
    put(&mut w, (4, 64, 3), STONE);
    assert_eq!(careful_from(&w, FLOOR), None, "no jump into a cobweb");
    let mut w = room();
    put(&mut w, (3, 63, 4), BlockKind::Lava);
    let view = NavView::new(&w);
    let from = Stand::ground(3, FLOOR, 3);
    let costs = |rules: StepRules| {
      let steps = rules.steps_from(&view, from);
      steps.map(|step| step.map(|step| step.cost))
    };
    let dear = Some(WALK_COST + LAST_RESORT);
    let cheap = Some(WALK_COST);
    // The last two are those along a ladder.
    let careful = costs(StepRules::careful(1.95));
    let want = [dear, dear, None, dear, None, None];
    assert_eq!(careful, want, "none into the lava");
    let plain = costs(StepRules::plain(1.95));
    assert_eq!(plain, [cheap, cheap, None, cheap, None, None]);
    // However long, a way without them costs less.
    let dearest = [15, FIELD_COST, DOOR_COST].iter().sum::<u32>();
    let longest = 4_096 * dearest;
    assert!(longest < LAST_RESORT, "{longest}");
  }

  #[test]
  fn r577_a_careful_step_is_one_that_the_body_can_make() {
    // Found by driving a model of the body over random blocks.
    // A jump at a ladder rises no faster than a climb.
    let mut w = room();
    put(&mut w, (3, 64, 3), BlockKind::Ladder);
    put(&mut w, (4, 64, 3), STONE);
    assert_eq!(careful_from(&w, FLOOR), None);
    assert!(east_from(&w, 64).is_some(), "the plain rules allow it");
    // The top of a fence is no floor to go over, half a block over the
    // stones on which the villager stands.
    let mut w = room();
    put(&mut w, (4, 64, 3), BlockKind::Fence(WoodType::Oak));
    assert_eq!(careful_from(&w, FLOOR + PX), None);
    assert!(east_from(&w, 65).is_some(), "the plain rules allow it");
    // Out of the water a body bobs too high for a ceiling of two cells.
    let mut w = room();
    for y in [62, 63] {
      put(&mut w, (3, y, 3), BlockKind::Water);
    }
    let out = |w: &World| {
      let view = NavView::new(w);
      let from = Stand::afloat(BlockPos::new(3, 63, 3));
      StepRules::careful(1.95).step_into(&view, from, EAST)
    };
    assert_eq!(out(&w).map(|step| step.cost), Some(27));
    for x in [3, 4] {
      put(&mut w, (x, 66, 3), STONE);
      assert_eq!(out(&w), None, "a stone over x {x}");
      put(&mut w, (x, 66, 3), BlockKind::Air);
    }
  }

  #[test]
  fn r577_a_careful_step_leads_into_no_water_without_a_way_out() {
    let mut w = room();
    for y in [61, 62, 63] {
      put(&mut w, (4, y, 3), BlockKind::Water);
    }
    let dip = careful_from(&w, FLOOR).expect("a level bank");
    assert_eq!((dip.to.afloat, dip.cost), (true, 27));
    put(&mut w, (4, 63, 3), BlockKind::Air);
    assert_eq!(careful_from(&w, FLOOR), None, "it lies a cell lower");
    assert!(east_from(&w, 64).is_some(), "the plain rules allow it");
  }
}
