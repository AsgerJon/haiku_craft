//! The item on a pedestal and the ritual of the twelve eyes (design 6.1,
//! 6.3; R537).
//!
//! An item floats over its pedestal and turns slowly with the game time.
//! While a ritual runs, each of the twelve eyes rises, slides toward the
//! keystone and turns faster, a line of light runs from it to the
//! keystone, a small bright core grows over the keystone, and in the last
//! ticks a flash fills it. Everything is geometry of the frame's batches,
//! worked out from the clock the keystone's entity keeps: there is no
//! particle system and nothing is stored between frames.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::ItemKind;
use haiku_core::{BlockPos, Rgb, Vec3};
use haiku_items::{BlockEntity, ItemStack, Pedestal, RITUAL_TICKS};
use haiku_player::ritual_near;

use crate::banner_draw::is_arms_item;
use crate::compass_needle::NeedleView;
use crate::flat_batch::FlatBatch;
use crate::gui_painter::name_hue;
use crate::light_stream::{push_glow_cube, push_stream};
use crate::scene::Scene;
use crate::texture_atlas::TextureAtlas;
use crate::textured_batch::TexturedBatch;
use crate::textured_items::{light_at, push_floating_stack};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The height of a pedestal's top plate above its cell's floor, in blocks
/// (the plate's top is 16 sixteenths, `BlockModel::Pedestal`).
const PLATE_TOP: f64 = 1.0;

/// How far the middle of a floating item stands above the plate, in
/// blocks (R537, APPROX: the design says only "floating above").
pub(crate) const HOVER: f64 = 0.55;

/// How far a floating item bobs up and down, in blocks (R537).
const BOB: f64 = 0.04;

/// Ticks per radian of the bob, as a dropped item bobs (R156).
const BOB_RATE: f64 = 0.1;

/// Radians per tick that a floating item turns: a turn in about 2.5
/// seconds, as slowly as a dropped item (R156, R537).
pub(crate) const SPIN_RATE: f64 = 0.05;

/// The size of an item on a pedestal, as a multiple of a dropped item
/// (R537, APPROX: a little larger, so that it reads from a few blocks).
pub(crate) const ITEM_SIZE: f64 = 1.6;

/// How far an eye rises over its pedestal during the ritual, in blocks
/// (R537, APPROX: the design says "rise").
pub(crate) const RISE: f64 = 1.0;

/// The progress by which the rise is finished (R537).
const RISE_END: f64 = 0.4;

/// The progress at which the eyes start to move toward the keystone
/// (R537).
const SLIDE_START: f64 = 0.3;

/// The extra radians an eye turns by the end of the ritual, on top of the
/// slow turn, growing with the square of the progress (R537, APPROX: a
/// little over two extra turns).
pub(crate) const SPIN_EXTRA: f64 = 14.0;

/// The progress at which the flash begins: the last tenth of the ritual,
/// ten ticks (R537, APPROX: after the ritual ends the keystone's clock is
/// gone and the compass lies there, so the flash cannot come later).
pub(crate) const FLASH_FROM: f64 = 0.9;

/// The side of the flash at the end of the ritual, in blocks (R537).
pub(crate) const FLASH_SIDE: f64 = 1.4;

/// The side of the core over the keystone at the start and at the end
/// of the ritual, in blocks (R537).
const CORE_SIDES: (f64, f64) = (0.12, 0.4);

/// The half width of a line of light, in blocks (R537).
const STREAM_HALF: f64 = 0.02;

/// The side of the plain cube that stands for an item with no sprite, in
/// blocks (R537, own art).
const FALLBACK_SIDE: f64 = 0.3;

/// The colour of a line of light and of the core, as a pale gold
/// (R537, own art).
const STREAM_RGB: Rgb = Rgb::from_hex(0xFF_EE_A8);

