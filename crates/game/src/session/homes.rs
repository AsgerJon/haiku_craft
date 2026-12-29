//! The places where he can wake, and what the files say of a dream that
//! goes on (docs/aether_design.md, 7, 9.2 and 9.4; R618).
//!
//! The list of his homes stands in the player (`Player::homes`). Here it
//! becomes the list from which he picks: his respawn point first, then the
//! other homes, then the spawn of the world, which is always there, so that
//! nobody is without a way home.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockKind;
use haiku_core::{BlockPos, DimensionId, Vec3, TICKS_PER_SECOND};
use haiku_gen::AetherPlan;
use haiku_player::{Player, RespawnKind, RespawnPoint, SleepState};
use haiku_save::{DreamWay, LevelData};

use super::travel::block_feet;
use super::Session;
use crate::point_state::PointState;
use crate::wake_at::WakeAt;
use crate::wake_point::WakePoint;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How near two homes lie that count as one, in blocks on every axis: the
/// beds of one house (APPROX, R618).
const ONE_HOUSE: i32 = 16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether a block of `kind` is what a home of `home` needs in its cell. An
/// anchor counts without a charge too, and so does a bed that is walled in.
fn stands(home: RespawnKind, kind: BlockKind) -> bool {
  match home {
    RespawnKind::Bed => matches!(kind, BlockKind::Bed(_)),
    RespawnKind::Anchor => kind == BlockKind::RespawnAnchor,
  }
}

/// Whether `a` and `b` lie in one house, as `ONE_HOUSE` has it.
fn is_one_house(a: &WakePoint, b: &WakePoint) -> bool {
  let near = |a: i32, b: i32| a.abs_diff(b) <= ONE_HOUSE.unsigned_abs();
  a.dimension == b.dimension
    && near(a.pos.x, b.pos.x)
    && near(a.pos.y, b.pos.y)
    && near(a.pos.z, b.pos.z)
}

/// `points` without the homes that lie in one house with an earlier one
/// that is still in the list. One that is `Gone` by `state` hides nobody,
/// so its neighbour takes its place. The spawn of the world always stays.
fn without_doubles(
  points: Vec<WakePoint>,
  state: impl Fn(&WakePoint) -> PointState,
) -> Vec<WakePoint> {
  let mut shown: Vec<WakePoint> = Vec::new();
  for point in points {
    let hidden = point.kind.is_some()
      && shown.iter().any(|one| {
        is_one_house(one, &point) && state(one) != PointState::Gone
      });
    if !hidden {
      shown.push(point);
    }
  }
  shown
}

/// The first of `points` in which he can wake as far as `state` knows, else
/// the spawn of the world. So a bed that burnt down long ago does not send
/// him past the others, and nobody but he himself takes one of which
/// nothing is known.
fn first_of(
  points: &[WakePoint],
  state: impl Fn(&WakePoint) -> PointState,
) -> WakeAt {
  points
    .iter()
    .find(|point| {
      matches!(state(point), PointState::Stands | PointState::Coming)
    })
    .map_or(WakeAt::WorldSpawn, |point| point.at)
}

/// The dimension in which a world opens (docs/aether_design.md, 9.2): the
/// dream when the level or the player says that he dreams, and else that of
/// the level.
///
/// The two are files of their own, and a crash can leave them apart. When
/// only one of them speaks of the dream it is right: the level is written
/// first on the way in, and `Player::dreaming` is the mark of the place
/// that stands beside it in the same file.
pub(super) fn opening_dimension(
  level: &LevelData,
  player: &Player,
) -> DimensionId {
  let asleep =
    level.dream.now.is_some() || level.dimension == DimensionId::Aether;
  if asleep || player.dreaming {
    DimensionId::Aether
  } else {
    level.dimension
  }
}

