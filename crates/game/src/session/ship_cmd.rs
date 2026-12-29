//! The command `ship`: the tool that tests and the owner use to reach a
//! great End ship, to bring a changed plan to her and to read what she does
//! (docs/end_ship_design.md, 9; R600).
//!
//! A ship is meant to be found at her pier and boarded on foot. This
//! command is the short way aboard.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockStateId;
use haiku_core::{
  in_docks, BlockPos, ChunkPos, Direction, DimensionId, Drift,
};
use haiku_gen::{GreatShip, ShipPlan};
use haiku_world::{ChestLoot, ChunkStatus, SetBlockFlags};

use super::travel::block_feet;
use super::Session;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::dream_op::DreamOp;
use crate::ship_op::ShipOp;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The reply to `ship` in a dimension that has no great End ship.
const NOT_THE_END: &str = "There is no End ship outside the End";

/// The reply to `ship` when no ship is near: the search covers 6 groups of
/// 960 blocks to each side.
const NONE_NEAR: &str = "There is no great End ship within 5760 blocks";

/// The reply to `ship rebuild` when none of her chunks is loaded.
const NOT_LOADED: &str =
  "No part of the ship is loaded: go aboard first, with ship board";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// `ship <op>`: boards, rebuilds or describes the great End ship that is
  /// nearest to the player (R600), wakes her or puts her on her way, brings
  /// home the one that is away (R605), or takes him to the house where a
  /// voyage ends (R604), which stands in the dream now (R618). A site where
  /// a player has built has no ship, so only the status tells of it.
  ///
  /// # Errors
  ///
  /// `Failed` outside the End but for `house`, when no ship is near, when no
  /// chunk of the ship to rebuild is loaded, and as `wake_ship`,
  /// `sail_ship`, `send_home` and `visit_house`.
  pub(crate) fn ship_command(
    &mut self,
    op: ShipOp,
  ) -> Result<CommandOutput, CommandError> {
    if op == ShipOp::House {
      // R618: the way into the dream begins anywhere.
      return self.visit_house();
    }
    let ship = match op {
      ShipOp::Status => self.great_ship_but(&[])?,
      _ => self.nearest_great_ship()?,
    };
    match op {
      ShipOp::Board => Ok(self.board_ship(&ship)),
      ShipOp::Rebuild => self.rebuild_ship(&ship),
      ShipOp::Status => Ok(self.ship_status(&ship)),
      ShipOp::Wake => self.wake_ship(&ship),
      ShipOp::Sail(ticks) => self.sail_ship(&ship, ticks),
      ShipOp::Home => self.send_home(),
      ShipOp::House => self.visit_house(),
    }
  }

  /// The great End ship that the player is aboard, or else the one whose
  /// mooring lies nearest to the place where he is in the land, of those
  /// whose sites are not refused.
  fn nearest_great_ship(&self) -> Result<GreatShip, CommandError> {
    self.great_ship_but(&self.refused_sites())
  }

  /// The great End ship that the player is aboard, or else the one whose
  /// mooring lies nearest to the place where he is in the land, of those
  /// that `skip` does not name.
  fn great_ship_but(
    &self,
    skip: &[ChunkPos],
  ) -> Result<GreatShip, CommandError> {
    if self.dimension != DimensionId::End {
      return Err(CommandError::Failed(NOT_THE_END.to_owned()));
    }
    // No two ships share a chunk, so a chunk of the docks names the ship
    // under him, also where the mooring of another one is nearer, and
    // wherever she has sailed.
    let own = self.player.body.pos;
    if in_docks(own) {
      let pier = BlockPos::containing(own + Drift::MOORED.now).chunk();
      let aboard = self.generator.great_ships_near(pier, 0);
      if let Some(ship) = aboard.first() {
        return Ok(*ship);
      }
    }
    let at = BlockPos::containing(self.place());
    self
      .generator
      .great_ship_nearest(at.x, at.z, skip)
      .ok_or_else(|| CommandError::Failed(NONE_NEAR.to_owned()))
  }

  /// Whether the player is in a chunk of the docks that is not decorated
  /// yet, or not loaded. The decoration writes the deck, and a bare chunk
  /// holds nobody, so he is not ticked until then (R600). One who is dead
  /// is, so that his death is told, as in `awaits_house` (R604).
  pub(super) fn awaits_deck(&self) -> bool {
    self.dimension == DimensionId::End
      && !self.player.dead
      && in_docks(self.player.body.pos)
      && self
        .world
        .chunk(self.player_chunk())
        .is_none_or(|c| c.status == ChunkStatus::Terrain)
  }

  /// `ship board`: sets the player down on the deck of `ship`, behind the
  /// gate, looking in to starboard. Until the deck is written he waits
  /// there (`awaits_deck`).
  fn board_ship(&mut self, ship: &GreatShip) -> CommandOutput {
    let deck = ship.dock_cell(ShipPlan::DECK_START);
    // A sleeper leaves his bed first, as at a teleport (R572).
    self.player.wake_up(&mut self.world);
    self.place_player(block_feet(deck));
    // He is not ticked while he waits, so the wind of a glide would play on
    // at its last level, as at the start of a trip (R564).
    self.hush();
    self.face(yaw_to(ship.heading().rotate_cw()));
    let at = ship.mooring();
    CommandOutput::line(format!(
      "You stand on the deck of the End ship that is moored at {} {} {}",
      at.x, at.y, at.z
    ))
  }

  /// `ship house`: the picture goes black, and the player wakes in the bed
  /// of the house, as after the sleep aboard (R604). That house is the one
  /// of the dream, so it does what `dream` does (docs/aether_design.md, 9.5;
  /// R618). A ship that he sails on lies at the quay then.
  ///
  /// # Errors
  ///
  /// `Failed` while a trip waits, and for a dead player.
  fn visit_house(&mut self) -> Result<CommandOutput, CommandError> {
    self.dream_command(DreamOp::Enter)
  }

  /// `ship rebuild`: writes the plan of `ship`, as she is asleep, into those
  /// of her chunks that are loaded and decorated, and fills the containers
  /// that have no contents. A block that only an older plan had, in a cell
  /// of her box that this one leaves empty, goes too (R630).
  ///
  /// A container with contents keeps them, also when it was emptied. What
  /// was built aboard in a cell of the plan is lost, and spills what it
  /// held. The blocks are written without the work of their neighbours, as
  /// the decoration does.
  ///
  /// A ship of the plan before R632 loses her iron doors to the wing gates,
  /// which wake in the next tick when she is awake. Gates that stand already
  /// are left as they are.
  ///
  /// # Errors
  ///
  /// `Failed` when no such chunk is loaded.
  ///
  /// # Panics
  ///
  /// When a loaded cell refuses its block, which the heights of the ships
  /// rule out.
  fn rebuild_ship(
    &mut self,
    ship: &GreatShip,
  ) -> Result<CommandOutput, CommandError> {
    // R584: her chunks that a terrain worker has are written too.
    self.recall_land();
    let all: Vec<ChunkPos> = ship.chunks().positions().collect();
    // A chunk that is not decorated yet gets the plan when it is.
    let ready: Vec<ChunkPos> = all
      .iter()
      .copied()
      .filter(|&pos| {
        let chunk = self.world.chunk(pos);
        chunk.is_some_and(|c| c.status != ChunkStatus::Terrain)
      })
      .collect();
    if ready.is_empty() {
      return Err(CommandError::Failed(NOT_LOADED.to_owned()));
    }
    let c = self.world.content();
    let mut changed = 0;
    let mut stocks = Vec::new();
    for &chunk in &ready {
      let empty = ship.cells_beside(chunk).into_iter();
      let empty = empty.map(|at| (at, BlockStateId::AIR, None));
      for (at, state, stock) in
        ship.cells_in(chunk, c).into_iter().chain(empty)
      {
        if self.keeps_gate(at, state) {
          continue;
        }
        let old = self
          .world
          .set_block(at, state, SetBlockFlags::LIGHT)
          .unwrap_or_else(|e| panic!("a loaded cell {at:?} refused: {e:?}"));
        changed += u32::from(old != state);
        stocks.extend(stock.map(|stock| (at, stock)));
      }
      self.mark_changed(chunk);
    }
    // What stood in a changed cell loses its contents now and not in the
    // next tick, or they would pass for those of the ship's own chest.
    let ticking = self.ticking_chunks();
    for event in self.world.drain_events() {
      self.route_world_event(event, &ticking);
    }
    let mut filled = 0;
    for (at, stock) in stocks {
      if self.block_entities.get(at).is_none() {
        self.fill_at(at, ChestLoot::Ship(stock));
        filled += 1;
      }
    }
    Ok(CommandOutput::line(format!(
      "Wrote {changed} cells of the End ship anew and filled {filled} \
containers, in {} of her {} chunks",
      ready.len(),
      all.len()
    )))
  }

  /// `ship status`: who `ship` is, where she lies, what she does, and what
  /// became of the look through her site (R605).
  fn ship_status(&self, ship: &GreatShip) -> CommandOutput {
    let (id, at) = (ship.id(), ship.mooring());
    let here = self.place();
    let across = (f64::from(at.x) + 0.5 - here.x)
      .hypot(f64::from(at.z) + 0.5 - here.z);
    let heading = format!("{:?}", ship.heading()).to_lowercase();
    let end = &self.level.end;
    let stage = match end.voyage.filter(|voyage| voyage.ship == id) {
      None => "moored".to_owned(),
      Some(voyage) => {
        let name = format!("{:?}", voyage.stage).to_lowercase();
        format!("{name}, tick {}", voyage.ticks())
      }
    };
    let site = match end.site(id) {
      None => "not looked through yet",
      Some(true) => "open",
      Some(false) => "refused: a player has built there",
    };
    CommandOutput {
      lines: vec![
        format!(
          "The nearest End ship has the id {} {} and is moored at \
{} {} {}, {across:.0} blocks away",
          id.x, id.z, at.x, at.y, at.z
        ),
        format!("She heads {heading}. Stage: {stage}"),
        format!("Her site is {site}"),
      ],
    }
  }
}