/// The colour of the flash, white (R537).
const FLASH_RGB: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The top of the light scale (R537).
const FULL_LIGHT: f32 = 15.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records what the pedestal at `pos` shows (R537): its item floating over
/// it, and for a keystone whose ritual runs, the core and the flash. An
/// eye of a running ritual is placed by the ritual and has its line of
/// light to the keystone. Records nothing for a pedestal with no entity,
/// with no item and no ritual.
///
/// `flat` takes the lines, the core and the flash, which are bright
/// colours, and `textured` takes the items.
pub(crate) fn push_pedestal(
  (textured, flat): (&mut TexturedBatch, &mut FlatBatch),
  scene: &Scene<'_>,
  (atlas, needle): (&TextureAtlas, &NeedleView),
  pos: BlockPos,
) {
  let Some(BlockEntity::Pedestal(pedestal)) = scene.block_entities.get(pos)
  else {
    return;
  };
  let partial = f64::from(scene.partial_tick);
  let time = scene.world.game_time as f64 + partial;
  if pedestal.is_running() {
    push_keystone_light(flat, pos, progress_of(pedestal, partial), time);
    return;
  }
  let Some(item) = pedestal.item() else {
    return;
  };
  let content = scene.world.content();
  let mut centre = hover_centre(pos, time);
  let mut spin = time * SPIN_RATE;
  let above = BlockPos::new(pos.x, pos.y + 1, pos.z);
  let mut light = light_at(scene.world, above);
  // Only an eye is drawn by the ritual, and only while one runs.
  let ritual = if item.def(content).kind == ItemKind::EyeOfEnder {
    ritual_of(scene, pos, partial)
  } else {
    None
  };
  if let Some((keystone, t)) = ritual {
    centre = eye_centre(pos, keystone, t, time);
    spin += SPIN_EXTRA * t * t;
    let up = |level: f32| level + (FULL_LIGHT - level) * t as f32;
    light = (up(light.0), up(light.1));
    let core = core_centre(keystone, t, time);
    push_stream(flat, centre, core, STREAM_HALF, STREAM_RGB);
  }
  let drawn = push_floating_stack(
    textured,
    item,
    (centre, spin, ITEM_SIZE),
    light,
    atlas,
    (content, needle),
  );
  // An item with no block or sprite to show is a plain cube in its
  // colour, as a dropped one is (R156, R537).
  if !drawn {
    let colour = name_hue(item.def(content).name);
    push_glow_cube(flat, centre, FALLBACK_SIDE, colour);
  }
}

/// The banner, or the shield with arms, that lies on the pedestal at `pos`,
/// with its middle, its turn in radians and its size as `push_pedestal` has
/// those of an item; None for any other thing, and while a ritual runs on
/// it. Such a thing is a body of its own and no sprite, so the caller draws
/// it in place of `push_pedestal` (`push_arms_item`, R652).
pub(crate) fn arms_on<'a>(
  scene: &Scene<'a>,
  pos: BlockPos,
) -> Option<(&'a ItemStack, (Vec3, f64, f64))> {
  let Some(BlockEntity::Pedestal(pedestal)) = scene.block_entities.get(pos)
  else {
    return None;
  };
  let item = pedestal.item().filter(|_| !pedestal.is_running())?;
  if !is_arms_item(item, scene.world.content()) {
    return None;
  }
  let time = scene.world.game_time as f64 + f64::from(scene.partial_tick);
  let centre = hover_centre(pos, time);
  Some((item, (centre, time * SPIN_RATE, ITEM_SIZE)))
}

/// The keystone and the progress of the running ritual the pedestal at
/// `pos` belongs to, between 0 and 1 and smooth between ticks, or None
/// when none runs (R533, R537).
fn ritual_of(
  scene: &Scene<'_>,
  pos: BlockPos,
  partial: f64,
) -> Option<(BlockPos, f64)> {
  let keystone = ritual_near(scene.world, scene.block_entities, pos)?;
  match scene.block_entities.get(keystone) {
    Some(BlockEntity::Pedestal(p)) => {
      Some((keystone, progress_of(p, partial)))
    }
    _ => None,
  }
}

/// The progress of the ritual of `keystone` at `partial` of the way to
/// the next tick, from 0 to 1 (R537). The keystone's clock counts the
/// ticks left, so the progress is the ticks gone, plus the partial tick,
/// of the hundred.
fn progress_of(keystone: &Pedestal, partial: f64) -> f64 {
  let total = f64::from(RITUAL_TICKS);
  let gone = total - f64::from(keystone.ritual_left());
  ((gone + partial) / total).clamp(0.0, 1.0)
}