/// Makes `level` and `player` say the same of a world that opens in the
/// dream (docs/aether_design.md, 9.2). Returns whether he has yet to land
/// in the bed of its house.
///
/// One who does not count as `dreaming` has a place of the land in his file.
/// He is set to the bedside. A dead one is too, but he waits for nothing:
/// his respawn leads out of the dream.
///
/// From here on he is `dreaming` in any case. Without that each later save
/// would write a place of the dream as one of the land. The ship on which he
/// fell asleep is back at her pier.
pub(super) fn open_in_dream(
  level: &mut LevelData,
  player: &mut Player,
) -> bool {
  let lands = !player.dreaming;
  if lands {
    player.end_glide();
    player.sleep = SleepState::Awake;
    let body = &mut player.body;
    body.pos = block_feet(AetherPlan.bedside());
    body.prev_pos = body.pos;
    body.velocity = Vec3::ZERO;
    body.fall_distance = 0.0;
  }
  player.dreaming = true;
  let now = level.dream.now;
  level.dream.now = now.or(Some(DreamWay::Command));
  level.end.voyage = None;
  lands && !player.dead
}

impl Session {
  /// Every place where he can wake: his respawn point, the other homes, the
  /// one used last first, and the spawn of the world. It is never empty.
  ///
  /// The bed in which he fell asleep needs no record of its own. The click
  /// on it made it the respawn point, and nothing in the dream changes that.
  pub(super) fn every_point(&self) -> Vec<WakePoint> {
    let homes = &self.player.homes;
    let asleep = self.level.dream.now == Some(DreamWay::Bed);
    let place = |point: RespawnPoint, yours: bool| WakePoint {
      at: WakeAt::Home(point.dimension, point.pos),
      dimension: point.dimension,
      pos: point.pos,
      kind: Some(point.kind),
      day: homes
        .at(point.dimension, point.pos)
        .and_then(|home| home.day),
      yours,
      asleep_here: yours && asleep,
    };
    let his = self.player.respawn;
    let mut points: Vec<WakePoint> = Vec::new();
    points.extend(his.map(|point| place(point, true)));
    let is_his = |point: &RespawnPoint| {
      his.is_some_and(|his| {
        his.dimension == point.dimension && his.pos == point.pos
      })
    };
    points.extend(
      homes
        .latest_first()
        .filter(|home| !is_his(&home.point))
        .map(|home| place(home.point, false)),
    );
    points.push(WakePoint {
      at: WakeAt::WorldSpawn,
      dimension: DimensionId::Overworld,
      pos: self.world.spawn,
      kind: None,
      day: None,
      yours: false,
      asleep_here: false,
    });
    points
  }

  /// What he is shown of `every_point`: of the beds in one house the one
  /// used last. The spawn of the world is always in it.
  pub fn wake_points(&self) -> Vec<WakePoint> {
    without_doubles(self.every_point(), |point| self.point_state(point))
  }

  /// Where he wakes when he does not choose: in the bed of the house, by a
  /// fall, and by the command.
  pub(crate) fn first_home(&self) -> WakeAt {
    first_of(&self.wake_points(), |point| self.point_state(point))
  }

  /// Tick step: once a second, forgets the homes of this dimension whose
  /// block is gone, as far as their chunks are `Full`. `Player::respawn`
  /// stays, so a death says what it always has.
  pub(super) fn tick_homes(&mut self) {
    let second = u64::from(TICKS_PER_SECOND);
    if !self.world.game_time.is_multiple_of(second) {
      return;
    }
    let blocks = &self.world.content().blocks;
    let gone: Vec<BlockPos> = self
      .player
      .homes
      .latest_first()
      .map(|home| home.point)
      .filter(|point| {
        point.dimension == self.dimension && self.is_full(point.pos.chunk())
      })
      .filter(|point| {
        let state = self.world.block(point.pos);
        !state.is_some_and(|s| stands(point.kind, blocks.kind_of(s)))
      })
      .map(|point| point.pos)
      .collect();
    for pos in gone {
      self.player.homes.forget(self.dimension, pos);
    }
  }

  /// Forgets the homes whose finished map shows that they are gone, on the
  /// way home from a dream (docs/aether_design.md, 7).
  pub(super) fn forget_gone_homes(&mut self) {
    let mut points = self.every_point();
    points.retain(|point| self.point_state(point) == PointState::Gone);
    for point in points {
      if let WakeAt::Home(dimension, pos) = point.at {
        self.player.homes.forget(dimension, pos);
      }
    }
  }