/// The yaw, in degrees, of one who looks toward `side`: a look of yaw `a` is
/// along (-sin `a`, cos `a`) (architecture 4.4).
pub(super) fn yaw_to(side: Direction) -> f32 {
  let (dx, _, dz) = side.offset();
  f64::from(-dx).atan2(f64::from(dz)).to_degrees() as f32
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;

  use std::sync::Arc;

  use haiku_content::{BlockKind, Content, ItemKind, RockKind};
  use haiku_core::Vec3;
  use haiku_gen::Generator;
  use haiku_items::BlockEntity;
  use haiku_world::ShipStock;

  use super::super::fill_chest;
  use super::super::stronghold_fixture::{
    go, open, run, run_until, scratch, stand,
  };
  use super::*;
  use crate::command::Command;

  /// Runs the command line in `session`.
  fn command(
    session: &mut Session,
    line: &str,
  ) -> Result<CommandOutput, CommandError> {
    Command::parse(line, Content::get())
      .unwrap_or_else(|e| panic!("{line}: {e}"))
      .execute(session)
  }

  /// A session in the End, and the great ship nearest to the player.
  fn in_the_end(dir: &Path) -> (Session, GreatShip) {
    let mut session = open(dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let ship = session.nearest_great_ship().expect("a ship within reach");
    (session, ship)
  }

  /// The contents that `stock` puts into the container in the cell `plan`
  /// of `ship`.
  fn full(
    session: &Session,
    ship: &GreatShip,
    (stock, plan): (ShipStock, [i32; 3]),
  ) -> (BlockPos, BlockEntity) {
    let at = ship.dock_cell(plan);
    let (seed, c) = (session.world.seed, session.world.content());
    let chest = fill_chest(ChestLoot::Ship(stock), seed, at, c);
    (at, BlockEntity::Chest(chest))
  }

  /// Checks that every cell of `ship` in a decorated chunk is that of the
  /// plan, that the other cells of her box are empty, and that nothing but a
  /// chest, a barrel or a lectern aboard has contents.
  fn is_whole(session: &Session, ship: &GreatShip) {
    let c = session.world.content();
    let mut cells = 0;
    for pos in ship.chunks().positions() {
      let chunk = session.world.chunk(pos);
      if chunk.is_none_or(|c| c.status == ChunkStatus::Terrain) {
        continue;
      }
      for (at, state, _) in ship.cells_in(pos, c) {
        assert_eq!(session.world.block(at), Some(state), "at {at:?}");
        cells += 1;
      }
      for at in ship.cells_beside(pos) {
        let none = Some(BlockStateId::AIR);
        assert_eq!(session.world.block(at), none, "beside her at {at:?}");
      }
    }
    assert!(cells > 10_000, "only {cells} cells of her are loaded");
    for at in session.block_entities.positions() {
      if ship.hull().contains(at) {
        let state = session.world.block(at).expect("loaded with it");
        let kind = c.blocks.kind_of(state);
        let holds = matches!(
          kind,
          BlockKind::Chest | BlockKind::Barrel | BlockKind::Lectern
        );
        assert!(holds, "{kind:?} at {at:?} has contents");
      }
    }
  }

  #[test]
  fn r600_a_yaw_looks_to_its_side() {
    for side in Direction::HORIZONTAL {
      assert_eq!(Direction::from_yaw(yaw_to(side)), side);
    }
  }

  #[test]
  fn r600_ship_board_stands_on_the_deck_and_looks_in() {
    let dir = scratch("ship_board");
    let (mut session, ship) = in_the_end(&dir);
    // The wind of a glide that the command ends.
    session.wind = 0.5;
    command(&mut session, "ship board").expect("the command runs");
    assert_eq!(session.wind, 0.0);
    let deck = ship.dock_cell(ShipPlan::DECK_START);
    let feet = block_feet(deck);
    assert_eq!(session.player.body.pos, feet);
    let (yaw, _) = session.take_facing().expect("the game takes the look");
    assert_eq!(session.player.body.yaw, yaw);
    let look = Direction::from_yaw(yaw);
    assert_eq!(look, ship.heading().rotate_cw(), "to starboard");
    // Behind him is the gate, and the ship lies before him.
    let (dx, _, dz) = look.offset();
    let [x, y, _] = ShipPlan::DECK_START;
    let gate = deck.add(-4 * dx, 0, -4 * dz);
    assert_eq!(ship.plan_cell(gate), Some(ShipPlan::GATE));
    let inward = deck.add(20 * dx, 0, 20 * dz);
    assert_eq!(ship.plan_cell(inward), Some([x, y, 24]));
    // From the docks the command finds the ship that he is aboard.
    assert_eq!(session.nearest_great_ship(), Ok(ship));
    // His chunk comes before its neighbours, so it has no deck yet: he
    // waits, and nothing pulls at him.
    let bare = session.generator.generate_terrain(deck.chunk());
    session.world.insert_terrain(bare);
    run(&mut session, 1);
    assert_eq!(session.player.body.pos, feet);
    assert_eq!(session.player.body.velocity, Vec3::ZERO);
    // Nobody holds him until the deck is there, and he has not fallen.
    run_until(&mut session, "the deck", None, |s| s.spawn_ready());
    let y = session.player.body.pos.y;
    assert!((y - feet.y).abs() < 1e-6, "he fell to {y}");
    assert!(!session.awaits_deck());
    // Once the land round him is there he stands on it and does not sink.
    go(&mut session, feet);
    run(&mut session, 5);
    let body = &session.player.body;
    assert!(body.on_ground, "he stands");
    assert!((body.pos.y - feet.y).abs() < 1e-6, "at {}", body.pos.y);
    is_whole(&session, &ship);
    session.close().expect("closes");
  }

  #[test]
  fn r600_aboard_a_ship_the_command_means_her_and_no_nearer_mooring() {
    let dir = scratch("ship_aboard");
    let (mut session, _) = in_the_end(&dir);
    // In this world the stern of the ship of the group (0, -1) lies 60
    // blocks from the mooring of the next one and 84 from her own.
    let c = Content::get();
    let end = Generator::for_dimension(DimensionId::End, 132, c);
    let ship = end.great_ship(ChunkPos::new(0, -1)).expect("a ship");
    session.generator = Arc::new(end);
    let stern = ship.dock_cell([0, 21, 32]);
    stand(&mut session, block_feet(stern));
    let at = BlockPos::containing(session.place());
    assert_eq!(at, ship.land_cell([0, 21, 32]));
    let other = session
      .generator
      .great_ship_nearest(at.x, at.z, &[])
      .expect("a ship within reach");
    assert_ne!(other, ship, "the mooring of another ship is nearer");
    assert_eq!(session.nearest_great_ship(), Ok(ship));
    // In the land at the same place the nearest mooring counts.
    stand(&mut session, block_feet(at));
    assert_eq!(session.nearest_great_ship(), Ok(other));
    session.close().expect("closes");
  }

  #[test]
  fn r600_ship_rebuild_mends_her_and_fills_no_chest_twice() {
    let dir = scratch("ship_rebuild");
    let (mut session, ship) = in_the_end(&dir);
    let refused = command(&mut session, "ship rebuild");
    assert_eq!(refused, Err(CommandError::Failed(NOT_LOADED.to_owned())));
    command(&mut session, "ship board").expect("the command runs");
    let feet = session.player.body.pos;
    go(&mut session, feet);
    // Two barrels near the gate have their stocks since the decoration.
    let galley = (ShipStock::GalleyCarrot, [37, 15, 28]);
    let stores = (ShipStock::Stores, [47, 15, 12]);
    let (carrots, first) = full(&session, &ship, galley);
    let (candles, second) = full(&session, &ship, stores);
    assert_eq!(session.block_entities.get(carrots), Some(&first));
    assert_eq!(session.block_entities.get(candles), Some(&second));
    // He empties one, somebody breaks the other, and a plank is gone.
    let Some(BlockEntity::Chest(barrel)) =
      session.block_entities.get_mut(carrots)
    else {
      panic!("the barrel has contents");
    };
    barrel.take_all();
    let plank = ship.dock_cell([39, 20, 8]);
    let was = session.world.block(plank).expect("loaded");
    assert_ne!(was, BlockStateId::AIR, "a cell of the deck");
    for at in [plank, candles] {
      session
        .world
        .set_block(at, BlockStateId::AIR, SetBlockFlags::DEFAULT)
        .expect("loaded");
    }
    run(&mut session, 1);
    assert_eq!(session.block_entities.get(candles), None, "it spilled");
    command(&mut session, "ship rebuild").expect("the command runs");
    assert_eq!(session.world.block(plank), Some(was), "the plank is back");
    is_whole(&session, &ship);
    let Some(BlockEntity::Chest(barrel)) =
      session.block_entities.get(carrots)
    else {
      panic!("the emptied barrel keeps its slots");
    };
    let bare = (0..barrel.len()).all(|i| barrel.slot(i).is_none());
    assert!(bare, "it is not filled twice");
    assert_eq!(session.block_entities.get(candles), Some(&second), "anew");
    // Nothing is left to do.
    let again = command(&mut session, "ship rebuild").expect("runs").lines;
    let nothing = "Wrote 0 cells of the End ship anew and filled 0 ";
    assert!(again[0].starts_with(nothing), "{again:?}");
    session.close().expect("closes");
  }

  #[test]
  fn r630_ship_rebuild_takes_away_what_only_an_older_plan_had() {
    let dir = scratch("ship_older");
    let (mut session, ship) = in_the_end(&dir);
    command(&mut session, "ship board").expect("the command runs");
    let feet = session.player.body.pos;
    go(&mut session, feet);
    // Of the plan before R630: the bulkhead between the stores and the hall,
    // the light rod at the foot of the stair, and a rib outside the hull,
    // in a cell that this plan does not write.
    let older = [
      ([52, 15, 8], BlockKind::Rock(RockKind::PurpurBlock)),
      ([63, 15, 12], BlockKind::EndRod),
      ([52, 15, 0], BlockKind::Rock(RockKind::PurpurPillar)),
    ];
    let none = Some(BlockStateId::AIR);
    for (cell, kind) in older {
      let at = ship.dock_cell(cell);
      assert_eq!(session.world.block(at), none, "{cell:?}");
      let state = session.world.content().blocks.default_state(kind);
      session
        .world
        .set_block(at, state, SetBlockFlags::LIGHT)
        .expect("loaded");
    }
    command(&mut session, "ship rebuild").expect("the command runs");
    for (cell, _) in older {
      let now = session.world.block(ship.dock_cell(cell));
      assert_eq!(now, none, "{cell:?}");
    }
    is_whole(&session, &ship);
    session.close().expect("closes");
  }

  #[test]
  fn r600_the_chests_of_the_loom_hold_fruit_and_worn_wings() {
    let dir = scratch("ship_loom");
    let (mut session, ship) = in_the_end(&dir);
    let [x, y, z] = ShipPlan::LOOM;
    go(&mut session, block_feet(ship.dock_cell([x + 1, y, z])));
    for stock in [
      (ShipStock::Fruit, [x, y, z + 2]),
      (ShipStock::WornWings, [x, y, z - 2]),
      (ShipStock::Chart, [104, 21, 9]),
    ] {
      let (at, want) = full(&session, &ship, stock);
      assert_eq!(session.block_entities.get(at), Some(&want), "{stock:?}");
    }
    // No Elytra that lies aboard here is a whole one.
    let c = session.world.content();
    let mut worn = 0;
    for at in session.block_entities.positions() {
      // Another ship may be in range, with five of her own.
      if !ship.hull().contains(at) {
        continue;
      }
      let Some(BlockEntity::Chest(chest)) = session.block_entities.get(at)
      else {
        continue;
      };
      let stacks = (0..chest.len()).filter_map(|i| chest.slot(i));
      for wings in stacks.filter(|s| s.def(c).kind == ItemKind::Elytra) {
        assert!((420..432).contains(&wings.damage), "{}", wings.damage);
        worn += 1;
      }
    }
    assert_eq!(worn, 5);
    session.close().expect("closes");
  }

  #[test]
  fn r600_ship_status_names_her_id_her_pier_her_heading_and_her_stage() {
    let dir = scratch("ship_status");
    let (mut session, ship) = in_the_end(&dir);
    let lines = command(&mut session, "ship status").expect("runs").lines;
    let (id, m) = (ship.id(), ship.mooring());
    let who = format!("the id {} {} ", id.x, id.z);
    assert!(lines[0].contains(&who), "{lines:?}");
    let place = format!("moored at {} {} {},", m.x, m.y, m.z);
    assert!(lines[0].contains(&place), "{lines:?}");
    let sides = ["north", "east", "south", "west"];
    let at = Direction::HORIZONTAL
      .iter()
      .position(|&d| d == ship.heading())
      .expect("she heads to a side");
    let what = format!("She heads {}. Stage: moored", sides[at]);
    assert_eq!(lines[1], what);
    assert_eq!(lines[2], "Her site is not looked through yet");
    session.level.end.sites.push((id, false));
    let lines = command(&mut session, "ship status").expect("runs").lines;
    assert_eq!(lines[2], "Her site is refused: a player has built there");
    // The other commands mean the next ship, whose site is free.
    let next = session.nearest_great_ship().expect("a ship within reach");
    assert_ne!(next.id(), id);
    session.level.end.sites.clear();
    session.close().expect("closes");
  }

  #[test]
  fn r600_the_ship_command_is_refused_outside_the_end() {
    let dir = scratch("ship_overworld");
    let mut session = open(&dir);
    for line in ["ship board", "ship rebuild", "ship status", "ship wake"] {
      let got = command(&mut session, line);
      let want = Err(CommandError::Failed(NOT_THE_END.to_owned()));
      assert_eq!(got, want, "{line}");
    }
    session.close().expect("closes");
  }
}
