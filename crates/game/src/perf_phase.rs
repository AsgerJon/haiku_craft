//! Phase: the timed parts of a session tick and of a frame (stages 10a
//! and 10b, the steps of the world's drawing of lag stage 17, the steps
//! of the chunk work of lag stage 24, and those of a change of dimension,
//! R720).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of phases, which sizes the per-phase arrays.
pub const PHASE_COUNT: usize = Phase::ALL.len();

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One timed part of a session tick or of a frame (stages 10a and 10b).
///
/// `Input` through `TravelOpen` are parts of one session tick, and `Other`
/// is the time of the tick that no top-level part covers. `MobTicks` to
/// `VillagerRoutes` are parts of `EntityTick`, `ChunkPoll` to `ChunkUnload`
/// are steps inside `ChunkLoad` (lag stage 24), `TravelClose` to
/// `TravelOpen` are steps inside `Travel` (R720), and the render phases are
/// parts of `FrameRender`. `RenderUpload` to `RenderHand` are steps inside
/// `RenderWorld` (lag stage 17). `TickTotal` is the whole tick, and
/// `FrameTotal` the whole frame body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
  /// Building the player's input for the tick.
  Input,
  /// The player's own tick.
  PlayerTick,
  /// The block ticks of the ticking chunks.
  BlockTicks,
  /// Furnaces, brewing stands, containers, and hoppers.
  BlockEntities,
  /// The tick of every entity (mobs, items, projectiles).
  EntityTick,
  /// The steps of the mobs, inside `EntityTick`.
  MobTicks,
  /// The steps of the item drops and experience orbs, inside `EntityTick`.
  ItemTicks,
  /// The removal checks of the frozen and distant mobs, inside
  /// `EntityTick`.
  EntitySweep,
  /// The breeding of animals, inside `EntityTick`.
  Breeding,
  /// The searches of the villagers for a way, inside `EntityTick` (R577).
  VillagerRoutes,
  /// Routing the events of the entity tick and its explosions.
  EntityRoute,
  /// Natural mob spawning.
  Spawner,
  /// Loading, decorating, finishing, and unloading chunks.
  ChunkLoad,
  /// Taking the chunks that the workers finished, new terrain and decoded
  /// saved chunks, and inserting them, inside `ChunkLoad` (lag stage 24;
  /// R584).
  ChunkPoll,
  /// Decorating chunks, inside `ChunkLoad` (lag stage 24): lending regions
  /// to the workers and putting them back, and decorating the chunks that
  /// the main thread does itself (R584). The work of the workers is not in
  /// it.
  ChunkDecorate,
  /// Finishing chunks: their loot, first light, and animals, inside
  /// `ChunkLoad` (lag stage 24).
  ChunkFinish,
  /// Reading the bytes of the missing chunks from the save and asking the
  /// workers to decode them or to make new terrain, inside `ChunkLoad` (lag
  /// stage 24; R584).
  ChunkRead,
  /// Unloading the chunks that are too far into the save queue, inside
  /// `ChunkLoad` (lag stage 24).
  ChunkUnload,
  /// The main thread's share of the saves: the copies of an autosave and
  /// what it hands to the save thread, whose own time is not in the log
  /// (R585). A save behind the pause menu is recorded for each frame,
  /// with its waits for the save thread, which end with the frame's limit.
  Save,
  /// Pressure plates and tripwires.
  Redstone,
  /// A change of dimension: `Session::switch_dimension`, whoever calls it
  /// (R720). It is in no other phase, also when it happens as chunks load.
  /// What the save thread and the thread that sweeps do is not in it.
  Travel,
  /// Ending what belongs to the old dimension, inside `Travel`: the regions
  /// that the workers still have, and the last of the light (R720).
  TravelClose,
  /// Taking all land out of the old world, inside `Travel` (R720).
  TravelLand,
  /// Handing that land to the save thread with the level and the player,
  /// inside `Travel` (R720).
  TravelWrite,
  /// Opening the new dimension, inside `Travel`: world, generator, workers,
  /// ships and the story of the End (R720).
  TravelOpen,
  /// The rest of the tick: clock, weather, light, portals, and events.
  Other,
  /// The whole tick, its input included.
  TickTotal,
  /// The drawing of one frame: the world, the HUD, and the menus.
  FrameRender,
  /// The world's drawing, inside `FrameRender`: the sky, terrain, and
  /// player, without the entities and the mesh build.
  RenderWorld,
  /// The main thread's share of the chunk meshes, inside `FrameRender`.
  MeshBuild,
  /// The entity models and the shown hitboxes, inside `FrameRender`.
  RenderEntities,
  /// The HUD and the GUI painting, inside `FrameRender`.
  RenderHud,
  /// Turning the frame's batches into vertex bytes and writing them to
  /// the GPU queue, inside `RenderWorld` (lag stage 17).
  RenderUpload,
  /// Recording the render pass and submitting it, inside `RenderWorld`
  /// (lag stage 17).
  RenderSubmit,
  /// Waiting for the GPU and copying the colour back to the CPU, inside
  /// `RenderWorld` (lag stage 17).
  RenderReadback,
  /// The first-person hand, drawn and laid over the frame, inside
  /// `RenderWorld` (lag stage 17).
  RenderHand,
  /// Scaling the frame into the window and presenting it, inside
  /// `FrameRender` (lag stage 17).
  Present,
  /// The whole frame body, the ticks included.
  FrameTotal,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Phase {
  /// Every phase, in declaration order.
  pub const ALL: [Phase; 38] = [
    Phase::Input,
    Phase::PlayerTick,
    Phase::BlockTicks,
    Phase::BlockEntities,
    Phase::EntityTick,
    Phase::MobTicks,
    Phase::ItemTicks,
    Phase::EntitySweep,
    Phase::Breeding,
    Phase::VillagerRoutes,
    Phase::EntityRoute,
    Phase::Spawner,
    Phase::ChunkLoad,
    Phase::ChunkPoll,
    Phase::ChunkDecorate,
    Phase::ChunkFinish,
    Phase::ChunkRead,
    Phase::ChunkUnload,
    Phase::Save,
    Phase::Redstone,
    Phase::Travel,
    Phase::TravelClose,
    Phase::TravelLand,
    Phase::TravelWrite,
    Phase::TravelOpen,
    Phase::Other,
    Phase::TickTotal,
    Phase::FrameRender,
    Phase::RenderWorld,
    Phase::MeshBuild,
    Phase::RenderEntities,
    Phase::RenderHud,
    Phase::RenderUpload,
    Phase::RenderSubmit,
    Phase::RenderReadback,
    Phase::RenderHand,
    Phase::Present,
    Phase::FrameTotal,
  ];

  /// The name that the lag log writes for this phase.
  pub fn name(self) -> &'static str {
    match self {
      Phase::Input => "Input",
      Phase::PlayerTick => "PlayerTick",
      Phase::BlockTicks => "BlockTicks",
      Phase::BlockEntities => "BlockEntities",
      Phase::EntityTick => "EntityTick",
      Phase::MobTicks => "MobTicks",
      Phase::ItemTicks => "ItemTicks",
      Phase::EntitySweep => "EntitySweep",
      Phase::Breeding => "Breeding",
      Phase::VillagerRoutes => "VillagerRoutes",
      Phase::EntityRoute => "EntityRoute",
      Phase::Spawner => "Spawner",
      Phase::ChunkLoad => "ChunkLoad",
      Phase::ChunkPoll => "ChunkPoll",
      Phase::ChunkDecorate => "ChunkDecorate",
      Phase::ChunkFinish => "ChunkFinish",
      Phase::ChunkRead => "ChunkRead",
      Phase::ChunkUnload => "ChunkUnload",
      Phase::Save => "Save",
      Phase::Redstone => "Redstone",
      Phase::Travel => "Travel",
      Phase::TravelClose => "TravelClose",
      Phase::TravelLand => "TravelLand",
      Phase::TravelWrite => "TravelWrite",
      Phase::TravelOpen => "TravelOpen",
      Phase::Other => "Other",
      Phase::TickTotal => "TickTotal",
      Phase::FrameRender => "FrameRender",
      Phase::RenderWorld => "RenderWorld",
      Phase::MeshBuild => "MeshBuild",
      Phase::RenderEntities => "RenderEntities",
      Phase::RenderHud => "RenderHud",
      Phase::RenderUpload => "RenderUpload",
      Phase::RenderSubmit => "RenderSubmit",
      Phase::RenderReadback => "RenderReadback",
      Phase::RenderHand => "RenderHand",
      Phase::Present => "Present",
      Phase::FrameTotal => "FrameTotal",
    }
  }

  /// The position of this phase in `ALL`, which indexes the arrays.
  pub fn index(self) -> usize {
    self as usize
  }

  /// Whether this phase is part of a session tick, `Other` and the
  /// phases inside `EntityTick`, `ChunkLoad` and `Travel` included.
  pub fn is_tick(self) -> bool {
    !matches!(
      self,
      Phase::TickTotal
        | Phase::FrameRender
        | Phase::RenderWorld
        | Phase::MeshBuild
        | Phase::RenderEntities
        | Phase::RenderHud
        | Phase::RenderUpload
        | Phase::RenderSubmit
        | Phase::RenderReadback
        | Phase::RenderHand
        | Phase::Present
        | Phase::FrameTotal
    )
  }

  /// Whether this phase lies inside a larger phase, so that its time is
  /// also part of that phase: the entity parts of `EntityTick`, the chunk
  /// steps of `ChunkLoad`, the steps of `Travel`, the render parts of
  /// `FrameRender`, and the steps of `RenderWorld`. A nested tick phase is
  /// not counted in `Other`.
  pub fn is_nested(self) -> bool {
    matches!(
      self,
      Phase::MobTicks
        | Phase::ItemTicks
        | Phase::EntitySweep
        | Phase::Breeding
        | Phase::VillagerRoutes
        | Phase::ChunkPoll
        | Phase::ChunkDecorate
        | Phase::ChunkFinish
        | Phase::ChunkRead
        | Phase::ChunkUnload
        | Phase::TravelClose
        | Phase::TravelLand
        | Phase::TravelWrite
        | Phase::TravelOpen
        | Phase::RenderWorld
        | Phase::MeshBuild
        | Phase::RenderEntities
        | Phase::RenderHud
        | Phase::RenderUpload
        | Phase::RenderSubmit
        | Phase::RenderReadback
        | Phase::RenderHand
        | Phase::Present
    )
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashSet;

  #[test]
  fn all_lists_every_phase_in_index_order() {
    for (i, phase) in Phase::ALL.iter().enumerate() {
      assert_eq!(phase.index(), i, "{}", phase.name());
    }
    assert_eq!(PHASE_COUNT, 38);
  }

  #[test]
  fn only_the_total_and_render_phases_are_outside_the_tick() {
    let outside: Vec<Phase> = Phase::ALL
      .iter()
      .copied()
      .filter(|p| !p.is_tick())
      .collect();
    assert_eq!(
      outside,
      vec![
        Phase::TickTotal,
        Phase::FrameRender,
        Phase::RenderWorld,
        Phase::MeshBuild,
        Phase::RenderEntities,
        Phase::RenderHud,
        Phase::RenderUpload,
        Phase::RenderSubmit,
        Phase::RenderReadback,
        Phase::RenderHand,
        Phase::Present,
        Phase::FrameTotal,
      ]
    );
  }

  #[test]
  fn the_entity_and_render_parts_are_nested() {
    let nested: Vec<Phase> = Phase::ALL
      .iter()
      .copied()
      .filter(|p| p.is_nested())
      .collect();
    assert_eq!(nested.len(), 23);
    assert!(Phase::VillagerRoutes.is_nested());
    assert!(Phase::RenderReadback.is_nested());
    assert!(Phase::Present.is_nested());
    assert!(!Phase::EntityTick.is_nested());
    assert!(!Phase::Other.is_nested());
    assert!(Phase::MobTicks.is_nested());
    assert!(Phase::RenderHud.is_nested());
    assert!(!Phase::ChunkLoad.is_nested());
  }

  #[test]
  fn the_five_chunk_steps_are_tick_phases_nested_in_chunk_load() {
    let steps: Vec<Phase> = Phase::ALL
      .iter()
      .copied()
      .filter(|p| p.name().starts_with("Chunk") && p.is_nested())
      .collect();
    assert_eq!(
      steps,
      vec![
        Phase::ChunkPoll,
        Phase::ChunkDecorate,
        Phase::ChunkFinish,
        Phase::ChunkRead,
        Phase::ChunkUnload,
      ]
    );
    for (i, step) in steps.iter().enumerate() {
      assert!(step.is_tick(), "{}", step.name());
      assert_eq!(
        step.index(),
        Phase::ChunkLoad.index() + 1 + i,
        "{} follows ChunkLoad",
        step.name()
      );
    }
    assert!(Phase::ChunkLoad.is_tick());
  }

  #[test]
  fn r720_the_steps_of_a_change_of_dimension_are_nested_in_it() {
    let steps: Vec<Phase> = Phase::ALL
      .iter()
      .copied()
      .filter(|p| p.name().starts_with("Travel") && p.is_nested())
      .collect();
    let want = [
      Phase::TravelClose,
      Phase::TravelLand,
      Phase::TravelWrite,
      Phase::TravelOpen,
    ];
    assert_eq!(steps, want);
    assert!(steps.iter().all(|step| step.is_tick()));
    assert!(Phase::Travel.is_tick() && !Phase::Travel.is_nested());
  }

  #[test]
  fn every_variant_is_listed_once_with_a_unique_name() {
    let every = [
      Phase::Input,
      Phase::PlayerTick,
      Phase::BlockTicks,
      Phase::BlockEntities,
      Phase::EntityTick,
      Phase::MobTicks,
      Phase::ItemTicks,
      Phase::EntitySweep,
      Phase::Breeding,
      Phase::VillagerRoutes,
      Phase::EntityRoute,
      Phase::Spawner,
      Phase::ChunkLoad,
      Phase::ChunkPoll,
      Phase::ChunkDecorate,
      Phase::ChunkFinish,
      Phase::ChunkRead,
      Phase::ChunkUnload,
      Phase::Save,
      Phase::Redstone,
      Phase::Travel,
      Phase::TravelClose,
      Phase::TravelLand,
      Phase::TravelWrite,
      Phase::TravelOpen,
      Phase::Other,
      Phase::TickTotal,
      Phase::FrameRender,
      Phase::RenderWorld,
      Phase::MeshBuild,
      Phase::RenderEntities,
      Phase::RenderHud,
      Phase::RenderUpload,
      Phase::RenderSubmit,
      Phase::RenderReadback,
      Phase::RenderHand,
      Phase::Present,
      Phase::FrameTotal,
    ];
    assert_eq!(every.len(), PHASE_COUNT);
    for phase in every {
      assert!(Phase::ALL.contains(&phase), "{}", phase.name());
    }
    let names: HashSet<&str> = Phase::ALL.iter().map(|p| p.name()).collect();
    assert_eq!(names.len(), PHASE_COUNT, "the names are unique");
  }
}
