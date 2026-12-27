//! Fog: distance fog blended into every surface (Spec 13.1.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, BiomeDef, BlockKind, FluidKind};
use haiku_core::{BlockPos, Rgb, Vec3};
use haiku_world::World;

use crate::camera::Camera;
use crate::framebuffer::Framebuffer;
use crate::renderer::{half_tangents, pixel_ray, view_basis};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The fraction of the render distance where the render-distance ramp
/// starts, 0.9; it reaches full fog at the render distance (architecture
/// section 8, inferred start, APPROX).
pub(crate) const RENDER_RAMP_START: f64 = 0.9;

/// The lava fog start in blocks from the eye, negative 8 (L6037).
const LAVA_FOG_START: f64 = -8.0;

/// The lava fog end in blocks from the eye, 5 (L6037).
const LAVA_FOG_END: f64 = 5.0;

/// The powder snow fog end in blocks from the eye, 2 (L6037).
const POWDER_SNOW_FOG_END: f64 = 2.0;

/// The underwater fog end in blocks, 16 (architecture section 8, APPROX:
/// the spec scales it by the biome and the time submerged, without
/// numbers).
const WATER_FOG_END: f64 = 16.0;

/// The fraction of the underwater fog distance kept in swamps, 0.85
/// (L6036).
const SWAMP_WATER_SCALE: f64 = 0.85;

/// The lava fog colour, a heavy orange-brown (L6037; own palette, R21).
const LAVA_FOG_HEX: u32 = 0x8C_4A_1E;

/// The powder snow fog colour, a pale blue-grey (L6037; own palette,
/// R21).
const POWDER_SNOW_FOG_HEX: u32 = 0xB4_C4_D4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The fog of one frame: a colour and an optional environmental ramp.
///
/// The final fog amount per pixel is the larger of the environmental
/// ramp (straight-line distance from the eye, used underwater, in lava,
/// and in powder snow) and the render-distance ramp (the larger of the
/// horizontal and vertical distance, so it forms a cylinder) (L6034).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fog {
  /// The colour fog blends toward.
  colour: Rgb,
  /// The start and end of the environmental ramp in blocks, if any.
  environment: Option<(f64, f64)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Fog {
  /// The colour the fog blends toward.
  pub(crate) fn colour(&self) -> Rgb {
    self.colour
  }

  /// The start and end in blocks of the environmental ramp, if any.
  pub(crate) fn environment(&self) -> Option<(f64, f64)> {
    self.environment
  }

  /// The fog for a camera at `eye` in `world`, in `biome`.
  ///
  /// `overworld` is the day and night fog colour of the open sky, used
  /// when the eye is in no fluid or powder snow (L6026).
  ///
  /// The place of the camera decides, from which the ramps are measured
  /// (L6034, architecture section 8). In third person that is not the
  /// eye of the player, and `Body::in_lava` and `Body::in_powder_snow`
  /// are true as soon as the feet touch one, so no flag of the body is
  /// read here (R572).
  pub fn for_view(
    world: &World,
    eye: Vec3,
    biome: &BiomeDef,
    overworld: Rgb,
  ) -> Fog {
    let cell = BlockPos::containing(eye);
    let held = world
      .fluid(cell)
      .filter(|f| f64::from(cell.y) + f64::from(f.height()) > eye.y)
      .map(|f| f.kind);
    let in_powder_snow = world.block(cell).is_some_and(|state| {
      world.content().blocks.kind_of(state) == BlockKind::PowderSnow
    });
    if held == Some(FluidKind::Lava) {
      return Fog {
        colour: Rgb::from_hex(LAVA_FOG_HEX),
        environment: Some((LAVA_FOG_START, LAVA_FOG_END)),
      };
    }
    if held == Some(FluidKind::Water) {
      let scale = water_scale(biome.biome);
      return Fog {
        colour: biome.water_fog_color,
        environment: Some((0.0, WATER_FOG_END * scale)),
      };
    }
    if in_powder_snow {
      return Fog {
        colour: Rgb::from_hex(POWDER_SNOW_FOG_HEX),
        environment: Some((0.0, POWDER_SNOW_FOG_END)),
      };
    }
    Fog {
      colour: overworld,
      environment: None,
    }
  }

  /// The fog with the dimension's own environmental ramp `ramp` where
  /// no fluid or powder snow sets one: the Nether's 10 to 96 blocks
  /// (Spec 13.1.5 (L6035), R249).
  pub(crate) fn with_dimension_ramp(self, ramp: Option<(f64, f64)>) -> Fog {
    Fog {
      environment: self.environment.or(ramp),
      ..self
    }
  }

  /// Blends every drawn pixel of `fb` toward the fog colour.
  ///
  /// Pixels with no depth, the open sky, are left alone. The render
  /// distance ramp starts at 0.9 of `render_blocks` and ends at it.
  ///
  /// # Panics
  ///
  /// When `render_blocks` is not a positive finite number.
  pub fn apply(
    &self,
    fb: &mut Framebuffer,
    cam: &Camera,
    render_blocks: f64,
  ) {
    assert!(
      render_blocks.is_finite() && render_blocks > 0.0,
      "fog needs a positive render distance, got {render_blocks}"
    );
    let basis = view_basis(cam);
    let tangents = half_tangents(cam, fb.width, fb.height);
    let eye = cam.eye;
    let ramp_start = RENDER_RAMP_START * render_blocks;
    let width = fb.width as usize;
    let height = fb.height as usize;
    for py in 0..height {
      for px in 0..width {
        let idx = py * width + px;
        let depth = f64::from(fb.depth[idx]);
        if depth <= 0.0 {
          continue;
        }
        let nx = (px as f64 + 0.5) / width as f64 * 2.0 - 1.0;
        let ny = 1.0 - (py as f64 + 0.5) / height as f64 * 2.0;
        let unit = pixel_ray(basis, tangents, nx, ny);
        let z = 1.0 / depth;
        let p = eye + unit * z;
        let dist = z * unit.length();
        let horizontal = (p.x - eye.x).hypot(p.z - eye.z);
        let vertical = (p.y - eye.y).abs();
        let cylinder = horizontal.max(vertical);
        let by_distance = ramp(cylinder, ramp_start, render_blocks);
        let by_env = match self.environment {
          Some((start, end)) => ramp(dist, start, end),
          None => 0.0,
        };
        let amount = by_distance.max(by_env);
        if amount <= 0.0 {
          continue;
        }
        let current = Rgb::from_hex(fb.color[idx] & 0x00FF_FFFF);
        let mixed = current.lerp(self.colour, amount as f32);
        fb.color[idx] = mixed.to_u32();
      }
    }
  }
}

