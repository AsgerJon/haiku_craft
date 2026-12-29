//! Respawn points in any dimension (R539; design 10.2, 13.5): where a
//! trip out of the End lands, and the respawn anchor that cannot be used.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Axis, BlockPos, DimensionId};
use haiku_player::world_spawn_spot;

use super::travel::block_feet;
use super::{Session, NO_HOME_BED_MESSAGE};
use crate::arrival::{Arrival, Landing};
use crate::game_error::GameError;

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
  /// The dimension a trip out of the End leads to: that of the player's
  /// respawn point, and the Overworld when he has none (Spec L165,
  /// design 13.5; R539).
  pub(super) fn exit_dimension(&self) -> DimensionId {
    self.player.respawn_dimension()
  }

  /// The block a trip out of the End leads to: the respawn point, and
  /// the world spawn point when there is none (Spec L165; R539).
  pub(super) fn exit_target(&self) -> BlockPos {
    self.player.respawn.map_or(self.world.spawn, |p| p.pos)
  }

  /// Lands a trip out of the End, whose chunks are `Full` (design 13.5;
  /// R539). The player stands beside his bed or anchor, which is not
  /// charged for it (APPROX: the design says only that he "arrives at
  /// whichever he chose"), and a fresh kit is due at the stronghold that
  /// holds it (R535). With no point he stands on the safe spot nearest
  /// the world spawn point, as after a death (Spec L4155; R572).
  ///
  /// A point that cannot be used, for a bed that is gone or an anchor
  /// with no charge, is lost and announced as at a respawn (Spec L4154),
  /// and the player lands at the world spawn point of the Overworld. While
  /// the End is still on its way to the disk he waits here first (R720).
  ///
  /// # Errors
  ///
  /// `GameError::Save` when the change of dimension cannot save.
  ///
  /// # Panics
  ///
  /// When the point lies in another dimension than the one the trip
  /// opened, which `exit_dimension` rules out.
  pub(super) fn land_at_exit(
    &mut self,
    mut arrival: Arrival,
  ) -> Result<(), GameError> {
    let Some(point) = self.player.respawn else {
      // The spawn cell itself may be built over since the world was made.
      // APPROX: with no safe spot in the radius, for which the documents
      // give no rule, he stands in the spawn cell all the same.
      let feet = world_spawn_spot(&self.world)
        .unwrap_or_else(|| block_feet(arrival.target));
      self.place_player(feet);
      return Ok(());
    };
    assert_eq!(
      point.dimension, self.dimension,
      "a trip out of the End opens the dimension of the respawn point"
    );
    if arrival.target != point.pos {
      // The chunks that loaded are not the point's: wait for those.
      arrival.target = point.pos;
      self.arrival = Some(arrival);
      self.wait_at_focus();
      return Ok(());
    }
    if let Some(feet) = self.player.respawn_spot(&self.world) {
      self.place_player(feet);
      self.face(point.angle);
      self.renew_kits_at_bed(point.pos);
      return Ok(());
    }
    let home = DimensionId::Overworld;
    if self.dimension != home && !self.may_go_on()? {
      self.arrival = Some(arrival);
      return Ok(());
    }
    self.player.respawn = None;
    self.chat.push(NO_HOME_BED_MESSAGE.to_owned());
    // R572: the trip goes on, and it is set before the dimension changes,
    // so that `save_all` does not write the player at this focus. The
    // files keep him in the exit portal of the End.
    self.arrival = Some(Arrival {
      target: self.world.spawn,
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::Spawn,
    });
    if self.dimension != DimensionId::Overworld {
      self.switch_dimension(DimensionId::Overworld)?;
    }
    self.wait_at_focus();
    Ok(())
  }

  /// Drops the respawn point when it is an anchor that cannot be used:
  /// it is gone, holds no charge, or has no standing spot (Spec L4152).
  /// Returns whether it did. The chat line comes with the respawn that
  /// follows, in the Overworld, as for a bed that is gone (L4154).
  ///
  /// The respawn chunks of the point's dimension must be `Full`.
  pub(super) fn drop_unusable_anchor(&mut self) -> bool {
    let Some(point) = self.player.respawn else {
      return false;
    };
    if point.dimension == DimensionId::Overworld
      || self.player.respawn_spot(&self.world).is_some()
    {
      return false;
    }
    self.player.respawn = None;
    true
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::sync::Arc;
  use std::time::{Duration, Instant};

  use haiku_content::{
    BlockKind, Content, DamageSource, DamageType, ItemKind, PropertyKey,
    RockKind,
  };
  use haiku_core::{Direction, Rng, Vec3};
  use haiku_gen::{PointKind, StrongholdPlan, StrongholdSite};
  use haiku_items::{Hand, ItemStack};
  use haiku_player::{
    PlayerInput, PlayerTickContext, RespawnKind, RespawnPoint,
  };
  use haiku_world::SetBlockFlags;

  use super::*;
  use crate::session::stronghold_fixture::{
    is_kind, open, scratch, stand, wait_ring,
  };
  use crate::session::RESPAWN_SET_MESSAGE;

  /// How long a wait for a respawn may take, in seconds.
  const WAKE_SECS: u64 = 600;

  /// The pitch that looks from the eyes of a player standing one and a
  /// half cells before an anchor at its north face.
  const PITCH_DOWN: f32 = 35.0;

  /// A session in the Nether on the sanctuary nearest the origin, with
  /// the player at the front of its first anchor and the ground round
  /// him `Full`.
  struct Roof {
    session: Session,
    site: StrongholdSite,
    plan: Arc<StrongholdPlan>,
    /// The four anchors by slot.
    anchors: Vec<BlockPos>,
  }

  /// The feet of a player who stands in front of the anchor at `a`.
  fn front(a: BlockPos) -> Vec3 {
    Vec3::new(f64::from(a.x) + 0.5, f64::from(a.y), f64::from(a.z) - 1.5)
  }

  /// Switches `session` into the Nether and loads the sanctuary round
  /// its first anchor.
  fn onto_the_roof(mut session: Session) -> Roof {
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    let site = session.generator.sanctuary_site_nearest(0, 0);
    let plan = session.generator.sanctuary_plan(&site);
    let mut anchors: Vec<(u8, BlockPos)> = plan
      .points_of(PointKind::Anchor)
      .map(|p| (p.slot, p.pos))
      .collect();
    anchors.sort_by_key(|&(slot, _)| slot);
    let anchors: Vec<BlockPos> = anchors.into_iter().map(|a| a.1).collect();
    assert!(anchors.len() >= 4, "design 13.4: at least 4 anchors");
    wait_ring(&mut session, front(anchors[0]));
    Roof {
      session,
      site,
      plan,
      anchors,
    }
  }

  /// The charges of the anchor at `at`.
  fn charges(s: &Session, at: BlockPos) -> u8 {
    let state = s.world.block(at).expect("the chunk is loaded");
    s.world
      .content()
      .blocks
      .value(state, PropertyKey::Charges)
      .expect("an anchor carries charges")
  }

  /// Gives the anchor at `at` exactly `n` charges.
  fn set_charges(s: &mut Session, at: BlockPos, n: u8) {
    let c = Content::get();
    let state = s.world.block(at).expect("the chunk is loaded");
    let next = c.blocks.with_value(state, PropertyKey::Charges, n);
    s.world
      .set_block(at, next, SetBlockFlags::DEFAULT)
      .expect("the chunk is loaded");
  }

  /// Presses use for one tick as the player, standing at `from` with his
  /// eyes pitched `pitch` down, and releases it. Returns the chat lines.
  fn press(s: &mut Session, from: Vec3, pitch: f32) -> Vec<String> {
    stand(s, from);
    let input = PlayerInput {
      use_item: true,
      use_held: true,
      pitch,
      ..PlayerInput::default()
    };
    let mut lines = s.tick(&input).expect("the tick runs");
    stand(s, from);
    lines.extend(s.tick(&PlayerInput::default()).expect("the release"));
    lines
  }

  /// Puts `count` of `item` in the main hand.
  fn hold(s: &mut Session, item: ItemKind, count: u8) {
    let c = Content::get();
    *s.player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(item, count, c));
  }

  /// Kills the player as a hit does, and routes what the tick says.
  fn kill(s: &mut Session) {
    let mut rng = Rng::new(3);
    let src = DamageSource::new(DamageType::PlayerAttack);
    s.player.hurt(&src, 1000.0, &mut s.world, &mut rng);
    assert!(s.player.dead);
    let events = {
      let mut ctx = PlayerTickContext {
        world: &mut s.world,
        block_entities: &mut s.block_entities,
        target: None,
        entity_boxes: &[],
        rng: &mut rng,
        enchant_seed: 0,
      };
      s.player.tick(&PlayerInput::default(), &mut ctx)
    };
    for event in events {
      s.route_player_event(event, &[]);
    }
  }

  /// Respawns the dead player and ticks until he lives. Returns the chat
  /// lines of the wake.
  fn wake(s: &mut Session) -> Vec<String> {
    s.respawn();
    let mut lines = std::mem::take(&mut s.chat);
    let started = Instant::now();
    while s.player.dead {
      assert!(
        started.elapsed() < Duration::from_secs(WAKE_SECS),
        "gave up waiting for the respawn"
      );
      lines.extend(s.tick(&PlayerInput::default()).expect("ticks"));
    }
    lines
  }

  /// Whether the player's feet stand beside, or on, the block at `at`.
  fn beside(s: &Session, at: BlockPos) -> bool {
    let f = s.player.body.pos;
    let dx = f.x - (f64::from(at.x) + 0.5);
    let dz = f.z - (f64::from(at.z) + 0.5);
    let dy = f.y - f64::from(at.y);
    dx.abs() <= 1.01 && dz.abs() <= 1.01 && (0.0..=1.01).contains(&dy)
  }

  /// Takes the kits of both chests of the sanctuary.
  fn draw_the_sixth_kit(s: &mut Session, index: u32) {
    for slot in 0..2 {
      s.level.strongholds.take_chest_kit(index, 6, slot);
    }
    assert!(!s.level.strongholds.chest_kit_due(index, 6, 0));
    assert!(!s.level.strongholds.chest_kit_due(index, 6, 1));
  }

  /// Whether both chests of the sanctuary hold a fresh sixth kit.
  fn sixth_kit_due(s: &Session, index: u32) -> bool {
    s.level.strongholds.chest_kit_due(index, 6, 0)
      && s.level.strongholds.chest_kit_due(index, 6, 1)
  }

  /// Ticks `s` until `done` holds, with the player held at `hold` when
  /// given, and returns the chat lines of the ticks.
  fn tick_until(
    s: &mut Session,
    what: &str,
    hold: Option<Vec3>,
    done: impl Fn(&Session) -> bool,
  ) -> Vec<String> {
    let mut lines = std::mem::take(&mut s.chat);
    let started = Instant::now();
    while !done(s) {
      assert!(
        started.elapsed() < Duration::from_secs(WAKE_SECS),
        "gave up waiting for {what}: in {:?} at {:?}, arrival {:?}, \
         dead {}, timer {:?}",
        s.dimension,
        s.player.body.pos,
        s.arrival,
        s.player.dead,
        s.portal_timer,
      );
      if let Some(feet) = hold {
        stand(s, feet);
        s.player.health = s.player.max_health();
      }
      lines.extend(s.tick(&PlayerInput::default()).expect("ticks"));
    }
    lines
  }

  /// Puts the player through an End Portal of the End: opens the End,
  /// puts a portal at the arrival point, holds the player in it until he
  /// leaves, and waits for his landing. Returns the chat lines.
  fn leave_the_end(s: &mut Session, step: &str) -> Vec<String> {
    s.switch_dimension(DimensionId::End).expect("the End opens");
    let feet = Vec3::new(100.5, 50.0, 0.5);
    wait_ring(s, feet);
    // The cooldown of the last trip runs down only outside a portal, and
    // the portal of an earlier visit is saved with its chunk.
    let cell = BlockPos::new(100, 50, 0);
    let air = s.world.content().blocks.default_state(BlockKind::Air);
    s.world
      .set_block(cell, air, SetBlockFlags::RAW)
      .expect("the cell is loaded");
    for _ in 0..12 {
      stand(s, feet);
      s.tick(&PlayerInput::default()).expect("ticks");
    }
    stand(s, feet);
    let c = s.world.content();
    let portal = c.blocks.default_state(BlockKind::EndPortal);
    s.world
      .set_block(cell, portal, SetBlockFlags::RAW)
      .expect("the cell is loaded");
    let mut lines =
      tick_until(s, &format!("the trip, {step}"), Some(feet), |s| {
        s.dimension != DimensionId::End
      });
    lines.extend(tick_until(s, &format!("the landing, {step}"), None, |s| {
      s.arrival.is_none()
    }));
    lines
  }

  #[test]
  fn r539_t3_a_sanctuary_has_four_full_anchors_and_glowstone_fills_them() {
    let mut roof = onto_the_roof(open(&scratch("r539_t3")));
    let s = &mut roof.session;
    let c = Content::get();
    assert!(roof.plan.is_sanctuary());
    for &a in &roof.anchors {
      assert!(is_kind(s, a, BlockKind::RespawnAnchor), "{a:?}");
      assert_eq!(charges(s, a), 4, "fully charged when the world is made");
      let state = s.world.block(a).expect("loaded");
      assert_eq!(c.blocks.info(state).emission, 15, "full light");
    }
    // Glowstone charges an empty anchor to four and no further.
    let last = roof.anchors[3];
    set_charges(s, last, 0);
    hold(s, ItemKind::Block(BlockKind::Glowstone), 6);
    for want in [1, 2, 3, 4, 4] {
      press(s, front(last), PITCH_DOWN);
      assert_eq!(charges(s, last), want);
    }
    let left = s.player.inventory.hand(Hand::Main).map(|st| st.count);
    assert_eq!(left, Some(2), "four were used and the fifth was kept");
    // A use with an empty hand in the Nether sets the respawn point.
    *s.player.inventory.hand_mut(Hand::Main) = None;
    let first = roof.anchors[0];
    let lines = press(s, front(first), PITCH_DOWN);
    assert!(lines.iter().any(|l| l == RESPAWN_SET_MESSAGE), "{lines:?}");
    let point = s.player.respawn.expect("the point is set");
    assert_eq!(point.pos, first);
    assert_eq!(point.kind, RespawnKind::Anchor);
    assert_eq!(point.dimension, DimensionId::Nether);
    assert_eq!(charges(s, first), 4, "setting the point costs nothing");
  }

  #[test]
  fn r539_every_death_wakes_him_at_the_anchor_for_one_charge() {
    let mut roof = onto_the_roof(open(&scratch("r539_deaths")));
    let index = roof.site.index;
    let a = roof.anchors[0];
    let s = &mut roof.session;
    s.player.respawn = Some(RespawnPoint::anchor(a, 0.0));
    draw_the_sixth_kit(s, index);
    // He dies in the Nether and wakes at the anchor, a charge poorer, with
    // a fresh sixth kit in the chests of the sanctuary (design 13.5).
    kill(s);
    wake(s);
    assert_eq!(s.dimension, DimensionId::Nether);
    assert!(beside(s, a), "{:?} is not beside {a:?}", s.player.body.pos);
    assert_eq!(charges(s, a), 3);
    assert!(sixth_kit_due(s, index), "the kits are due again");
    // He dies in the Overworld and wakes in the Nether all the same.
    draw_the_sixth_kit(s, index);
    s.switch_dimension(DimensionId::Overworld).expect("opens");
    let feet = s.player.body.pos;
    wait_ring(s, feet);
    kill(s);
    wake(s);
    assert_eq!(s.dimension, DimensionId::Nether);
    assert!(beside(s, a));
    assert_eq!(charges(s, a), 2);
    assert!(sixth_kit_due(s, index));
    // He dies in the End, as the design says, and wakes beside the portal.
    draw_the_sixth_kit(s, index);
    s.switch_dimension(DimensionId::End).expect("opens");
    let feet = s.player.body.pos;
    wait_ring(s, feet);
    kill(s);
    wake(s);
    assert_eq!(s.dimension, DimensionId::Nether);
    assert!(beside(s, a));
    assert_eq!(charges(s, a), 1);
    assert!(sixth_kit_due(s, index));
    // The last charge is spent, and the point stays until the next death.
    kill(s);
    wake(s);
    assert!(beside(s, a));
    assert_eq!(charges(s, a), 0);
    assert!(s.player.respawn.is_some());
    // With no charge the point is lost and he wakes at the world spawn.
    kill(s);
    let lines = wake(s);
    assert_eq!(s.dimension, DimensionId::Overworld);
    assert_eq!(s.player.respawn, None, "the point is lost");
    assert!(lines.iter().any(|l| l == NO_HOME_BED_MESSAGE), "{lines:?}");
    let spawn = s.world.spawn;
    let f = s.player.body.pos;
    let reach = (f.x - f64::from(spawn.x)).hypot(f.z - f64::from(spawn.z));
    assert!(reach <= 12.0, "he woke {reach:.1} blocks from the spawn");
    assert_eq!(charges_after_reload(s, a), 0, "the anchor stays empty");
  }

  /// The charges of the anchor at `at`, read in the Nether.
  fn charges_after_reload(s: &mut Session, at: BlockPos) -> u8 {
    s.switch_dimension(DimensionId::Nether).expect("opens");
    wait_ring(s, front(at));
    charges(s, at)
  }

  #[test]
  fn r539_a_bed_wakes_him_in_the_overworld_and_the_end_exit_follows() {
    let mut session = open(&scratch("r539_beds"));
    // A bed high above the ground of the Overworld, on a floor of stone.
    let head = BlockPos::new(200, 250, 200);
    wait_ring(&mut session, Vec3::new(200.5, 251.0, 200.5));
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for dx in -2..=2 {
      for dz in -2..=2 {
        let at = BlockPos::new(head.x + dx, head.y - 1, head.z + dz);
        session
          .world
          .set_block(at, stone, SetBlockFlags::RAW)
          .expect("loaded");
      }
    }
    let south = u8::try_from(
      Direction::HORIZONTAL
        .iter()
        .position(|&d| d == Direction::South)
        .expect("south is horizontal"),
    )
    .expect("four facings");
    let part = |p: u8| {
      let base = c.blocks.default_state(BlockKind::Bed(
        haiku_content::DyeColor::Red,
      ));
      let key = PropertyKey::HorizontalFacing;
      let s = c.blocks.with_value(base, key, south);
      c.blocks.with_value(s, PropertyKey::BedPart, p)
    };
    let foot = head.offset(Direction::North);
    session
      .world
      .set_block(head, part(1), SetBlockFlags::RAW)
      .expect("loaded");
    session
      .world
      .set_block(foot, part(0), SetBlockFlags::RAW)
      .expect("loaded");
    let mut roof = onto_the_roof(session);
    let index = roof.site.index;
    let a = roof.anchors[0];
    let s = &mut roof.session;
    s.player.respawn = Some(RespawnPoint::bed(head, 0.0));
    // Dying in the Nether, he wakes beside the bed in the Overworld.
    kill(s);
    wake(s);
    assert_eq!(s.dimension, DimensionId::Overworld);
    assert!(beside(s, head), "{:?}", s.player.body.pos);
    assert!(s.player.respawn.is_some(), "the bed point is kept");
    // Dying in the End, the same.
    s.switch_dimension(DimensionId::End).expect("opens");
    let feet = s.player.body.pos;
    wait_ring(s, feet);
    kill(s);
    wake(s);
    assert_eq!(s.dimension, DimensionId::Overworld);
    assert!(beside(s, head));
    // Leaving the End, he arrives at the bed.
    leave_the_end(s, "to the bed");
    assert_eq!(s.dimension, DimensionId::Overworld);
    assert!(beside(s, head), "{:?}", s.player.body.pos);
    // With no respawn point he arrives at the world spawn, on the safe
    // spot of a respawn since R572 and not in the spawn cell itself.
    s.player.respawn = None;
    leave_the_end(s, "to the spawn");
    assert_eq!(s.dimension, DimensionId::Overworld);
    assert!(at_the_world_spawn(s), "{:?}", s.player.body.pos);
    // With an anchor he arrives at the anchor, which pays nothing, and
    // the kits of the sanctuary are due again.
    s.player.respawn = Some(RespawnPoint::anchor(a, 0.0));
    draw_the_sixth_kit(s, index);
    leave_the_end(s, "to the anchor");
    assert_eq!(s.dimension, DimensionId::Nether);
    assert!(beside(s, a), "{:?}", s.player.body.pos);
    assert_eq!(charges(s, a), 4, "the exit does not charge the anchor");
    assert!(sixth_kit_due(s, index));
    // An anchor with no charge is lost on the way out of the End, and he
    // arrives at the world spawn.
    set_charges(s, a, 0);
    let lines = leave_the_end(s, "with no charge");
    assert_eq!(s.dimension, DimensionId::Overworld);
    assert_eq!(s.player.respawn, None);
    assert!(lines.iter().any(|l| l == NO_HOME_BED_MESSAGE), "{lines:?}");
    assert!(at_the_world_spawn(s), "{:?}", s.player.body.pos);
  }

  /// Whether the player stands on the safe spot nearest the world spawn
  /// (R572). The tick that lands him may move him a little.
  fn at_the_world_spawn(s: &Session) -> bool {
    let spot = world_spawn_spot(&s.world).expect("a safe spot is near");
    let f = s.player.body.pos;
    (f.x - spot.x).abs() < 0.3
      && (f.y - spot.y).abs() < 1.0
      && (f.z - spot.z).abs() < 0.3
  }

  /// A trip out of the End to `target`, whose chunks are `Full`.
  fn out_of_the_end(target: BlockPos) -> Arrival {
    Arrival {
      target,
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::Spawn,
    }
  }

  #[test]
  fn r572_the_end_exit_lands_on_top_of_a_spawn_cell_built_over() {
    let mut session = open(&scratch("r572_built_over"));
    let s = &mut session;
    let start = s.player.body.pos;
    wait_ring(s, start);
    // The world spawn is moved to a cell that is free, then built over.
    let free = world_spawn_spot(&s.world).expect("a safe spot is near");
    let cell = BlockPos::containing(free);
    s.world.spawn = cell;
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for up in 0..2 {
      s.world
        .set_block(cell.add(0, up, 0), stone, SetBlockFlags::RAW)
        .expect("the chunk is loaded");
    }
    assert_eq!(s.player.respawn, None, "he has no bed");
    s.land_at_exit(out_of_the_end(cell)).expect("he lands");
    assert!(s.arrival.is_none(), "the trip is over");
    let on_top = block_feet(cell.add(0, 2, 0));
    assert_eq!(s.player.body.pos, on_top, "on his own stones, not in them");
    // A death with no bed turns him the way the world spawn looks.
    s.world.spawn_angle = 90.0;
    kill(s);
    wake(s);
    let look = Some((90.0, Some(0.0)));
    assert_eq!(s.take_facing(), look, "the game takes the look");
  }

  #[test]
  fn r572_the_game_takes_the_yaw_of_an_anchor() {
    let mut roof = onto_the_roof(open(&scratch("r572_yaw")));
    let a = roof.anchors[0];
    let s = &mut roof.session;
    s.player.respawn = Some(RespawnPoint::anchor(a, 45.0));
    s.land_at_exit(out_of_the_end(a)).expect("he lands");
    assert!(beside(s, a), "{:?}", s.player.body.pos);
    assert_eq!(s.player.body.yaw, 45.0);
    assert_eq!(s.take_facing(), Some((45.0, None)), "out of the End");
    s.player.respawn = Some(RespawnPoint::anchor(a, -30.0));
    kill(s);
    wake(s);
    assert!(beside(s, a), "{:?}", s.player.body.pos);
    let look = Some((-30.0, Some(0.0)));
    assert_eq!(s.take_facing(), look, "after a death");
  }
}
