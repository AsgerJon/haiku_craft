//! The provision chests of the staging halls in the session (stronghold
//! design 10.1, 10.2, 11.3, 13.5; R535): the kit a chest shows when it is
//! opened, and the renewal of the kits when the player wakes at a bed of
//! a stronghold or comes back from the End.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId};
use haiku_gen::PointKind;
use haiku_items::{kit, kit_of_place, BlockEntity};

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chat line of a respawn at a bed of a stronghold: the kits are due
/// again (design 10.2; R535).
pub(super) const KITS_RENEWED_MESSAGE: &str =
  "Fresh kits wait in the provision chests of this stronghold.";

/// The chat line of a provision chest that has no room for its kit
/// (R535).
pub(super) const NO_ROOM_FOR_KIT_MESSAGE: &str =
  "The provision chest cannot hold the kit: empty some of its slots.";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// The stronghold site index, the provision place (0 to 6) and the
  /// number of the chest (0 or 1 of its place) of the provision chest at
  /// `pos`, or `None` when no plan of this dimension names a chest there.
  ///
  /// A provision chest that stands outside every plan, such as one given
  /// by command, is an ordinary store that issues nothing (R535). The
  /// Overworld holds the strongholds and the Nether the sanctuaries.
  pub(super) fn provision_chest_at(
    &self,
    pos: BlockPos,
  ) -> Option<(u32, u8, u8)> {
    let (site, plan) = match self.dimension {
      DimensionId::Overworld => {
        let site = self.generator.stronghold_site_nearest(pos.x, pos.z);
        let plan = self.generator.stronghold_plan(&site);
        (site, plan)
      }
      DimensionId::Nether => {
        let site = self.generator.sanctuary_site_nearest(pos.x, pos.z);
        let plan = self.generator.sanctuary_plan(&site);
        (site, plan)
      }
      DimensionId::End => return None,
    };
    let found = plan
      .points_of(PointKind::ProvisionChest)
      .find(|point| point.pos == pos)
      .map(|point| (site.index, point.level, point.slot));
    found
  }

  /// Handles the opening of the provision chest at `pos`, whose screen
  /// is already open on the player (design 10.2; R535).
  ///
  /// When the record says that a kit is due at this chest, the chest is
  /// given the full kit of its place and the record marks it drawn.
  /// Issued stacks that an earlier kit left in the chest are replaced,
  /// and whatever else the player left inside stays where it is. A chest
  /// with no room for the kit is not opened: the screen closes with a
  /// line in the chat, and the kit stays due. A chest that is not due
  /// shows what it holds, so walking away and coming back does not
  /// refill it (T7).
  ///
  /// # Panics
  ///
  /// When the chest has no container block entity, which opening it
  /// makes.
  pub(super) fn provisions_opened(&mut self, pos: BlockPos) {
    let Some((index, place, slot)) = self.provision_chest_at(pos) else {
      return;
    };
    if !self.level.strongholds.chest_kit_due(index, place, slot) {
      return;
    }
    let c = self.world.content();
    let stacks = kit(kit_of_place(place), c);
    let Some(BlockEntity::Chest(container)) =
      self.block_entities.get_mut(pos)
    else {
      panic!("the provision chest at {pos:?} has no container");
    };
    let free: Vec<usize> = (0..container.len())
      .filter(|&i| container.slot(i).is_none_or(|s| s.issued))
      .collect();
    if free.len() < stacks.len() {
      self.player.menu = None;
      self.chat.push(NO_ROOM_FOR_KIT_MESSAGE.to_owned());
      return;
    }
    for &i in &free {
      *container.slot_mut(i) = None;
    }
    for (stack, &i) in stacks.into_iter().zip(&free) {
      *container.slot_mut(i) = Some(stack);
    }
    let drawn = self.level.strongholds.take_chest_kit(index, place, slot);
    assert!(drawn, "the kit was due at the chest at {pos:?}");
  }

  /// Makes a fresh kit due at every provision place of the stronghold
  /// that holds the bed or respawn anchor at `at`, and says so in the
  /// chat. Returns whether a stronghold holds it (design 10.2, 13.5;
  /// R535, R539).
  ///
  /// The stronghold is the site nearest to the block whose plan holds it.
  /// Beds are an Overworld device and lie in the strongholds; anchors are
  /// a Nether device and lie in the sanctuaries, whose sites are the
  /// strongholds' (design 13.3), so a sanctuary renews the kits of its
  /// stronghold, its own sixth kit included. Nothing holds a block in
  /// the End.
  pub(super) fn renew_kits_at_bed(&mut self, at: BlockPos) -> bool {
    let (index, holds) = match self.dimension {
      DimensionId::Overworld => {
        let site = self.generator.stronghold_site_nearest(at.x, at.z);
        let plan = self.generator.stronghold_plan(&site);
        (site.index, plan.bounds().contains(at))
      }
      DimensionId::Nether => {
        let site = self.generator.sanctuary_site_nearest(at.x, at.z);
        let plan = self.generator.sanctuary_plan(&site);
        (site.index, plan.bounds().contains(at))
      }
      DimensionId::End => return false,
    };
    if !holds {
      return false;
    }
    self.level.strongholds.renew_kits(index);
    self.chat.push(KITS_RENEWED_MESSAGE.to_owned());
    true
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::rc::Rc;
  use std::sync::Arc;

  use haiku_audio::Audio;
  use haiku_content::{
    BlockKind, BlockStateId, Content, DamageSource, DamageType, ItemKind,
    PropertyKey, RockKind,
  };
  use haiku_core::{
    Aabb, ChunkPos, DimensionHeights, Direction, Rng, Vec3,
  };
  use haiku_gen::{PlanPart, StrongholdPlan, StrongholdSite};
  use haiku_items::{
    ItemStack, Menu, MenuKind, SlotRef, TOO_EXPENSIVE,
  };
  use haiku_mobs::EntityKind;
  use haiku_player::{GameMode, PlayerEvent, PlayerInput, PlayerTickContext};
  use haiku_save::{
    LevelData, SaveLayout, StrongholdRecord, WorldSave,
  };
  use haiku_world::{
    Chunk, ChunkStatus, Clock, Difficulty, GameRules, SetBlockFlags, Weather,
  };

  use super::*;
  use crate::stronghold_watch::StrongholdWatch;

  /// A new folder for a test world, emptied first.
  fn scratch(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_provisions_{tag}_{}", std::process::id()));
    if dir.exists() {
      std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
  }

  /// A session on a new world of seed 5 kept under `dir`.
  fn session_in(dir: &std::path::Path) -> Session {
    let c = Content::get();
    let level = LevelData {
      world_name: "provisions".to_owned(),
      seed: 5,
      game_time: 0,
      clock: Clock::new(),
      weather: Weather::new(&mut Rng::new(1)),
      spawn: BlockPos::new(0, 64, 0),
      spawn_angle: 0.0,
      default_game_mode: GameMode::Survival,
      difficulty: Difficulty::Normal,
      difficulty_locked: false,
      commands_allowed: true,
      rules: GameRules::new(),
      last_played_ms: 0,
      created_ms: None,
      version_history: Vec::new(),
      dimension: DimensionId::Overworld,
      portals: Vec::new(),
      strongholds: StrongholdRecord::new(),
    };
    let layout = SaveLayout::new(dir.join("saves"), dir.join("backups"));
    let save = WorldSave::create(&layout, "world", &level, c)
      .expect("the world folder is new");
    let audio = Rc::new(Audio::silent());
    Session::create(save, level, c, 1, audio).expect("the session opens")
  }

  /// A stronghold of the world with a staging hall set up in a session.
  struct Hall {
    session: Session,
    site: StrongholdSite,
    plan: Arc<StrongholdPlan>,
    /// The level of the hall, and so its kit.
    level: u8,
    /// The two chests of the hall.
    chests: Vec<BlockPos>,
    /// The head of the first bed.
    bed: BlockPos,
  }

  /// Loads an empty `Full` chunk at `pos` unless one is loaded.
  fn ensure(session: &mut Session, pos: ChunkPos) {
    if session.world.chunk(pos).is_some() {
      return;
    }
    let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
    chunk.status = ChunkStatus::Full;
    session.world.insert_chunk(chunk);
  }

  /// Loads the chunks within `reach` of `centre`.
  fn ensure_ring(session: &mut Session, centre: ChunkPos, reach: i32) {
    for dz in -reach..=reach {
      for dx in -reach..=reach {
        ensure(session, ChunkPos::new(centre.x + dx, centre.z + dz));
      }
    }
  }

  fn put(session: &mut Session, at: BlockPos, state: BlockStateId) {
    session
      .world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the cell lies in a loaded chunk");
  }

  /// The second built level of the nearest stronghold when there is one,
  /// with its hall made of stone floor, two provision chests and four
  /// beds, in loaded chunks (R535).
  fn hall(tag: &str) -> Hall {
    let c = Content::get();
    let mut session = session_in(&scratch(tag));
    let site = session.generator.stronghold_site_nearest(0, 0);
    let plan = session.generator.stronghold_plan(&site);
    let first = site.first_number();
    let level = if first < 5 { first + 1 } else { first };
    let place = level - 1;
    ensure_ring(&mut session, BlockPos::new(0, 64, 0).chunk(), 2);
    let chests: Vec<BlockPos> = plan
      .points_of(PointKind::ProvisionChest)
      .filter(|p| p.level == place)
      .map(|p| p.pos)
      .collect();
    assert_eq!(chests.len(), 2, "a hall holds two provision chests");
    let heads: Vec<BlockPos> = plan
      .points_of(PointKind::BedHead)
      .filter(|p| p.level == place)
      .map(|p| p.pos)
      .collect();
    let feet: Vec<BlockPos> = plan
      .points_of(PointKind::BedFoot)
      .filter(|p| p.level == place)
      .map(|p| p.pos)
      .collect();
    assert!(heads.len() >= 4 && feet.len() == heads.len());
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let bed = BlockKind::Bed(haiku_content::DyeColor::Red);
    let south = u8::try_from(
      Direction::HORIZONTAL
        .iter()
        .position(|&d| d == Direction::South)
        .expect("south is horizontal"),
    )
    .expect("four facings");
    let with_part = |part: u8| {
      let s = c.blocks.with_value(
        c.blocks.default_state(bed),
        PropertyKey::HorizontalFacing,
        south,
      );
      c.blocks.with_value(s, PropertyKey::BedPart, part)
    };
    for &at in heads.iter().chain(&feet).chain(&chests) {
      ensure_ring(&mut session, at.chunk(), 1);
    }
    for &head in &heads {
      for dz in -3..=1 {
        for dx in -2..=2 {
          let floor = BlockPos::new(head.x + dx, head.y - 1, head.z + dz);
          put(&mut session, floor, stone);
        }
      }
    }
    for (&head, &foot) in heads.iter().zip(&feet) {
      put(&mut session, head, with_part(1));
      put(&mut session, foot, with_part(0));
    }
    let chest = c.blocks.default_state(BlockKind::ProvisionChest);
    for &at in &chests {
      put(&mut session, at, chest);
    }
    let bed = heads[0];
    Hall {
      session,
      site,
      plan,
      level,
      chests,
      bed,
    }
  }

  /// Opens the provision chest at `pos` as the player's use does: the
  /// block entity exists, the screen is open, and the event is routed.
  fn open(session: &mut Session, pos: BlockPos) {
    if session.block_entities.get(pos).is_none() {
      let entity = BlockEntity::empty_for(BlockKind::ProvisionChest)
        .expect("a chest keeps a container");
      session.block_entities.insert(pos, entity);
    }
    session.player.menu = Some(Menu::provisions(pos));
    session.route_player_event(PlayerEvent::ProvisionsOpened { pos }, &[]);
  }

  /// The stacks in the container of the chest at `pos`.
  fn held(session: &Session, pos: BlockPos) -> Vec<ItemStack> {
    let Some(BlockEntity::Chest(container)) = session.block_entities.get(pos)
    else {
      panic!("the chest at {pos:?} holds a container");
    };
    (0..container.len())
      .filter_map(|i| container.slot(i).cloned())
      .collect()
  }

  /// Takes everything out of the chest at `pos` into the inventory.
  fn take_all(session: &mut Session, pos: BlockPos) -> usize {
    let c = Content::get();
    let Some(BlockEntity::Chest(container)) =
      session.block_entities.get_mut(pos)
    else {
      panic!("the chest at {pos:?} holds a container");
    };
    let stacks = container.take_all();
    let n = stacks.len();
    for stack in stacks {
      let rest = session.player.inventory.insert(stack, c);
      assert!(rest.is_none(), "the inventory has room for the kit");
    }
    n
  }

  /// The item entities that lie in the world, as their stacks.
  fn dropped(session: &Session) -> Vec<ItemStack> {
    let everywhere = Aabb::new(
      Vec3::new(-1.0e6, -1.0e6, -1.0e6),
      Vec3::new(1.0e6, 1.0e6, 1.0e6),
    );
    session
      .entities
      .item_ids_in(everywhere)
      .into_iter()
      .filter_map(|id| match &session.entities.get(id)?.kind {
        EntityKind::Item(item) => Some(item.stack.clone()),
        _ => None,
      })
      .collect()
  }

  /// Kills the player and runs the death through the tick's routing.
  fn die(session: &mut Session) {
    let mut rng = Rng::new(3);
    let src = DamageSource::new(DamageType::PlayerAttack);
    session
      .player
      .hurt(&src, 1000.0, &mut session.world, &mut rng);
    assert!(session.player.dead);
    let events = {
      let mut ctx = PlayerTickContext {
        world: &mut session.world,
        block_entities: &mut session.block_entities,
        target: None,
        entity_boxes: &[],
        rng: &mut rng,
        enchant_seed: 0,
      };
      session.player.tick(&PlayerInput::default(), &mut ctx)
    };
    for event in events {
      session.route_player_event(event, &[]);
    }
  }

  #[test]
  fn r535_a_chest_gives_its_kit_once_and_the_other_chest_its_own() {
    let c = Content::get();
    let mut h = hall("once");
    let level = h.level;
    let place = level - 1;
    let want = kit(kit_of_place(place), c);
    assert_eq!(kit_of_place(place), level, "level n draws kit n");
    let (a, b) = (h.chests[0], h.chests[1]);
    let s = &mut h.session;
    open(s, a);
    assert_eq!(held(s, a), want, "the first opening shows the full kit");
    assert!(held(s, a).iter().all(|st| st.issued));
    assert!(!s.level.strongholds.chest_kit_due(h.site.index, place, 0));
    assert!(s.level.strongholds.chest_kit_due(h.site.index, place, 1));
    // Leaving and opening again does not refill what was taken.
    assert_eq!(take_all(s, a), want.len());
    open(s, a);
    open(s, a);
    assert!(held(s, a).is_empty(), "no refill without a renewal (T7)");
    // The second chest of the hall gives its own full kit.
    open(s, b);
    assert_eq!(held(s, b), want, "two chests, two kits (APPROX)");
    assert_eq!(take_all(s, b), want.len());
    open(s, b);
    assert!(held(s, b).is_empty());
    assert!(!s.level.strongholds.kit_due(h.site.index, place));
  }

  #[test]
  fn r535_what_the_player_leaves_inside_stays_for_him() {
    let c = Content::get();
    let mut h = hall("leaves");
    let a = h.chests[0];
    let s = &mut h.session;
    open(s, a);
    // He takes the kit and leaves a diamond and the bow's arrows.
    let kit_stacks = held(s, a);
    take_all(s, a);
    let Some(BlockEntity::Chest(container)) = s.block_entities.get_mut(a)
    else {
      panic!("a container");
    };
    *container.slot_mut(26) = Some(ItemStack::of(ItemKind::Diamond, 3, c));
    open(s, a);
    assert_eq!(held(s, a).len(), 1, "nothing is added while not due");
    s.level.strongholds.renew_kits(h.site.index);
    open(s, a);
    let after = held(s, a);
    assert_eq!(after.len(), kit_stacks.len() + 1);
    assert!(after.iter().any(|st| st.item == c.items.id(ItemKind::Diamond)
      && !st.issued));
    let issued = after.iter().filter(|st| st.issued).count();
    assert_eq!(issued, kit_stacks.len());
  }

  #[test]
  fn r535_a_kit_left_in_the_chest_is_replaced_not_doubled() {
    let c = Content::get();
    let mut h = hall("replaced");
    let a = h.chests[0];
    let s = &mut h.session;
    open(s, a);
    let first = held(s, a);
    s.level.strongholds.renew_kits(h.site.index);
    open(s, a);
    assert_eq!(held(s, a), first, "the old kit is replaced by the new");
    assert_eq!(held(s, a).len(), kit(kit_of_place(h.level - 1), c).len());
  }

  #[test]
  fn r535_a_chest_with_no_room_stays_closed_and_the_kit_stays_due() {
    let c = Content::get();
    let mut h = hall("full");
    let a = h.chests[0];
    let s = &mut h.session;
    s.block_entities.insert(
      a,
      BlockEntity::empty_for(BlockKind::ProvisionChest).expect("a store"),
    );
    let Some(BlockEntity::Chest(container)) = s.block_entities.get_mut(a)
    else {
      panic!("a container");
    };
    for i in 0..container.len() {
      *container.slot_mut(i) = Some(ItemStack::of(ItemKind::Stick, 1, c));
    }
    open(s, a);
    assert!(s.player.menu.is_none(), "the screen closes");
    assert!(s.chat.iter().any(|l| l.contains("cannot hold the kit")));
    assert!(s.level.strongholds.chest_kit_due(h.site.index, h.level - 1, 0));
    assert_eq!(held(s, a).len(), 27, "his sticks are untouched");
  }

  #[test]
  fn r535_a_provision_chest_outside_every_plan_issues_nothing() {
    let mut h = hall("outside");
    let far = BlockPos::new(h.site.axis.0 + 4000, 64, h.site.axis.1);
    ensure_ring(&mut h.session, far.chunk(), 0);
    let kind = BlockKind::ProvisionChest;
    let chest = Content::get().blocks.default_state(kind);
    put(&mut h.session, far, chest);
    assert_eq!(h.session.provision_chest_at(far), None);
    open(&mut h.session, far);
    assert!(held(&h.session, far).is_empty());
    assert!(h.session.level.strongholds.touched_sites().is_empty());
  }

  #[test]
  fn r535_the_chest_is_found_by_its_place_in_the_plan() {
    let h = hall("found");
    let place = h.level - 1;
    assert_eq!(
      h.session.provision_chest_at(h.chests[0]),
      Some((h.site.index, place, 0))
    );
    assert_eq!(
      h.session.provision_chest_at(h.chests[1]),
      Some((h.site.index, place, 1))
    );
    assert_eq!(h.session.provision_chest_at(h.bed), None);
  }

  #[test]
  fn r535_no_hopper_or_dropper_reaches_into_a_provision_chest() {
    assert!(!crate::triggered::keeps_store(BlockKind::ProvisionChest));
    assert!(crate::triggered::keeps_store(BlockKind::Barrel));
  }

  #[test]
  fn r535_t7_the_death_the_wake_the_refill_and_the_refusals() {
    let c = Content::get();
    let mut h = hall("t7");
    let place = h.level - 1;
    let want = kit(kit_of_place(place), c);
    let (a, b) = (h.chests[0], h.chests[1]);
    let bed = h.bed;
    let s = &mut h.session;
    // He sets his bed in the hall and draws the kit.
    s.player.body.pos = Vec3::new(
      f64::from(bed.x) + 0.5,
      f64::from(bed.y),
      f64::from(bed.z) + 1.5,
    );
    s.sleep_in(bed);
    assert_eq!(s.player.respawn.map(|p| p.pos), Some(bed));
    open(s, a);
    assert_eq!(take_all(s, a), want.len());
    let coal = ItemStack::of(ItemKind::Coal, 5, c);
    assert!(s.player.inventory.insert(coal, c).is_none());
    // The refusals: no workstation works the issued armour (T7).
    let helmet = want
      .iter()
      .find(|st| st.is_issued_armour(c))
      .expect("a kit has armour")
      .clone();
    let plan = haiku_items::plan_grindstone(Some(&helmet), None, c);
    assert!(plan.is_none(), "the grindstone refuses the piece");
    let mut anvil = Menu::anvil(bed);
    let mut blocks = haiku_items::BlockEntities::new();
    let mut rng = Rng::new(1);
    *s.player.inventory.slot_mut(30) = Some(helmet.clone());
    for click in [SlotRef::Player(30), SlotRef::AnvilLeft] {
      let action = haiku_items::ClickAction::Primary(click);
      let inv = &mut s.player.inventory;
      anvil.click(action, inv, &mut blocks, c, &mut rng);
    }
    let plan = anvil.anvil_plan(c).expect("the anvil answers");
    assert_eq!(plan.cost(), TOO_EXPENSIVE);
    assert!(anvil.anvil_result(c).is_none());
    // He dies far from the hall: the issued gear is destroyed, the rest
    // drops where he fell.
    s.player.body.pos = Vec3::new(
      f64::from(bed.x) + 0.5,
      f64::from(bed.y) + 6.0,
      f64::from(bed.z) + 0.5,
    );
    die(s);
    let lying = dropped(s);
    assert!(lying.iter().all(|st| !st.issued), "nothing issued drops");
    assert_eq!(
      lying.iter().map(|st| u32::from(st.count)).sum::<u32>(),
      5,
      "the coal lies where he fell"
    );
    assert_eq!(s.player.inventory.destroy_issued(), 0, "none was kept");
    // He wakes in the hall, underground, in a loaded chunk.
    s.respawn();
    assert!(!s.pending_respawn, "the chunks were loaded");
    assert!(!s.player.dead);
    let feet = BlockPos::containing(s.player.body.pos);
    assert!(s.is_full(feet.chunk()), "the chunk is loaded");
    assert!(h.site.underground_box().contains(feet), "underground");
    assert!(feet.y < h.site.g - 8, "the hall lies below the surface");
    let place_here = StrongholdWatch::place_of(&h.plan, feet)
      .expect("he wakes inside the plan");
    assert_eq!(place_here.part, PlanPart::Staging);
    assert_eq!(place_here.level, h.level, "in the hall of his level");
    // The kits are due again and the chest holds a full kit.
    assert!(s.chat.iter().any(|l| l == KITS_RENEWED_MESSAGE));
    assert!(s.level.strongholds.chest_kit_due(h.site.index, place, 0));
    assert!(s.level.strongholds.chest_kit_due(h.site.index, place, 1));
    open(s, a);
    assert_eq!(held(s, a), want, "a fresh, full kit waits");
    // Walking away and coming back does not refill what he took.
    assert_eq!(take_all(s, a), want.len());
    open(s, a);
    assert!(held(s, a).is_empty());
    open(s, b);
    assert_eq!(held(s, b), want, "the other chest gives its own");
  }

  #[test]
  fn r535_a_respawn_at_a_bed_outside_every_stronghold_renews_nothing() {
    let mut h = hall("elsewhere");
    let far = BlockPos::new(h.site.axis.0 + 4000, 64, h.site.axis.1);
    assert!(!h.session.renew_kits_at_bed(far));
    assert!(h.session.chat.iter().all(|l| l != KITS_RENEWED_MESSAGE));
  }

  #[test]
  fn r535_a_bed_inside_the_stronghold_renews_every_place_of_it() {
    let mut h = hall("renews");
    let index = h.site.index;
    for place in 0..7 {
      h.session.level.strongholds.take_kit(index, place);
    }
    assert!(h.session.renew_kits_at_bed(h.bed));
    for place in 0..7 {
      assert!(h.session.level.strongholds.kit_due(index, place));
    }
  }

  #[test]
  fn r535_the_return_from_the_end_renews_the_kits_of_the_bed() {
    let mut h = hall("end");
    let index = h.site.index;
    h.session.level.strongholds.take_kit(index, 2);
    h.session.player.respawn =
      Some(haiku_player::RespawnPoint::bed(h.bed, 0.0));
    // The trip out of the End lands at the bed (R539).
    ensure_ring(&mut h.session, h.bed.chunk(), 2);
    h.session.arrival = Some(crate::arrival::Arrival {
      target: h.bed,
      axis: haiku_core::Axis::X,
      candidates: Vec::new(),
      landing: crate::arrival::Landing::Spawn,
    });
    h.session.finish_arrival().expect("the landing");
    assert!(h.session.arrival.is_none(), "the trip is over");
    assert!(h.session.level.strongholds.kit_due(index, 2));
  }

  #[test]
  fn r535_every_place_has_a_kit_and_its_own_screen() {
    for place in 0..7 {
      assert!(!kit(kit_of_place(place), Content::get()).is_empty());
    }
    let menu = Menu::provisions(BlockPos::new(0, 0, 0));
    assert_eq!(menu.kind, MenuKind::Provisions);
  }
}