/// The linear ramp from 0 at `start` to 1 at `end`, clamped.
fn ramp(value: f64, start: f64, end: f64) -> f64 {
  ((value - start) / (end - start)).clamp(0.0, 1.0)
}

/// The water fog distance scale of `biome` (Spec 13.1.5, R7).
///
/// Stage A: the variants that fold to Swamp (Jungle, Sparse and Bamboo
/// Jungle, Mangrove Swamp) keep the Swamp scale of their fold.
fn water_scale(biome: Biome) -> f64 {
  match biome {
    Biome::Swamp
    | Biome::Jungle
    | Biome::SparseJungle
    | Biome::BambooJungle
    | Biome::MangroveSwamp => SWAMP_WATER_SCALE,
    _ => 1.0,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::Content;
  use haiku_core::{ChunkPos, DimensionHeights, Rng};
  use haiku_player::{GameMode, Player};
  use haiku_world::{Chunk, SetBlockFlags};

  /// The environmental ramp for a player standing at (8.5, 70, 8.5) in a
  /// column of `block`, `deep` cells deep from the feet up.
  fn ramp_in(block: BlockKind, deep: i32) -> Option<(f64, f64)> {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let at = ChunkPos::new(0, 0);
    world.insert_chunk(Chunk::new(at, DimensionHeights::OVERWORLD));
    let state = content.blocks.default_state(block);
    for y in 70..70 + deep {
      world
        .set_block(BlockPos::new(8, y, 8), state, SetBlockFlags::RAW)
        .expect("the cell is loaded");
    }
    let feet = Vec3::new(8.5, 70.0, 8.5);
    let mut player = Player::new(feet, GameMode::Survival, content);
    player.body.update_fluids(&world);
    assert_eq!(player.body.in_lava, block == BlockKind::Lava);
    let in_snow = player.body.in_powder_snow;
    assert_eq!(in_snow, block == BlockKind::PowderSnow);
    let sky = Rgb::from_hex(0xC0_D8_FF);
    let biome = content.biome(Biome::Plains);
    Fog::for_view(&world, player.eye_pos(), biome, sky).environment()
  }

  #[test]
  fn r572_lava_and_powder_snow_fog_start_at_the_eye_and_not_the_feet() {
    // The eye is 1.62 blocks up, in the second cell.
    assert_eq!(ramp_in(BlockKind::Lava, 1), None);
    assert_eq!(ramp_in(BlockKind::PowderSnow, 1), None);
    let lava = Some((LAVA_FOG_START, LAVA_FOG_END));
    assert_eq!(ramp_in(BlockKind::Lava, 2), lava);
    let snow = Some((0.0, POWDER_SNOW_FOG_END));
    assert_eq!(ramp_in(BlockKind::PowderSnow, 2), snow);
  }

  #[test]
  fn ramp_is_zero_before_start_and_one_after_end() {
    assert_eq!(ramp(1.0, 2.0, 4.0), 0.0);
    assert_eq!(ramp(3.0, 2.0, 4.0), 0.5);
    assert_eq!(ramp(9.0, 2.0, 4.0), 1.0);
  }

  #[test]
  fn lava_ramp_starts_below_the_eye() {
    assert!(ramp(0.0, LAVA_FOG_START, LAVA_FOG_END) > 0.0);
    assert_eq!(ramp(LAVA_FOG_END, LAVA_FOG_START, LAVA_FOG_END), 1.0);
  }

  #[test]
  fn stage_a_swamp_fold_variants_keep_the_swamp_water_scale() {
    for biome in [
      Biome::Jungle,
      Biome::SparseJungle,
      Biome::BambooJungle,
      Biome::MangroveSwamp,
    ] {
      assert_eq!(water_scale(biome), SWAMP_WATER_SCALE, "{biome:?}");
    }
    assert_eq!(water_scale(Biome::Plains), 1.0);
  }
}