/// Records the core over the keystone and, in the last tenth of the
/// ritual, the flash (R537).
fn push_keystone_light(
  flat: &mut FlatBatch,
  keystone: BlockPos,
  t: f64,
  time: f64,
) {
  let centre = core_centre(keystone, t, time);
  let side = CORE_SIDES.0 + (CORE_SIDES.1 - CORE_SIDES.0) * t;
  push_glow_cube(flat, centre, side, STREAM_RGB);
  let flash = flash_share(t);
  if flash > 0.0 {
    push_glow_cube(flat, centre, FLASH_SIDE * flash, FLASH_RGB);
  }
}

/// How far the flash has grown at ritual progress `t`, from 0 to 1: 0
/// until `FLASH_FROM`, then a straight rise to the end (R537).
pub(crate) fn flash_share(t: f64) -> f64 {
  ((t - FLASH_FROM) / (1.0 - FLASH_FROM)).clamp(0.0, 1.0)
}

/// The middle of an item resting over the pedestal at `pos` at game time
/// `time` in ticks: the middle of the cell, `HOVER` over the plate, with
/// the bob (R537).
pub(crate) fn hover_centre(pos: BlockPos, time: f64) -> Vec3 {
  Vec3::new(
    f64::from(pos.x) + 0.5,
    f64::from(pos.y) + PLATE_TOP + HOVER + BOB * (time * BOB_RATE).sin(),
    f64::from(pos.z) + 0.5,
  )
}

/// A smooth rise from 0 to 1 over `x` in 0 to 1, flat at both ends.
fn smooth(x: f64) -> f64 {
  let x = x.clamp(0.0, 1.0);
  x * x * (3.0 - 2.0 * x)
}

/// How high an eye has risen at ritual progress `t` (R537).
pub(crate) fn lift(t: f64) -> f64 {
  RISE * smooth(t / RISE_END)
}

/// How far an eye has slid toward the keystone at progress `t`, from 0 to
/// 1 (R537).
pub(crate) fn slide(t: f64) -> f64 {
  smooth((t - SLIDE_START) / (1.0 - SLIDE_START))
}

/// The middle of the eye on the pedestal at `pos` at ritual progress `t`
/// from 0 to 1, for the keystone at `keystone`, at game time `time`
/// (R537). At 0 it rests over its pedestal. It rises, then slides over to
/// the core above the keystone and is there at 1.
pub(crate) fn eye_centre(
  pos: BlockPos,
  keystone: BlockPos,
  t: f64,
  time: f64,
) -> Vec3 {
  let from = hover_centre(pos, time);
  let to = hover_centre(keystone, time);
  let plane = from + (to - from) * slide(t);
  // The figure is on the keystone's level, so the two hovers differ only
  // across; the rise lifts over both.
  Vec3::new(plane.x, plane.y + lift(t), plane.z)
}

