//! Tests of see-through blocks in the picture: the side from which a face is
//! seen (R683), and the order in which the faces are blended (R684). They
//! draw one section on the processor's way, whose rules the shader shares.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, BlockKind, BlockStateId, Content, DyeColor};
use haiku_core::Direction;

use super::*;
use crate::glass_art::GLASS_EDGE;
use crate::lod::Lod;
use crate::mesh_builder::MeshBuilder;
use crate::section_snapshot::SIDE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The cell in the middle of the test section.
const HERE: [i32; 3] = [8, 8, 8];

/// The side of the frames, in pixels. It is odd, so that one pixel looks
/// straight ahead.
const PIXELS: u32 = 65;

/// The colour of the empty frames.
const WHITE_PIXEL: u32 = 0x00_FF_FF_FF;

/// White under one veil of black that is half clear.
const ONE_VEIL: u32 = 0x00_80_80_80;

/// Each way, and the yaw and the pitch of a look along it.
const LOOKS: [(Direction, (f32, f32)); 6] = [
  (Direction::Down, (0.0, 90.0)),
  (Direction::Up, (0.0, -90.0)),
  (Direction::North, (180.0, 0.0)),
  (Direction::South, (0.0, 0.0)),
  (Direction::West, (90.0, 0.0)),
  (Direction::East, (270.0, 0.0)),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Stained glass of the colour `colour`.
fn stained(colour: DyeColor) -> BlockKind {
  BlockKind::StainedGlass(colour)
}

/// The mesh of a section with nothing in it but `cells`, at the level `lod`.
fn mesh_with(
  atlas: &TextureAtlas,
  cells: &[([i32; 3], BlockKind)],
  lod: Lod,
) -> SectionMesh {
  let content = Content::get();
  let count = SIDE * SIDE * SIDE;
  let mut states = vec![BlockStateId::AIR; count];
  for &(cell, kind) in cells {
    let [x, y, z] = cell.map(|c| c as usize + 1);
    let state = content.blocks.default_state(kind);
    states[(y * SIDE + z) * SIDE + x] = state;
  }
  let snapshot = SectionSnapshot::from_parts(
    SectionPos { x: 0, y: 0, z: 0 },
    1,
    states,
    vec![0; count],
    vec![15; count],
    vec![Biome::Plains; SIDE * SIDE],
  );
  MeshBuilder::new(content, atlas, &snapshot, true).build_lod(lod)
}

/// What an eye at `eye` with the yaw and the pitch `look` sees of `mesh`
/// before white, when `tint` gives the colour and the alpha of each face.
/// The cutout layer, which has the clear glass, is blended here too, so that
/// a pixel tells how many faces were drawn at it.
fn picture(
  mesh: &SectionMesh,
  eye: Vec3,
  look: (f32, f32),
  tint: impl Fn(&Vertex) -> (Rgb, f32),
) -> Vec<u32> {
  let cam = Camera {
    eye,
    yaw: look.0,
    pitch: look.1,
    roll: 0.0,
    fov_y_degrees: 70.0,
    near: 0.05,
    far: 256.0,
  };
  let rast = Rasterizer::new(&cam, PIXELS, PIXELS);
  let mut frame = Framebuffer::new(PIXELS, PIXELS);
  frame.clear(Rgb::from_hex(WHITE_PIXEL));
  for layer in [RenderLayer::Cutout, RenderLayer::Translucent] {
    let shade = |v: &Vertex| Some(tint(v));
    draw_layer(&mut frame, &rast, mesh, layer, Vec3::ZERO, true, shade);
  }
  frame.color
}

/// A veil of black that is half clear, whatever the face.
fn veil(_: &Vertex) -> (Rgb, f32) {
  (BLACK, 0.5)
}

/// The pixel in the middle of `picture`.
fn middle(picture: &[u32]) -> u32 {
  picture[picture.len() / 2]
}

/// The step along `way`, in blocks.
fn step_of(way: Direction) -> Vec3 {
  let (dx, dy, dz) = way.offset();
  Vec3::new(f64::from(dx), f64::from(dy), f64::from(dz))
}

/// The cell `steps` cells from `HERE` toward `way`.
fn cell_toward(way: Direction, steps: i32) -> [i32; 3] {
  let (dx, dy, dz) = way.offset();
  let step = [dx, dy, dz];
  [0, 1, 2].map(|k: usize| HERE[k] + steps * step[k])
}

/// Looks along each of the six ways at `near` and, `gap` cells behind it,
/// `HERE`, at `far`, both half clear: `near` in red and the rest in blue.
/// Panics unless red lies over blue in the middle of the frame.
fn assert_red_over_blue(
  atlas: &TextureAtlas,
  near: BlockKind,
  far: BlockKind,
  gap: i32,
) {
  let block = Content::get().blocks.id(near);
  let first = atlas.glass(block).expect("a kind of glass").index();
  let tint = |v: &Vertex| {
    let is_near = (first..=first + GLASS_EDGE).contains(&(v.tile as usize));
    let colour = if is_near { 0xFF_00_00 } else { 0x00_00_FF };
    (Rgb::from_hex(colour), 0.5)
  };
  for (ahead, look) in LOOKS {
    let back = ahead.opposite();
    let cells = [(cell_toward(back, gap), near), (HERE, far)];
    let mesh = mesh_with(atlas, &cells, Lod::Near);
    // A little beside the middle of the faces, where their halves meet.
    let eye =
      Vec3::new(8.57, 8.61, 8.53) + step_of(back) * (f64::from(gap) + 3.0);
    let seen = Rgb::from_hex(middle(&picture(&mesh, eye, look, tint)));
    let what = format!("{near:?} before {far:?} toward {ahead:?}: {seen:?}");
    // Half of the light of red comes from the last veil.
    assert!(seen.r > 140 && seen.r > seen.b, "{what}");
    assert!(seen.b > seen.g, "the other one shows through: {what}");
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r683_a_floor_of_glass_is_one_veil_to_all_four_sides() {
  // The owner's case: one layer of stained glass seen from above. Toward the
  // south and the east the underside was blended over the top.
  let atlas = TextureAtlas::build(Content::get());
  let mut cells = Vec::new();
  for x in 4..13 {
    for z in 4..13 {
      cells.push(([x, 8, z], stained(DyeColor::Purple)));
    }
  }
  let mesh = mesh_with(&atlas, &cells, Lod::Near);
  // Over the middle of the floor, which is the middle of a block.
  let eye = Vec3::new(8.5, 11.7, 8.5);
  let seen = [0.0, 90.0, 180.0, 270.0]
    .map(|yaw| picture(&mesh, eye, (yaw, 41.3), veil));
  let all = seen[0].len();
  for (side, picture) in seen.iter().enumerate() {
    let glass = picture.iter().filter(|&&p| p == ONE_VEIL).count();
    let bare = picture.iter().filter(|&&p| p == WHITE_PIXEL).count();
    assert!(glass > all / 3, "side {side}: {glass} pixels of glass");
    // A pixel on the edge of two faces may take both.
    assert!(glass + bare + 8 >= all, "side {side}: the glass is uneven");
    let other = picture.iter().zip(&seen[0]).filter(|(a, b)| a != b);
    assert!(other.count() * 50 <= all, "side {side} is another picture");
  }
}

#[test]
fn r683_an_eye_in_a_block_of_glass_sees_no_side_of_it() {
  let atlas = TextureAtlas::build(Content::get());
  let inside = Vec3::new(8.3, 8.4, 8.6);
  for kind in [
    BlockKind::Glass,
    BlockKind::TintedGlass,
    BlockKind::Ice,
    stained(DyeColor::Lime),
  ] {
    let mesh = mesh_with(&atlas, &[(HERE, kind)], Lod::Near);
    assert_eq!(mesh.triangle_count(), 12, "{kind:?} has its six sides");
    for (ahead, look) in LOOKS {
      let seen = picture(&mesh, inside, look, veil);
      let blank = seen.iter().all(|&p| p == WHITE_PIXEL);
      assert!(blank, "{kind:?} toward {ahead:?} from the inside");
      let back = step_of(ahead) * -3.0;
      let seen = picture(&mesh, inside + back, look, veil);
      assert_eq!(middle(&seen), ONE_VEIL, "{kind:?} toward {ahead:?}");
    }
  }
}

#[test]
fn r683_far_glass_has_one_side_too() {
  // One group of blocks at each coarse level, about `HERE`.
  let atlas = TextureAtlas::build(Content::get());
  let mut cells = Vec::new();
  for x in 8..12 {
    for y in 8..12 {
      for z in 8..12 {
        cells.push(([x, y, z], stained(DyeColor::Cyan)));
      }
    }
  }
  for lod in [Lod::Mid, Lod::Far] {
    let mesh = mesh_with(&atlas, &cells, lod);
    let within = Vec3::new(9.3, 9.4, 9.6);
    for (ahead, look) in LOOKS {
      let seen = picture(&mesh, within, look, veil);
      assert_eq!(middle(&seen), WHITE_PIXEL, "{lod:?} toward {ahead:?}");
      let outside = within + step_of(ahead) * -7.0;
      let seen = picture(&mesh, outside, look, veil);
      assert_eq!(middle(&seen), ONE_VEIL, "{lod:?} toward {ahead:?}");
    }
  }
}

#[test]
fn r683_water_and_portals_keep_both_sides() {
  let atlas = TextureAtlas::build(Content::get());
  for kind in [BlockKind::Water, BlockKind::NetherPortal] {
    let mesh = mesh_with(&atlas, &[(HERE, kind)], Lod::Near);
    assert!(mesh.triangle_count() > 0, "{kind:?} is drawn");
    for layer in [RenderLayer::Cutout, RenderLayer::Translucent] {
      let faces = mesh.layer(layer);
      assert!(faces.iter().all(|v| v.looks.is_none()), "{kind:?}");
    }
  }
}

#[test]
fn r684_red_glass_before_blue_is_red_over_blue_from_all_six_sides() {
  let atlas = TextureAtlas::build(Content::get());
  let (red, blue) = (stained(DyeColor::Red), stained(DyeColor::Blue));
  // Side by side, with a cell between them, and with several.
  for gap in [1, 2, 4] {
    assert_red_over_blue(&atlas, red, blue, gap);
    assert_red_over_blue(&atlas, blue, red, gap);
  }
}

#[test]
fn r684_a_window_lies_over_the_water_behind_it() {
  let atlas = TextureAtlas::build(Content::get());
  let window = stained(DyeColor::White);
  for gap in [1, 3] {
    assert_red_over_blue(&atlas, window, BlockKind::Water, gap);
  }
}