  /// Whether a bed leads him into the dream (docs/aether_design.md, 9.4): he
  /// has dreamed before, or he has been in the house at the harbour, which
  /// the level knows by the chunks of it that were written.
  ///
  /// Whoever comes to the stage of the dragon has that house loaded under
  /// him, and has not been in it. So the question of the house is asked
  /// once, when the record of her story opens, and the answer is kept there
  /// (docs/dragon_design.md, 1.3 and 11.1; R640). `old_way` is asked in the
  /// same moment, and says whether that has been.
  pub(super) fn knows_the_dream(&self) -> bool {
    if self.level.dream.dreams > 0 {
      return true;
    }
    let story = &self.level.dragon;
    if story.old_way.is_some() {
      story.knew_house
    } else {
      self.house_stands()
    }
  }

  /// Whether the dream that goes on is his first one, or he has had none.
  /// The way home from it counts as part of it.
  pub(crate) fn is_first_dream(&self) -> bool {
    self.level.dream.dreams <= 1
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::Content;
  use haiku_core::ChunkPos;
  use haiku_player::{Home, Homes};
  use haiku_save::{Voyage, VoyageStage};
  use haiku_world::{Chunk, ChunkStatus, SetBlockFlags};

  use super::super::stronghold_fixture::{open, reopen, scratch, stand};
  use super::*;
  use crate::arrival::{Arrival, Landing};

  /// The home in the bed at x `x` of the Overworld, used on `day`.
  fn bed(x: i32, day: u64) -> Home {
    Home {
      point: RespawnPoint::bed(BlockPos::new(x, 64, 3), 0.0),
      day: Some(day),
    }
  }

  /// The home in the anchor at x `x` of the Nether, used on `day`.
  fn anchor(x: i32, day: u64) -> Home {
    Home {
      point: RespawnPoint::anchor(BlockPos::new(x, 64, 3), 0.0),
      day: Some(day),
    }
  }

  /// The key of `home` in the list.
  fn key(home: &Home) -> WakeAt {
    WakeAt::Home(home.point.dimension, home.point.pos)
  }

  /// The keys of `points`.
  fn keys(points: &[WakePoint]) -> Vec<WakeAt> {
    points.iter().map(|point| point.at).collect()
  }

  /// Gives the player the homes `list`, the last one as the one that he used
  /// last and as his respawn point.
  fn settle(session: &mut Session, list: &[Home]) {
    session.player.homes = Homes::default();
    for home in list {
      session.player.homes.note(*home);
    }
    session.player.respawn = list.last().map(|home| home.point);
  }

  /// Loads the chunk at the origin, empty and with `status`.
  fn load_origin(session: &mut Session, status: ChunkStatus) {
    let heights = session.world.dimension.heights;
    let mut chunk = Chunk::new(ChunkPos::new(0, 0), heights);
    chunk.status = status;
    session.world.insert_chunk(chunk);
  }

  /// Sets the block at `at` to the default state of `kind`.
  fn put(session: &mut Session, at: BlockPos, kind: BlockKind) {
    let state = Content::get().blocks.default_state(kind);
    session
      .world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the chunk is loaded");
  }

  /// Looks after the homes as the tick on a full second does.
  fn look(session: &mut Session) {
    session.world.game_time = 40;
    session.tick_homes();
  }

  /// How many homes he has.
  fn count(session: &Session) -> usize {
    session.player.homes.latest_first().count()
  }

  #[test]
  fn r618_his_point_comes_first_then_the_last_used_then_the_spawn() {
    let dir = scratch("r618_every_point");
    let mut session = open(&dir);
    let spawn = session.world.spawn;
    let alone = session.every_point();
    assert_eq!(keys(&alone), [WakeAt::WorldSpawn], "it is never empty");
    assert_eq!((alone[0].pos, alone[0].kind), (spawn, None));
    assert_eq!(alone[0].dimension, DimensionId::Overworld);
    assert_eq!(session.first_home(), WakeAt::WorldSpawn);
    let (a, b, c) = (bed(0, 1), anchor(500, 2), bed(900, 3));
    settle(&mut session, &[a, b, c]);
    // His respawn point need not be the one that he used last: a dream has
    // led him back to it by a death, for one.
    session.player.respawn = Some(b.point);
    for (now, asleep) in [
      (None, false),
      (Some(DreamWay::Bed), true),
      (Some(DreamWay::Ship), false),
    ] {
      session.level.dream.now = now;
      let points = session.every_point();
      let want = [key(&b), key(&c), key(&a), WakeAt::WorldSpawn];
      assert_eq!(keys(&points), want, "{now:?}");
      let yours: Vec<bool> = points.iter().map(|p| p.yours).collect();
      assert_eq!(yours, [true, false, false, false]);
      assert_eq!(points[0].asleep_here, asleep, "{now:?}");
      assert!(points[1..].iter().all(|p| !p.asleep_here));
      let days: Vec<Option<u64>> = points.iter().map(|p| p.day).collect();
      assert_eq!(days, [Some(2), Some(3), Some(1), None]);
      assert_eq!(points[0].kind, Some(RespawnKind::Anchor));
      assert_eq!(points[0].dimension, DimensionId::Nether);
    }
    // Without a respawn point the homes are there all the same.
    session.player.respawn = None;
    let want = [key(&c), key(&b), key(&a), WakeAt::WorldSpawn];
    assert_eq!(keys(&session.every_point()), want);
    assert_eq!(session.first_home(), key(&c));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_two_beds_in_one_house_are_one_until_the_first_is_gone() {
    let dir = scratch("r618_one_house");
    let mut session = open(&dir);
    // Two in one house, one just outside it, and an anchor at the place of
    // the first in the Nether.
    let (near, far) = (bed(16, 1), bed(17, 1));
    let (under, his) = (anchor(0, 1), bed(0, 2));
    settle(&mut session, &[near, far, under, his]);
    let shown = session.wake_points();
    let want = [key(&his), key(&under), key(&far), WakeAt::WorldSpawn];
    assert_eq!(keys(&shown), want);
    // By its map the first bed is gone. It is told so, and hides nobody.
    let state = |point: &WakePoint| {
      if point.at == key(&his) {
        PointState::Gone
      } else {
        PointState::Stands
      }
    };
    let shown = without_doubles(session.every_point(), state);
    // `far` is the one used last of the other two, and one house with
    // `near`.
    let want = [key(&his), key(&under), key(&far), WakeAt::WorldSpawn];
    assert_eq!(keys(&shown), want);
    settle(&mut session, &[near, his]);
    assert_eq!(session.wake_points().len(), 2);
    let shown = without_doubles(session.every_point(), state);
    let want = [key(&his), key(&near), WakeAt::WorldSpawn];
    assert_eq!(keys(&shown), want, "its neighbour takes its place");
    assert_eq!(first_of(&shown, state), key(&near));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_the_first_home_is_one_of_which_nothing_bad_is_known() {
    let place = |x: i32| WakePoint {
      at: key(&bed(x, 0)),
      dimension: DimensionId::Overworld,
      pos: BlockPos::new(x, 64, 3),
      kind: Some(RespawnKind::Bed),
      day: None,
      yours: false,
      asleep_here: false,
    };
    let points = [place(0), place(100), place(200)];
    let first = |states: [PointState; 3]| {
      first_of(&points, |point| {
        let at = points.iter().position(|p| p.at == point.at);
        states[at.expect("it is one of them")]
      })
    };
    use PointState::{Coming, Gone, Stands, Unread};
    assert_eq!(first([Stands, Stands, Stands]), points[0].at);
    assert_eq!(first([Coming, Stands, Stands]), points[0].at);
    assert_eq!(first([Gone, Unread, Stands]), points[2].at);
    assert_eq!(first([Unread, Coming, Gone]), points[1].at);
    assert_eq!(first([Gone, Unread, Gone]), WakeAt::WorldSpawn);
  }

  #[test]
  fn r618_a_home_goes_with_its_block_and_the_respawn_point_stays() {
    let dir = scratch("r618_goes");
    let mut session = open(&dir);
    let (his, other) = (bed(5, 2), bed(9, 1));
    settle(&mut session, &[other, his]);
    look(&mut session);
    assert_eq!(count(&session), 2, "its chunk is not loaded");
    load_origin(&mut session, ChunkStatus::Decorated);
    look(&mut session);
    assert_eq!(count(&session), 2, "the land is not whole yet");
    let origin = ChunkPos::new(0, 0);
    let chunk = session.world.chunk_mut(origin).expect("loaded");
    chunk.status = ChunkStatus::Full;
    let red = BlockKind::Bed(haiku_content::DyeColor::Red);
    for home in [his, other] {
      put(&mut session, home.point.pos, red);
    }
    look(&mut session);
    assert_eq!(count(&session), 2);
    put(&mut session, his.point.pos, BlockKind::Air);
    session.world.game_time = 41;
    session.tick_homes();
    assert_eq!(count(&session), 2, "it looks once a second");
    look(&mut session);
    assert_eq!(count(&session), 1);
    let homes = &session.player.homes;
    assert!(homes.at(DimensionId::Overworld, other.point.pos).is_some());
    let point = session.player.respawn;
    assert_eq!(point, Some(his.point), "a death tells of it as ever");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_an_empty_anchor_stays_a_home() {
    let dir = scratch("r618_empty_anchor");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    load_origin(&mut session, ChunkStatus::Full);
    // The bed lies in the same cell of the Overworld, of which nothing is
    // known here.
    let (under, over) = (anchor(5, 2), bed(5, 1));
    settle(&mut session, &[over, under]);
    put(&mut session, under.point.pos, BlockKind::RespawnAnchor);
    look(&mut session);
    assert_eq!(count(&session), 2);
    put(&mut session, under.point.pos, BlockKind::Air);
    look(&mut session);
    let left = session.player.homes.latest_first().next();
    assert_eq!(left, Some(&over));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_he_knows_the_dream_by_a_dream_or_by_the_house_at_the_harbour() {
    let dir = scratch("r618_knows");
    let mut session = open(&dir);
    assert!(!session.knows_the_dream() && session.is_first_dream());
    let house = session.generator.harbour_plan();
    session.level.end.harbour = house.chunks().positions().collect();
    assert!(session.knows_the_dream(), "he has slept there");
    session.level.end.harbour.clear();
    session.level.dream.dreams = 1;
    assert!(session.knows_the_dream() && session.is_first_dream());
    session.level.dream.dreams = 2;
    assert!(!session.is_first_dream());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r640_no_bed_leads_into_the_dream_after_a_first_visit_to_the_stage() {
    let dir = scratch("r640_knows");
    let mut session = open(&dir);
    // He comes to the stage in a world of his own time: the house under it
    // was not there yet when he was asked, and is written while he fights.
    session.level.dragon.old_way = Some(false);
    let house = session.generator.harbour_plan();
    session.level.end.harbour = house.chunks().positions().collect();
    assert!(session.house_stands());
    assert!(!session.knows_the_dream(), "he has not been in it");
    // One who has dreamed knows it whatever he was asked, and so does one
    // who knew the house before.
    session.level.dream.dreams = 1;
    assert!(session.knows_the_dream());
    session.level.dream.dreams = 0;
    session.level.dragon.knew_house = true;
    assert!(session.knows_the_dream());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_a_world_opens_in_the_dream_when_one_of_its_files_says_so() {
    let dir = scratch("r618_which");
    let session = open(&dir);
    let mut level = session.level.clone();
    let mode = session.player.game_mode;
    let mut player = Player::new(Vec3::ZERO, mode, Content::get());
    for (names, now, dreaming, opens) in [
      (DimensionId::Nether, None, false, DimensionId::Nether),
      (DimensionId::Aether, None, false, DimensionId::Aether),
      (
        DimensionId::Overworld,
        Some(DreamWay::Ship),
        false,
        DimensionId::Aether,
      ),
      (DimensionId::Overworld, None, true, DimensionId::Aether),
      (
        DimensionId::Aether,
        Some(DreamWay::Bed),
        true,
        DimensionId::Aether,
      ),
    ] {
      level.dimension = names;
      level.dream.now = now;
      player.dreaming = dreaming;
      let what = format!("{names:?}, {now:?}, {dreaming}");
      assert_eq!(opening_dimension(&level, &player), opens, "{what}");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// The feet of one who has just woken in the house.
  fn beside_the_bed() -> Vec3 {
    block_feet(AetherPlan.bedside())
  }

  #[test]
  fn r618_a_world_left_on_the_way_into_the_dream_opens_in_the_house() {
    let dir = scratch("r618_on_the_way");
    let mut session = open(&dir);
    let feet = Vec3::new(40.5, 70.0, -3.5);
    stand(&mut session, feet);
    session.level.end.voyage = Some(Voyage {
      ship: ChunkPos::new(0, 0),
      stage: VoyageStage::Docked,
      clock: 0,
    });
    session.level.dream.now = Some(DreamWay::Ship);
    let way = Arrival::into_the_dream();
    session
      .set_out(DimensionId::Aether, way.clone())
      .expect("the land is saved");
    assert!(session.player.dreaming);
    // He leaves the world in the black. The files have him in the land.
    session.close().expect("closes");
    let mut again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::Aether);
    assert_eq!(again.player.body.pos, beside_the_bed());
    assert_eq!(again.player.sleep, SleepState::Awake);
    assert!(again.player.dreaming);
    assert_eq!(again.arrival, Some(way), "he has yet to land");
    assert_eq!(again.level.dream.now, Some(DreamWay::Ship));
    assert_eq!(again.level.dream.dreams, 0, "it counts when he lands");
    assert_eq!(again.level.end.voyage, None);
    assert!(again.world.is_warded(AetherPlan.bed()), "before any land");
    // He has landed, walks to the door, and the world is left again.
    again.arrival = None;
    let door = beside_the_bed() + Vec3::new(-6.0, 0.0, 4.0);
    stand(&mut again, door);
    again.close().expect("closes");
    let mut again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::Aether);
    assert_eq!(again.player.body.pos, door, "he keeps his place");
    assert!(again.player.dreaming && again.arrival.is_none());
    assert_eq!(again.level.dream.now, Some(DreamWay::Ship));
    // By whatever way he leaves, the dream is over.
    again
      .switch_dimension(DimensionId::Overworld)
      .expect("the Overworld opens");
    assert!(!again.player.dreaming);
    assert_eq!(again.level.dream.now, None);
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_a_place_of_the_dream_wins_over_a_level_of_the_land() {
    // A crash between the level and the player of the first save at home.
    let dir = scratch("r618_after_the_level");
    let mut session = open(&dir);
    let bath = Vec3::new(7.5, 212.0, -3.5);
    stand(&mut session, bath);
    session.player.dreaming = true;
    session.close().expect("closes");
    let again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::Aether);
    assert_eq!(again.player.body.pos, bath);
    assert!(again.arrival.is_none(), "he is awake where he was");
    assert_eq!(again.level.dream.now, Some(DreamWay::Command));
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_a_dead_sleeper_waits_for_no_landing() {
    let dir = scratch("r618_dead_sleeper");
    let mut session = open(&dir);
    session.level.dream.now = Some(DreamWay::Bed);
    session.player.dead = true;
    session.player.health = 0.0;
    session.close().expect("closes");
    let again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::Aether);
    assert_eq!(again.player.body.pos, beside_the_bed());
    assert!(again.arrival.is_none() && again.player.dead);
    // His respawn leads out of the dream.
    let home = again.player.respawn_dimension();
    assert_eq!(home, DimensionId::Overworld);
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_the_landing_is_that_of_the_dream() {
    let way = Arrival::into_the_dream();
    assert_eq!(way.landing, Landing::Dream);
    assert_eq!(way.focus(), AetherPlan.bedside());
  }
}