/// The middle of the core over the keystone at progress `t`: where the
/// eyes are heading and where their lines end (R537).
pub(crate) fn core_centre(keystone: BlockPos, t: f64, time: f64) -> Vec3 {
  let at = hover_centre(keystone, time);
  Vec3::new(at.x, at.y + lift(t), at.z)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, BlockStateId, Content};
  use haiku_core::{ChunkPos, DimensionHeights, DimensionId, Rng};
  use haiku_items::{BlockEntities, ItemStack};
  use haiku_mobs::EntityStore;
  use haiku_player::{GameMode, Player};
  use haiku_world::{Chunk, SetBlockFlags, World};

  use crate::texture_atlas::TILE_SIDE;
  use crate::texture_pack::TexturePack;
  use crate::texture_pack_image::encode_png;

  const KEY: BlockPos = BlockPos::new(8, 70, 8);

  fn content() -> &'static Content {
    Content::get()
  }

  fn view() -> NeedleView {
    NeedleView::new(Vec3::ZERO, 0.0, Some(DimensionId::Overworld), 0.0)
  }

  /// A world holding a keystone at `KEY` and the twelve pedestals of its
  /// figure, with the block entities of all thirteen.
  struct Rig {
    world: World,
    blocks: BlockEntities,
    player: Player,
    entities: EntityStore,
    atlas: TextureAtlas,
  }

  fn put(world: &mut World, at: BlockPos, state: BlockStateId) {
    world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the cell lies in the loaded chunk");
  }

  fn rig() -> Rig {
    let c = content();
    let mut world = World::new(0, Rng::new(1), c);
    let mut blocks = BlockEntities::new();
    let ring = haiku_items::figure_cells(KEY);
    world.insert_chunk(Chunk::new(
      ChunkPos::new(0, 0),
      DimensionHeights::OVERWORLD,
    ));
    let pedestal = c.blocks.default_state(BlockKind::Pedestal);
    let keystone = c.blocks.default_state(BlockKind::KeystonePedestal);
    put(&mut world, KEY, keystone);
    blocks.insert(KEY, BlockEntity::Pedestal(Box::default()));
    for cell in ring {
      put(&mut world, cell, pedestal);
      let mut p = Pedestal::new();
      p.set(ItemStack::of(ItemKind::EyeOfEnder, 1, c));
      blocks.insert(cell, BlockEntity::Pedestal(Box::new(p)));
    }
    Rig {
      world,
      blocks,
      player: Player::new(Vec3::new(1.5, 70.0, 1.5), GameMode::Survival, c),
      entities: EntityStore::new(c),
      atlas: sprite_atlas(),
    }
  }

  /// An atlas whose pack gives the eye and the stick a sprite.
  fn sprite_atlas() -> TextureAtlas {
    let c = content();
    let data = vec![0xFF_u8; (TILE_SIDE * TILE_SIDE * 4) as usize];
    let png = encode_png(TILE_SIDE, TILE_SIDE, png::ColorType::Rgba, &data);
    let files = vec![
      ("ender_eye.png".to_string(), png.clone()),
      ("stick.png".to_string(), png),
    ];
    let pack = TexturePack::from_files(c, Vec::new(), files)
      .expect("the sprites load");
    TextureAtlas::with_pack(c, &pack)
  }

  fn scene<'a>(rig: &'a Rig, partial: f32) -> Scene<'a> {
    Scene {
      world: &rig.world,
      player: &rig.player,
      entities: &rig.entities,
      block_entities: &rig.blocks,
      partial_tick: partial,
      look: None,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: false,
      seconds: 0.0,
      portal: 0.0,
      ships: &[],
      gates: &[],
      tallies: &[],
      eye_drift: haiku_core::Drift::NONE,
      veil: None,
      sight: None,
    }
  }

  fn draw(rig: &Rig, pos: BlockPos, partial: f32) -> (usize, usize) {
    let mut textured = TexturedBatch::new();
    let mut flat = FlatBatch::new();
    let scene = scene(rig, partial);
    push_pedestal(
      (&mut textured, &mut flat),
      &scene,
      (&rig.atlas, &view()),
      pos,
    );
    (textured.triangles().len(), flat.triangles().len())
  }

  fn start_ritual(rig: &mut Rig, left: u16) {
    let Some(BlockEntity::Pedestal(p)) = rig.blocks.get_mut(KEY) else {
      panic!("the keystone has its entity");
    };
    p.start_ritual();
    for _ in 0..(RITUAL_TICKS - left) {
      p.advance_ritual();
    }
  }

  #[test]
  fn r537_an_item_hovers_over_the_middle_of_its_plate() {
    let c = hover_centre(BlockPos::new(4, 70, -3), 0.0);
    assert!((c.x - 4.5).abs() < 1e-12 && (c.z - -2.5).abs() < 1e-12);
    assert!((c.y - (71.0 + HOVER)).abs() < 1e-12);
    // It bobs by no more than the bob.
    for t in 0..200 {
      let y = hover_centre(BlockPos::new(0, 70, 0), f64::from(t)).y;
      assert!((y - (71.0 + HOVER)).abs() <= BOB + 1e-12);
    }
  }

  #[test]
  fn r537_the_eye_rests_at_the_start_and_is_over_the_keystone_at_the_end() {
    let pos = BlockPos::new(98, 70, 99);
    let time = 123.0;
    assert_eq!(eye_centre(pos, KEY, 0.0, time), hover_centre(pos, time));
    let end = eye_centre(pos, KEY, 1.0, time);
    assert_eq!(end, core_centre(KEY, 1.0, time));
    assert!((end.x - 8.5).abs() < 1e-9 && (end.z - 8.5).abs() < 1e-9);
  }

  #[test]
  fn r537_the_eye_rises_with_progress_and_moves_toward_the_keystone() {
    let pos = BlockPos::new(98, 70, 99);
    let time = 0.0;
    let key = hover_centre(KEY, time);
    let mut last_height = f64::MIN;
    let mut last_distance = f64::MAX;
    for k in 0..=20 {
      let t = f64::from(k) / 20.0;
      let c = eye_centre(pos, KEY, t, time);
      assert!(c.y >= last_height - 1e-12, "the eye sank at {t}");
      let across = Vec3::new(c.x - key.x, 0.0, c.z - key.z).length();
      assert!(across <= last_distance + 1e-12, "the eye drew back at {t}");
      last_height = c.y;
      last_distance = across;
    }
    // After the rise the eye stands a full rise above its resting place.
    let c = eye_centre(pos, KEY, RISE_END, time);
    assert!((c.y - (hover_centre(pos, time).y + RISE)).abs() < 1e-9);
    // It has not started across before the slide starts.
    let c = eye_centre(pos, KEY, SLIDE_START, time);
    assert!((c.x - hover_centre(pos, time).x).abs() < 1e-12);
  }

  #[test]
  fn r537_the_flash_comes_in_the_last_tenth_only() {
    assert_eq!(flash_share(0.0), 0.0);
    assert_eq!(flash_share(FLASH_FROM), 0.0);
    assert!((flash_share(0.95) - 0.5).abs() < 1e-9);
    assert!((flash_share(1.0) - 1.0).abs() < 1e-12);
  }

  #[test]
  fn r537_a_compass_on_the_keystone_shows_its_needle() {
    let mut rig = rig();
    let door = BlockPos::new(8, 70, 500);
    let target = haiku_items::CompassTarget {
      door,
      dimension: DimensionId::Overworld,
    };
    let compass = ItemStack::of(ItemKind::EnderCompass, 1, content())
      .with_compass(target, content());
    let Some(BlockEntity::Pedestal(p)) = rig.blocks.get_mut(KEY) else {
      panic!("the keystone has its entity");
    };
    p.set(compass);
    let mut textured = TexturedBatch::new();
    let mut flat = FlatBatch::new();
    let scene = scene(&rig, 0.0);
    // The viewer stands at the origin facing +Z, and the door lies ahead.
    push_pedestal(
      (&mut textured, &mut flat),
      &scene,
      (&rig.atlas, &view()),
      KEY,
    );
    assert!(flat.triangles().is_empty());
    let ahead = rig.atlas.compass_tile(16).index() as u32;
    assert!(!textured.triangles().is_empty());
    assert!(textured.triangles().iter().all(|t| t.tile == ahead));
  }

  #[test]
  fn r537_an_item_with_no_sprite_is_a_plain_cube() {
    let mut rig = rig();
    rig.atlas = TextureAtlas::build(content());
    let cell = haiku_items::figure_cells(KEY)[0];
    assert_eq!(draw(&rig, cell, 0.0), (0, 12));
  }

  #[test]
  fn r537_a_pedestal_without_an_entity_or_an_item_records_nothing() {
    let mut rig = rig();
    // The keystone holds nothing and runs no ritual.
    assert_eq!(draw(&rig, KEY, 0.0), (0, 0));
    // A cell with no entity at all.
    assert_eq!(draw(&rig, BlockPos::new(110, 70, 110), 0.0), (0, 0));
    // An emptied pedestal.
    let cell = haiku_items::figure_cells(KEY)[0];
    let Some(BlockEntity::Pedestal(p)) = rig.blocks.get_mut(cell) else {
      panic!("the pedestal has its entity");
    };
    p.take();
    assert_eq!(draw(&rig, cell, 0.0), (0, 0));
  }

  #[test]
  fn r537_an_item_on_a_pedestal_is_textured_and_a_line_is_not_drawn() {
    let rig = rig();
    let cell = haiku_items::figure_cells(KEY)[0];
    // No ritual runs: only the floating item, no line of light.
    let (textured, flat) = draw(&rig, cell, 0.0);
    assert!(textured > 0, "the eye floats");
    assert_eq!(flat, 0, "no line without a ritual");
  }

  #[test]
  fn r537_a_running_ritual_gives_each_eye_a_line_to_the_keystone() {
    let mut rig = rig();
    // Remove the eyes' own presence on the keystone: the keystone is empty
    // and its clock runs with 40 of the 100 ticks left.
    start_ritual(&mut rig, 40);
    let cell = haiku_items::figure_cells(KEY)[0];
    let (textured, flat) = draw(&rig, cell, 0.0);
    assert!(textured > 0);
    assert_eq!(flat, 12, "one box of twelve triangles per line");
    // The line runs from the eye to the core over the keystone.
    let mut batch = TexturedBatch::new();
    let mut lines = FlatBatch::new();
    let scene = scene(&rig, 0.0);
    push_pedestal(
      (&mut batch, &mut lines),
      &scene,
      (&rig.atlas, &view()),
      cell,
    );
    let t = progress_of(
      match rig.blocks.get(KEY) {
        Some(BlockEntity::Pedestal(p)) => p,
        _ => panic!("the keystone has its entity"),
      },
      0.0,
    );
    assert!((t - 0.6).abs() < 1e-9, "{t}");
    let time = rig.world.game_time as f64;
    let from = eye_centre(cell, KEY, t, time);
    let to = core_centre(KEY, t, time);
    let along = (to - from).normalized();
    let length = (to - from).length();
    let mut low = f64::MAX;
    let mut high = f64::MIN;
    for tri in lines.triangles() {
      for p in tri.corners {
        let s = (p - from).dot(along);
        low = low.min(s);
        high = high.max(s);
      }
    }
    assert!(low.abs() < 1e-9, "the line starts at the eye: {low}");
    assert!((high - length).abs() < 1e-9, "and ends at the core");
  }

  #[test]
  fn r537_the_keystone_shows_a_growing_core_and_a_late_flash() {
    let mut rig = rig();
    start_ritual(&mut rig, 100);
    let early = draw(&rig, KEY, 0.0);
    assert_eq!(early, (0, 12), "the core alone at the start");
    start_ritual_again(&mut rig, 50);
    assert_eq!(draw(&rig, KEY, 0.0), (0, 12), "no flash at half way");
    start_ritual_again(&mut rig, 5);
    assert_eq!(draw(&rig, KEY, 0.0), (0, 24), "core and flash");
  }

  /// Sets the running keystone's clock to `left` ticks.
  fn start_ritual_again(rig: &mut Rig, left: u16) {
    let Some(BlockEntity::Pedestal(p)) = rig.blocks.get_mut(KEY) else {
      panic!("the keystone has its entity");
    };
    p.cancel_ritual();
    p.start_ritual();
    for _ in 0..(RITUAL_TICKS - left) {
      p.advance_ritual();
    }
  }

  #[test]
  fn r537_the_progress_is_smooth_between_ticks_and_ends_at_one() {
    let mut p = Pedestal::new();
    p.start_ritual();
    assert_eq!(progress_of(&p, 0.0), 0.0);
    assert!((progress_of(&p, 0.5) - 0.005).abs() < 1e-12);
    for _ in 0..99 {
      p.advance_ritual();
    }
    assert!((progress_of(&p, 0.0) - 0.99).abs() < 1e-12);
    assert_eq!(progress_of(&p, 1.0), 1.0);
  }

  #[test]
  fn r537_an_item_that_is_not_an_eye_is_not_moved_by_a_ritual() {
    let mut rig = rig();
    start_ritual(&mut rig, 40);
    let cell = haiku_items::figure_cells(KEY)[0];
    let Some(BlockEntity::Pedestal(p)) = rig.blocks.get_mut(cell) else {
      panic!("the pedestal has its entity");
    };
    p.take();
    p.set(ItemStack::of(ItemKind::Stick, 1, content()));
    let (_, flat) = draw(&rig, cell, 0.0);
    assert_eq!(flat, 0, "a stick gets no line of light");
  }
}
