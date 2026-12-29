//! The session's part in the sculk that grows where something dies: the
//! death of the player, what the world cannot place by itself, the places in
//! which nothing grows, and the end of it before a save (the second playtest
//! report of 28 December 2026, issue 5; R679, R680).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId};
use haiku_core::{Aabb, BlockPos, Vec3};
use haiku_mobs::NoSpawnZones;
use haiku_world::SetBlockFlags;

use super::{block_feet, Session};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Leaves the `points` of experience that the player had when he died at
  /// `feet`: as orbs, or in the ground when a sculk catalyst is near (R679).
  ///
  /// APPROX: the report has a catalyst react to a mob and to a player, and
  /// speaks of the orbs of the mob alone. One rule holds for both here, so
  /// his orbs do not lie there either.
  pub(super) fn leave_experience(&mut self, feet: Vec3, points: u32) {
    match self.world.catalyst_near(feet) {
      Some(at) => self.world.feed_catalyst(at, feet, points),
      None => self.entities.drop_xp(feet, points),
    }
  }

  /// Puts the sensor or the shrieker `kind` into the cell `pos` over new
  /// sculk, if the cell is still empty but for a vein and nobody and nothing
  /// is in it (R680). A shrieker is a whole block: it would bury whoever
  /// stands there.
  pub(super) fn grow_sculk_top(&mut self, pos: BlockPos, kind: BlockKind) {
    let blocks = &self.world.content().blocks;
    let empty = self.world.block(pos).is_some_and(|now| {
      now == BlockStateId::AIR || blocks.kind_of(now) == BlockKind::SculkVein
    });
    let cell = Aabb::of_body(block_feet(pos), 1.0, 1.0);
    let taken = self.entities.occupied(cell)
      || self.player.body.aabb().intersects(&cell);
    if empty && !taken {
      let state = blocks.default_state(kind);
      self
        .world
        .set_block(pos, state, SetBlockFlags::DEFAULT)
        .expect("a cell that was just read is loaded");
    }
  }

  /// Closes `zones` to the hostile creatures that appear by themselves
  /// (R532), and to the sculk (R679): strongholds and sanctuaries, the
  /// harbour and the moorings of the End ships, and the stage of the dragon.
  /// Their blocks belong to the game, though he may dig in some of them, and
  /// the story counts on finding them. The house in the dream, the ships and
  /// their piers are warded, where nothing grows anyhow.
  pub(super) fn close_zones(&mut self, zones: NoSpawnZones) {
    let corner = |[x, y, z]: [i32; 3]| BlockPos::new(x, y, z);
    let boxes = zones.boxes().iter();
    let boxes = boxes.map(|&(lo, hi)| (corner(lo), corner(hi)));
    self.world.bar_sculk(boxes.collect());
    self.entities.set_no_spawn_zones(zones);
  }

  /// Lets the sculk that grows come to its end at once, with the plants that
  /// fall and the sensors that come up by that, before the world is saved
  /// for the last time or left for another dimension (R679). It is over
  /// within seconds in play, so it is not saved, and this way no experience
  /// is lost by that. An autosave needs nothing of it: the growth goes on
  /// after it.
  pub(super) fn settle_sculk(&mut self) {
    for event in self.world.settle_sculk() {
      self.route_world_event(event, &[]);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::RockKind;
  use haiku_mobs::EntityKind;
  use haiku_world::{FlatPreset, WorldType};

  use super::super::menu_tests::{put, session_in, CENTRE};
  use super::super::stronghold_fixture::{
    go, is_kind, open_type, reopen, scratch,
  };
  use super::*;

  /// The cell of the catalyst in the tests on a small floor.
  const CATALYST: BlockPos = BlockPos::new(6, 64, 8);

  /// The block of that floor on which something dies.
  const SPOT: BlockPos = BlockPos::new(9, 63, 8);

  /// A session with a floor of stone in the finished chunk `CENTRE`, a
  /// catalyst on it, and the player in a corner.
  fn on_stone(tag: &str) -> Session {
    let mut session = session_in(&scratch(tag));
    for x in 0..16 {
      for z in 0..16 {
        let at = BlockPos::new(x, 63, z);
        put(&mut session, at, BlockKind::Rock(RockKind::Stone));
      }
    }
    put(&mut session, CATALYST, BlockKind::SculkCatalyst);
    session.world.finish_chunk(CENTRE);
    session.player.body.pos = Vec3::new(1.5, 64.0, 1.5);
    session
  }

  /// The feet of one who stands on `floor`.
  fn on(floor: BlockPos) -> Vec3 {
    block_feet(floor.add(0, 1, 0))
  }

  /// The cells between two corners that hold a block of the sculk that
  /// grows: the sculk itself, the sensors and the shriekers.
  fn grown(session: &Session, lo: BlockPos, hi: BlockPos) -> Vec<BlockPos> {
    let mut out = Vec::new();
    for y in lo.y..=hi.y {
      for z in lo.z..=hi.z {
        for x in lo.x..=hi.x {
          let at = BlockPos::new(x, y, z);
          let kinds = [
            BlockKind::Sculk,
            BlockKind::SculkSensor,
            BlockKind::SculkShrieker,
          ];
          if kinds.iter().any(|kind| is_kind(session, at, *kind)) {
            out.push(at);
          }
        }
      }
    }
    out
  }

  /// Whether an orb lies anywhere in `session`.
  fn has_orbs(session: &Session) -> bool {
    let ids = session.entities.ids();
    ids.iter().any(|id| {
      let kind = session.entities.get(*id).map(|e| &e.kind);
      matches!(kind, Some(EntityKind::ExperienceOrb(_)))
    })
  }

  #[test]
  fn r679_the_experience_of_the_player_goes_into_the_ground_too() {
    let mut session = on_stone("r679_player");
    session.leave_experience(on(SPOT), 12);
    assert!(!has_orbs(&session));
    assert_eq!(session.world.blooms().len(), 1);
    session.settle_sculk();
    let (lo, hi) = (BlockPos::new(0, 63, 0), BlockPos::new(15, 64, 15));
    let found = grown(&session, lo, hi).len();
    // One less for a shrieker that had no room.
    assert!((11..=12).contains(&found), "{found}");
    // Farther away his orbs lie there as ever.
    session.leave_experience(on(BlockPos::new(15, 63, 14)), 12);
    assert!(has_orbs(&session));
  }

  #[test]
  fn r679_nothing_grows_in_the_closed_zones() {
    let mut session = on_stone("r679_zones");
    let whole = ([0, 0, 0], [15, 100, 15]);
    session.close_zones(NoSpawnZones::from_boxes(vec![whole]));
    assert!(session.entities.no_spawn_zones().refuses(SPOT));
    session.leave_experience(on(SPOT), 12);
    session.settle_sculk();
    let (lo, hi) = (BlockPos::new(0, 63, 0), BlockPos::new(15, 64, 15));
    assert!(grown(&session, lo, hi).is_empty());
    assert!(!has_orbs(&session), "the catalyst has them all the same");
  }

  #[test]
  fn r680_a_shrieker_buries_nobody() {
    let mut session = on_stone("r680_shrieker");
    let kind = BlockKind::SculkShrieker;
    let here = BlockPos::containing(session.player.body.pos);
    session.grow_sculk_top(here, kind);
    assert!(is_kind(&session, here, BlockKind::Air), "he stands there");
    let free = SPOT.add(0, 1, 0);
    session.grow_sculk_top(free, kind);
    assert!(is_kind(&session, free, kind));
    session.grow_sculk_top(CATALYST, BlockKind::SculkSensor);
    assert!(is_kind(&session, CATALYST, BlockKind::SculkCatalyst));
  }

  #[test]
  fn r679_whoever_quits_while_it_grows_finds_all_of_it() {
    let dir = scratch("r679_quit");
    let flat = WorldType::Flat(FlatPreset::CLASSIC);
    let feet = Vec3::new(8.5, -60.0, 8.5);
    let mut session = open_type(&dir, flat);
    session.world.rules.spawn_mobs = false;
    go(&mut session, feet);
    let spot = BlockPos::new(2, -61, 2);
    put(&mut session, spot.add(-2, 1, 0), BlockKind::SculkCatalyst);
    session.leave_experience(on(spot), 25);
    let near = (spot.add(-16, 0, -16), spot.add(16, 1, 16));
    assert!(grown(&session, near.0, near.1).is_empty(), "not yet");
    session.close().expect("closes");
    let mut again = reopen(&dir);
    again.world.rules.spawn_mobs = false;
    go(&mut again, feet);
    let found = grown(&again, near.0, near.1).len();
    assert!((23..=25).contains(&found), "{found}");
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
