//! The boats of a session beyond rowing (Spec 8.10.4; R568): a use on a
//! boat, and the screen of the chest of a boat.
//!
//! The 27 slots belong to the boat. The screen holds a working copy
//! (`Menu::boat_chest`), which `sync_boat_chest` writes back to the boat
//! after every click and once a tick, so that a save or a break of the
//! boat never finds the boat more than one click behind.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{EntityId, Vec3};
use haiku_items::Menu;
use haiku_player::GameMode;

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the boat may be from the player while the screen of its chest
/// stays open, in blocks. APPROX: the spec gives no such distance; this
/// is a drifting boat's leash (own, R568).
const CHEST_REACH: f64 = 8.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// A use on the entity `id` when it is a boat (R554, R568). A player on
  /// foot boards it. A player who holds Sneak in this tick (`sneak`) does
  /// not board: the use opens the chest of a boat with a chest, or puts
  /// the creature in the back seat of a plain boat out, whether the use
  /// is on the boat or on that creature. Returns whether a boat took the
  /// use.
  ///
  /// APPROX: the spec gives the chest its 27 slots and the boat its two
  /// riders, and names no way to open the one or to get a creature out;
  /// the sneaking use is our own for both.
  pub(super) fn use_boat(&mut self, id: EntityId, sneak: bool) -> bool {
    if !sneak {
      return self.entities.board(id, &mut self.player);
    }
    let on_foot = self.player.vehicle.is_none()
      && self.player.game_mode != GameMode::Spectator;
    if !on_foot {
      return false;
    }
    // A sneaking use on the creature in a boat counts for its boat.
    if let Some(boat) = self.entities.boat_of(id) {
      return self.entities.put_out(boat, &self.world);
    }
    self.open_boat_chest(id) || self.entities.put_out(id, &self.world)
  }

  /// A use of the player who sits in a boat with a chest and looks at
  /// that boat, from `eye` along `look`: it opens the chest (R568,
  /// APPROX as `use_boat`). The ray of a use passes through the boat the
  /// player sits in (R554), so this looks for it apart. Returns whether
  /// the boat took the use.
  pub(super) fn use_own_boat(&mut self, eye: Vec3, look: Vec3) -> bool {
    let Some(id) = self.player.vehicle else {
      return false;
    };
    let to = eye + look * self.player.entity_reach();
    let Some(hit) = self.entities.raycast(eye, to) else {
      return false;
    };
    if hit.id != id || self.block_nearer(eye, look, hit.distance) {
      return false;
    }
    self.open_boat_chest(id)
  }

  /// Opens the screen of the chest of the boat `id` with a copy of its
  /// slots, unless a screen is open already. Returns whether `id` is a
  /// boat with a chest, so that its use is taken either way (R568).
  fn open_boat_chest(&mut self, id: EntityId) -> bool {
    let Some(chest) = self.entities.boat_chest(id) else {
      return false;
    };
    let copy = chest.clone();
    let open = self.player.menu.is_none()
      && self.player.game_mode != GameMode::Spectator;
    if open {
      self.player.menu = Some(Menu::boat_chest(id, copy));
    }
    true
  }

  /// Writes the slots of the open screen of a boat's chest back to the
  /// boat (R568). When the boat is gone, or farther than `CHEST_REACH`
  /// from the player, the screen closes instead: what the cursor holds
  /// goes back to the inventory, and the copy of the slots is dropped,
  /// since the boat has spilled or kept its own. Does nothing while no
  /// such screen is open.
  pub(crate) fn sync_boat_chest(&mut self) {
    let view = self.player.menu.as_ref().and_then(Menu::boat_chest_view);
    let Some((id, chest)) = view else {
      return;
    };
    let copy = chest.clone();
    let from = self.player.body.pos;
    let near = self
      .entities
      .get(id)
      .is_some_and(|boat| (boat.body.pos - from).length() <= CHEST_REACH);
    if near && self.entities.set_boat_chest(id, copy) {
      return;
    }
    let Some(mut menu) = self.player.menu.take() else {
      return;
    };
    let c = self.world.content();
    let rest = menu.close(&mut self.player.inventory, c);
    // R564: not the seat of a rider, which lies in the ground on land.
    let at = self.player.saved_feet();
    self.entities.drop_stacks(at, rest, &mut self.rng);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::rc::Rc;

  use haiku_audio::Audio;
  use haiku_content::{Content, ItemKind, MobKind, WoodType};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, DimensionId, Rng};
  use haiku_items::{ClickAction, ItemStack, PlayerInventory, SlotRef};
  use haiku_mobs::{MobTickContext, SpawnReason};
  use haiku_player::PlayerEvent;
  use haiku_save::{LevelData, SaveLayout, StrongholdRecord, WorldSave};
  use haiku_world::{
    Chunk, ChunkStatus, Clock, Difficulty, GameRules, Weather,
  };

  /// Where the boats of these tests are set: two blocks ahead of the
  /// player, in the air over the empty world.
  const BERTH: Vec3 = Vec3::new(0.5, 64.0, 2.5);

  /// A session on a new empty world kept under a folder of `tag`, with
  /// the nine chunks round the origin loaded and the player at the
  /// origin, as the fixture of the readout tests builds it.
  fn session_at_origin(tag: &str) -> Session {
    let dir = std::env::temp_dir()
      .join(format!("haiku_boat_chest_{tag}_{}", std::process::id()));
    if dir.exists() {
      std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let c = Content::get();
    let level = LevelData {
      world_name: "boats".to_owned(),
      seed: 7,
      game_time: 0,
      clock: Clock::new(),
      weather: Weather::new(&mut Rng::new(1)),
      spawn: BlockPos::new(0, 64, 0),
      spawn_angle: 0.0,
      default_game_mode: GameMode::Survival,
      difficulty: Difficulty::Normal,
      difficulty_locked: false,
      commands_allowed: false,
      rules: GameRules::new(),
      last_played_ms: 0,
      created_ms: None,
      version_history: Vec::new(),
      dimension: DimensionId::Overworld,
      portals: Vec::new(),
      strongholds: StrongholdRecord::new(),
      end: haiku_save::EndRecord::default(),
      dream: haiku_save::DreamRecord::default(),
      world_type: haiku_world::WorldType::Normal,
      dragon: haiku_core::DragonRecord::default(),
    };
    let layout = SaveLayout::new(dir.join("saves"), dir.join("backups"));
    let save = WorldSave::create(&layout, "world", &level, c)
      .expect("the world folder is new");
    let audio = Rc::new(Audio::silent());
    let mut session =
      Session::create(save, level, c, 1, audio).expect("session opens");
    for dz in -1..=1 {
      for dx in -1..=1 {
        let mut chunk =
          Chunk::new(ChunkPos::new(dx, dz), DimensionHeights::OVERWORLD);
        chunk.status = ChunkStatus::Decorated;
        session.world.insert_chunk(chunk);
      }
    }
    session.player.body.pos = Vec3::new(0.5, 64.0, 0.5);
    session.player.body.yaw = 0.0;
    session.player.body.pitch = 0.0;
    session
  }

  /// The boat whose chest the open screen of `session` shows, if any.
  fn shown_boat(session: &Session) -> Option<EntityId> {
    let menu = session.player.menu.as_ref()?;
    menu.boat_chest_view().map(|(boat, _)| boat)
  }

  /// How many items of `kind` the player of `session` carries in the
  /// hotbar and the main slots.
  fn carried(session: &Session, kind: ItemKind) -> u32 {
    let c = Content::get();
    (0..PlayerInventory::MAIN.end)
      .filter_map(|slot| session.player.inventory.slot(slot))
      .filter(|stack| stack.def(c).kind == kind)
      .map(|stack| u32::from(stack.count))
      .sum()
  }

  #[test]
  fn r568_a_sneaking_use_opens_the_chest_and_a_plain_use_boards() {
    let mut session = session_at_origin("use");
    let id = session.entities.set_chest_boat(WoodType::Oak, BERTH, 0.0);
    assert!(session.use_boat(id, true), "the boat takes the use");
    assert_eq!(shown_boat(&session), Some(id));
    assert_eq!(session.player.vehicle, None, "a sneaking use boards not");
    session.player.menu = None;
    assert!(session.use_boat(id, false));
    assert_eq!(session.player.vehicle, Some(id));
    assert!(session.player.menu.is_none(), "boarding opens nothing");
    assert!(!session.use_boat(id, true), "not from the seat this way");
    // A plain boat with an empty back seat has nothing for a sneaking use.
    let mut session = session_at_origin("use_plain");
    let plain = session.entities.set_boat(WoodType::Oak, BERTH, 0.0);
    assert!(!session.use_boat(plain, true));
    assert!(session.player.menu.is_none());
  }

  #[test]
  fn r568_a_use_on_the_boat_under_the_rider_opens_its_chest() {
    let mut session = session_at_origin("own");
    let id = session.entities.set_chest_boat(WoodType::Oak, BERTH, 0.0);
    assert!(session.use_boat(id, false), "he boards");
    // Looking ahead, the ray misses the boat he sits in.
    let (eye, look) = (session.player.eye_pos(), session.player.look());
    assert!(!session.use_own_boat(eye, look));
    assert!(session.player.menu.is_none());
    // Looking down, it meets it.
    session.player.body.pitch = 90.0;
    let (eye, look) = (session.player.eye_pos(), session.player.look());
    assert!(session.use_own_boat(eye, look));
    assert_eq!(shown_boat(&session), Some(id));
    // In a plain boat there is no chest to open.
    let mut session = session_at_origin("own_plain");
    let plain = session.entities.set_boat(WoodType::Oak, BERTH, 0.0);
    assert!(session.use_boat(plain, false));
    session.player.body.pitch = 90.0;
    let (eye, look) = (session.player.eye_pos(), session.player.look());
    assert!(!session.use_own_boat(eye, look));
  }

  #[test]
  fn r568_the_screen_writes_its_slots_back_to_the_boat() {
    let mut session = session_at_origin("sync");
    let c = Content::get();
    let id = session.entities.set_chest_boat(WoodType::Oak, BERTH, 0.0);
    assert!(session.use_boat(id, true));
    let slot = SlotRef::Container {
      target: 0,
      index: 4,
    };
    let menu = session.player.menu.as_mut().expect("the screen is open");
    menu.cursor = Some(ItemStack::of(ItemKind::Diamond, 6, c));
    menu.click(
      ClickAction::Primary(slot),
      &mut session.player.inventory,
      &mut session.block_entities,
      c,
      &mut session.rng,
    );
    let chest = session.entities.boat_chest(id).expect("a chest");
    assert!(chest.slot(4).is_none(), "the click is in the screen only");
    session.sync_boat_chest();
    let chest = session.entities.boat_chest(id).expect("a chest");
    assert_eq!(chest.slot(4).map(|stack| stack.count), Some(6));
    assert_eq!(shown_boat(&session), Some(id), "the screen stays open");
  }

  #[test]
  fn r568_the_screen_closes_when_the_boat_is_gone_or_far() {
    let mut session = session_at_origin("close");
    let c = Content::get();
    let id = session.entities.set_chest_boat(WoodType::Oak, BERTH, 0.0);
    assert!(session.use_boat(id, true));
    // The boat goes while a stack is on the cursor: the screen closes,
    // and the stack returns to the player.
    session.entities.remove(id);
    let menu = session.player.menu.as_mut().expect("the screen is open");
    menu.cursor = Some(ItemStack::of(ItemKind::Stick, 3, c));
    session.sync_boat_chest();
    assert!(session.player.menu.is_none(), "no boat, no screen");
    assert_eq!(carried(&session, ItemKind::Stick), 3);
    // A boat that is left behind closes its screen and keeps its chest.
    let id = session.entities.set_chest_boat(WoodType::Birch, BERTH, 0.0);
    assert!(session.use_boat(id, true));
    session.sync_boat_chest();
    assert_eq!(shown_boat(&session), Some(id), "two blocks are near");
    session.player.body.pos = Vec3::new(0.5, 64.0, 20.5);
    session.sync_boat_chest();
    assert!(session.player.menu.is_none(), "eighteen blocks are not");
    assert!(session.entities.boat_chest(id).is_some());
  }

  #[test]
  fn r568_a_sneaking_use_puts_the_creature_of_a_boat_out() {
    let mut session = session_at_origin("out");
    let id = session.entities.set_boat(WoodType::Oak, BERTH, 0.0);
    let pig = session
      .entities
      .summon(
        MobKind::Pig,
        BERTH,
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    // One tick of the entities: the pig touches the boat and is seated.
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world: &mut session.world,
      player: &mut session.player,
      ticking: &ticking,
      live: &ticking,
      rng: &mut session.rng,
    };
    session.entities.tick(&mut ctx);
    assert_eq!(session.entities.passenger_of(id), Some(pig));
    assert!(!session.use_boat(pig, false), "a pig is not boarded");
    assert!(session.use_boat(pig, true), "a use on the pig counts");
    assert_eq!(session.entities.passenger_of(id), None, "it is out");
    assert!(!session.use_boat(id, true), "nothing is left to put out");
    assert_eq!(session.player.vehicle, None);
  }

  #[test]
  fn r568_a_placed_boat_with_a_chest_reaches_the_store() {
    let mut session = session_at_origin("place");
    let event = PlayerEvent::ChestBoatPlaced {
      wood: WoodType::Cherry,
      feet: BERTH,
      yaw: 90.0,
    };
    session.route_player_event(event, &[]);
    let ids = session.entities.ids();
    assert_eq!(ids.len(), 1);
    assert!(session.entities.boat_chest(ids[0]).is_some());
    let boat = session.entities.get(ids[0]).expect("the boat");
    assert_eq!(boat.body.yaw, 90.0, "its bow is where he looked");
    assert_eq!(boat.body.pos, BERTH);
  }
}
