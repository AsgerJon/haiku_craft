//! Fog: distance fog blended into every surface (Spec 13.1.5), and the air
//! and the sky in the water of an evening (R713; docs/sky_design.md, 2.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::iter;

use haiku_content::{Biome, BiomeDef, BlockKind, FluidKind};
use haiku_core::{BlockPos, Rgb, Vec3};
use haiku_player::EffectInstance;
use haiku_world::World;

use crate::camera::Camera;
use crate::cloud_map::smooth_step;
use crate::cloud_veil::mixed;
use crate::framebuffer::Framebuffer;
use crate::renderer::{half_tangents, pixel_ray, view_basis};
use crate::sky_constants::{
  AIR_SHARE, AIR_START, WATER_DRAW, WATER_GREY, WATER_LEAST, WATER_MORE,
  WATER_POWER, WATER_RAIN,
};
use crate::sky_look::{fog_behind, light_mix, sunward, twilight_sky};
use crate::sky_mood::SkyMood;
use crate::sky_tones::SkyTones;
use crate::twilight_colour::TwilightColour;
use crate::twilight_tones::TwilightTones;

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

/// The fog of Blindness, black, as its start and its end in blocks from
/// the eye (suspicious stew document, 5: "Black fog close by"; R596). The
/// end is that of L6037, about 5 blocks (inferred there). APPROX: the start
/// at the eye is our own, so a block at the edge of the reach of 4.5 blocks
/// (L4535) keeps a tenth of its colour.
const BLINDNESS_FOG: (f64, f64) = (0.0, 5.0);

/// Ticks before the end of Blindness in which its fog fades. L6037 has it
/// fade as the effect ends (inferred there) and gives no time. APPROX: one
/// second, our own (R596).
const BLINDNESS_FADE_TICKS: f32 = 20.0;

/// The colour of the fog of Blindness (suspicious stew document, 5; R596).
const BLACK: Rgb = Rgb::from_hex(0x00_00_00);

/// The lava fog colour, a heavy orange-brown (L6037; own palette, R21).
const LAVA_FOG_HEX: u32 = 0x8C_4A_1E;

/// The powder snow fog colour, a pale blue-grey (L6037; own palette,
/// R21).
const POWDER_SNOW_FOG_HEX: u32 = 0xB4_C4_D4;

/// The largest value of a colour channel, 255 (structural, R123).
const CHANNEL_MOST: f64 = 255.0;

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
  /// The colour fog blends toward, that of the horizon when it has a sky.
  colour: Rgb,
  /// The start and end of the environmental ramp in blocks, if any.
  environment: Option<(f64, f64)>,
  /// The sky whose colour the fog takes, behind each place its own, with
  /// the direction of its sun, or None for `colour` everywhere (R617).
  sky: Option<(SkyTones, Vec3)>,
  /// The evening or the showers that the fog lies in, or None by day, at
  /// night, and for a fog with an environmental ramp (`into_mood`, R713).
  hour: Option<SkyMood>,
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

  /// The sky that the land melts into, with the direction of its sun, or
  /// None where the fog has one colour (`into_sky`, R617).
  pub(crate) fn sky(&self) -> Option<(SkyTones, Vec3)> {
    self.sky
  }

  /// The colour that the fog blends a place toward which lies at `offset`
  /// from the eye: that of the sky behind it, in the dream (R617) and in an
  /// evening (R713), or the one colour.
  ///
  /// # Panics
  ///
  /// When the fog has a sky or an evening, and `offset` has no length.
  pub(crate) fn colour_along(&self, offset: Vec3) -> Rgb {
    if let Some((tones, sun)) = self.sky {
      return tones.along(offset.normalized(), sun);
    }
    match self.evening() {
      Some((mood, _)) => {
        rgb_of(fog_behind(mood, self.colour, offset.normalized()))
      }
      None => self.colour,
    }
  }

  /// The mood of the evening that the fog lies in, with its twilight, or
  /// None without one (R713).
  fn evening(&self) -> Option<(&SkyMood, &TwilightTones)> {
    let mood = self.hour.as_ref()?;
    mood.twilight.as_ref().map(|tones| (mood, tones))
  }

  /// The distances, as `amount` measures them, between which the land melts
  /// into the sky behind it, at a render distance of `render_blocks` blocks,
  /// or None where the fog has one colour. Past the second one nothing of
  /// the land is left, and clouds behind it are seen (`CloudRays::melting`,
  /// R617). So it is in the dream, in an evening, and as soon as clouds have
  /// gathered, or a far shower would end at the edge of the land (R713). How
  /// much of them is seen says `SkyMood::seen_through` (R718).
  pub(crate) fn melt(&self, render_blocks: f64) -> Option<(f64, f64)> {
    let ramp = (RENDER_RAMP_START * render_blocks, render_blocks);
    let melts = self.sky.is_some() || self.hour.is_some();
    melts.then_some(ramp)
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
        sky: None,
        hour: None,
      };
    }
    if held == Some(FluidKind::Water) {
      let scale = water_scale(biome.biome);
      return Fog {
        colour: biome.water_fog_color,
        environment: Some((0.0, WATER_FOG_END * scale)),
        sky: None,
        hour: None,
      };
    }
    if in_powder_snow {
      return Fog {
        colour: Rgb::from_hex(POWDER_SNOW_FOG_HEX),
        environment: Some((0.0, POWDER_SNOW_FOG_END)),
        sky: None,
        hour: None,
      };
    }
    Fog {
      colour: overworld,
      environment: None,
      sky: None,
      hour: None,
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

  /// The fog as a player with the Blindness effect sees it: black, and
  /// never thinner than the fog there was, so lava and powder snow stay as
  /// thick (suspicious stew document, 5; R596).
  ///
  /// `share` is that of `blindness_share`, from 0 to 1. Below 1 the colour
  /// and the ramp lie that far on the way from the fog there was, or from
  /// the ramp at the render distance of `render_blocks` blocks where there
  /// was none, to those of Blindness. So the fog draws back as the effect
  /// ends (L6037). At 0 nothing changes.
  ///
  /// It is an environmental ramp as that of a fluid, so all that follows
  /// from one holds on both paths: the sky is black, with no sun, moon,
  /// stars or clouds, and the land and the creatures in it sink into black
  /// alike. The hand and the outline of a block take no fog. APPROX: it is
  /// there at once when the effect starts, the sky keeps the plain colour
  /// of the fog until the fade is over, and Night Vision does not thin it.
  /// From outside the ramps are measured from the camera, so the player
  /// himself is seen dimly.
  pub(crate) fn with_blindness(self, share: f32, render_blocks: f64) -> Fog {
    if share <= 0.0 {
      return self;
    }
    let (start, end) = BLINDNESS_FOG;
    let open = (RENDER_RAMP_START * render_blocks, render_blocks);
    let (from, to) = self.environment.unwrap_or(open);
    let mix = |a: f64, b: f64| a + (b - a) * f64::from(share);
    let ramp = (mix(from, from.min(start)), mix(to, to.min(end)));
    Fog {
      colour: self.colour.lerp(BLACK, share),
      environment: Some(ramp),
      sky: None,
      hour: None,
    }
  }

  /// The same fog, into the colour of `sky` where there is one: the tones of
  /// a sky and the direction of its sun, as `dream_haze` gives them (R617).
  ///
  /// It comes last. A fog with an environmental ramp, as in water or for a
  /// blind player, keeps its one colour, since the sky has that colour too.
  pub(crate) fn into_sky(self, sky: Option<(SkyTones, Vec3)>) -> Fog {
    let sky = sky.filter(|_| self.environment.is_none());
    Fog { sky, ..self }
  }

  /// The same fog, into the sky of the hour that `mood` has (R710). As
  /// `into_sky` it comes last, and a fog with an environmental ramp keeps
  /// its one colour. In a plain mood nothing changes.
  ///
  /// In an evening each place goes into the very colour of the sky behind
  /// it, so no ring stands around the land, and a thin violet air lies
  /// before far land (`over`). `self` has to have the grey of a shut sky
  /// already (docs/sky_design.md, 2.7; R713).
  pub(crate) fn into_mood(self, mood: &SkyMood) -> Fog {
    let one_sky = self.environment.is_none() && self.sky.is_none();
    let takes = one_sky && !mood.is_plain();
    Fog {
      hour: takes.then_some(*mood),
      ..self
    }
  }

  /// The colour `colour` of a surface at `offset` from the eye, behind the
  /// air and the fog, at a render distance of `render_blocks` blocks (R710).
  /// `open` is the level of the light of the sky there over 15, by which it
  /// takes the air of an evening: in a cave there is none (`evening_fog` in
  /// twilight.wgsl; R713).
  ///
  /// # Panics
  ///
  /// As `colour_along`.
  pub(crate) fn over(
    &self,
    colour: Rgb,
    offset: Vec3,
    open: f64,
    render_blocks: f64,
  ) -> Rgb {
    let mist = self.amount(offset, render_blocks);
    let Some((mood, tones)) = self.evening() else {
      return colour.lerp(self.colour_along(offset), mist);
    };
    let dir = offset.normalized();
    let behind = fog_behind(mood, self.colour, dir);
    let part =
      smooth_step((AIR_START, 1.0), cylinder(offset) / render_blocks);
    let shade = mixed(
      tones.colour(TwilightColour::ShadeFar),
      tones.colour(TwilightColour::ShadeNear),
      sunward(tones, dir),
    );
    let air = mixed(shade, behind, part);
    let share = AIR_SHARE * tones.level * part * open;
    let seen = mixed(channels_of(colour), air, share);
    rgb_of(mixed(seen, behind, f64::from(mist)))
  }

  /// How much of the fog colour shows over a surface at `offset` from the
  /// eye, from 0 to 1, at a render distance of `render_blocks` blocks: the
  /// larger of the two ramps (L6034).
  pub(crate) fn amount(&self, offset: Vec3, render_blocks: f64) -> f32 {
    let ramp_start = RENDER_RAMP_START * render_blocks;
    let by_distance = ramp(cylinder(offset), ramp_start, render_blocks);
    let by_env = match self.environment {
      Some((start, end)) => ramp(offset.length(), start, end),
      None => 0.0,
    };
    by_distance.max(by_env) as f32
  }

  /// Blends every drawn pixel of `fb` toward the colour of the fog there
  /// (`colour_along`), in an evening behind its air under an open sky.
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
    self.apply_where(fb, cam, render_blocks, 1.0, |_, _| true);
  }

  /// The same for the pixels alone that `picks` picks by their number and
  /// their depth. `open` is how open the sky is over them, from 0 to 1, by
  /// which they take the air of an evening (`over`, R713).
  ///
  /// # Panics
  ///
  /// As `apply`.
  pub(crate) fn apply_where<F>(
    &self,
    fb: &mut Framebuffer,
    cam: &Camera,
    render_blocks: f64,
    open: f64,
    picks: F,
  ) where
    F: Fn(usize, f32) -> bool,
  {
    assert!(
      render_blocks.is_finite() && render_blocks > 0.0,
      "fog needs a positive render distance, got {render_blocks}"
    );
    let evening = self.evening().is_some();
    let basis = view_basis(cam);
    let tangents = half_tangents(cam, fb.width, fb.height);
    let width = fb.width as usize;
    let height = fb.height as usize;
    for py in 0..height {
      for px in 0..width {
        let idx = py * width + px;
        let depth = f64::from(fb.depth[idx]);
        if depth <= 0.0 || !picks(idx, fb.depth[idx]) {
          continue;
        }
        let nx = (px as f64 + 0.5) / width as f64 * 2.0 - 1.0;
        let ny = 1.0 - (py as f64 + 0.5) / height as f64 * 2.0;
        let offset = pixel_ray(basis, tangents, nx, ny) * (1.0 / depth);
        let current = Rgb::from_hex(fb.color[idx] & 0x00FF_FFFF);
        // The air of an evening begins long before the fog. Without one a
        // pixel that no fog reaches is left alone.
        let seen = if evening {
          self.over(current, offset, open, render_blocks)
        } else {
          let mist = self.amount(offset, render_blocks);
          if mist <= 0.0 {
            continue;
          }
          current.lerp(self.colour_along(offset), mist)
        };
        fb.color[idx] = seen.to_u32();
      }
    }
  }
}

/// The colour `colour` of an upper face of water with the sky in it, along
/// the unit direction `dir`, and the share from 0 to 1 by which its alpha
/// goes toward 1 (`water_face` in twilight.wgsl; R713).
///
/// In an evening the sky is that of `mood`, and as far as clouds have shut
/// it, it is the grey of the rain: a royal blue lake under lead grey breaks
/// the picture as much as one under orange. `fog` is the colour of the fog
/// of the frame, already grey as far as the sky is shut, and `open` the
/// level of the light of the sky at the water over 15, so a pool in a cave
/// stays as it is. In a plain mood every water does.
pub(crate) fn water_face(
  mood: &SkyMood,
  fog: Rgb,
  colour: Rgb,
  dir: Vec3,
  open: f64,
) -> (Rgb, f64) {
  let closed = f64::from(mood.closed);
  let level = mood.twilight.as_ref().map_or(0.0, |tones| tones.level);
  let full = level.max(closed);
  if full <= 0.0 {
    return (colour, 0.0);
  }
  let up = dir.y.abs();
  let slant = (1.0 - up).max(0.0);
  let flat = WATER_LEAST + WATER_MORE * slant.powf(WATER_POWER);
  let rough = flat + (1.0 - flat) * WATER_RAIN * closed;
  let share = rough * full * open;
  let dark = 1.0 + (WATER_GREY - 1.0) * closed;
  let grey = channels_of(fog).map(|channel| channel * dark);
  let sky = match &mood.twilight {
    Some(tones) => {
      let back = Vec3::new(dir.x, up * WATER_DRAW, dir.z).normalized();
      mixed(grey, twilight_sky(tones, mood.sun, back), level / full)
    }
    None => grey,
  };
  (rgb_of(light_mix(channels_of(colour), sky, share)), share)
}

/// The channels of `colour`, each from 0 to 255 (R712).
pub(crate) fn channels_of(colour: Rgb) -> [f64; 3] {
  [colour.r, colour.g, colour.b].map(f64::from)
}

/// The colour with the channels `channels`, each from 0 to 255, rounded to
/// whole bytes as `Rgb::lerp` does (R712).
pub(crate) fn rgb_of(channels: [f64; 3]) -> Rgb {
  let [r, g, b] =
    channels.map(|channel| channel.round().clamp(0.0, CHANNEL_MOST) as u8);
  Rgb { r, g, b }
}

/// How far away a place at `offset` from the eye counts for the end of the
/// land: the larger of the way over the ground and the height, so that the
/// land ends in a cylinder about the eye (L6034).
fn cylinder(offset: Vec3) -> f64 {
  offset.x.hypot(offset.z).max(offset.y.abs())
}

/// How much of the fog of Blindness is there, from 0 to 1, for the active
/// instance `effect` at `partial` of the running tick: all of it until the
/// last `BLINDNESS_FADE_TICKS` ticks, and none without the effect (L6037;
/// R596).
///
/// A weaker instance that takes over when the active one ends counts with
/// its own time, so the fog does not thin between the two (10.9.1). An
/// infinite one never fades.
pub(crate) fn blindness_share(
  effect: Option<&EffectInstance>,
  partial: f32,
) -> f32 {
  let left = iter::successors(effect, |e| e.hidden.as_deref())
    .map(|e| e.duration.map_or(f32::INFINITY, |ticks| ticks as f32))
    .fold(0.0, f32::max);
  ((left - partial) / BLINDNESS_FADE_TICKS).clamp(0.0, 1.0)
}

/// The linear ramp from 0 at `start` to 1 at `end`, clamped.
pub(crate) fn ramp(value: f64, start: f64, end: f64) -> f64 {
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
  use crate::dream_look::{dream_haze, DREAM_HORIZON};
  use haiku_content::{Content, StatusEffect};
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
  fn r596_blindness_is_black_fog_close_by_in_every_place() {
    let grey = Rgb::from_hex(0x80_80_80);
    let places = [
      (None, (0.0, 5.0)),
      (Some((10.0, 96.0)), (0.0, 5.0)),
      (Some((0.0, WATER_FOG_END)), (0.0, 5.0)),
      (Some((LAVA_FOG_START, LAVA_FOG_END)), (-8.0, 5.0)),
      (Some((0.0, POWDER_SNOW_FOG_END)), (0.0, 2.0)),
    ];
    for (environment, want) in places {
      let fog = Fog {
        colour: grey,
        environment,
        sky: None,
        hour: None,
      };
      assert_eq!(fog.with_blindness(0.0, 64.0), fog, "{environment:?}");
      let blind = fog.with_blindness(1.0, 64.0);
      assert_eq!(blind.colour(), BLACK);
      assert_eq!(blind.environment(), Some(want), "{environment:?}");
      for step in 0..=20 {
        let at = Vec3::new(f64::from(step), 0.0, 0.0);
        let (now, before) = (blind.amount(at, 64.0), fog.amount(at, 64.0));
        assert!(now >= before, "{environment:?} at {step} blocks");
      }
      let far = blind.amount(Vec3::new(0.0, 0.0, 5.0), 64.0);
      assert_eq!(far, 1.0, "nothing is seen past 5 blocks");
    }
  }

  #[test]
  fn r596_the_fog_of_blindness_draws_back_as_the_effect_ends() {
    let grey = Rgb::from_hex(0x80_80_80);
    let snow = Some((0.0, POWDER_SNOW_FOG_END));
    // Half of the way from the ramp of 64 blocks, 57.6 to 64, and from
    // grey. Powder snow is thicker than Blindness and keeps its ramp.
    for (environment, want) in [(None, (28.8, 34.5)), (snow, (0.0, 2.0))] {
      let fog = Fog {
        colour: grey,
        environment,
        sky: None,
        hour: None,
      };
      let half = fog.with_blindness(0.5, 64.0);
      assert_eq!(half.colour(), Rgb::from_hex(0x40_40_40));
      assert_eq!(half.environment(), Some(want));
      for step in 0..=64 {
        let at = Vec3::new(f64::from(step), 0.0, 0.0);
        let shown = [0.0, 0.25, 0.5, 0.75, 1.0]
          .map(|share| fog.with_blindness(share, 64.0).amount(at, 64.0));
        let thicker = shown.windows(2).all(|pair| pair[0] <= pair[1]);
        assert!(thicker, "{shown:?} at {step} blocks");
      }
    }
  }

  #[test]
  fn r617_a_fog_close_by_keeps_its_one_colour_in_the_dream() {
    let plain = Fog {
      colour: DREAM_HORIZON,
      environment: None,
      sky: None,
      hour: None,
    };
    let sky = Some(dream_haze());
    let dream = plain.into_sky(sky);
    // A place 8.5 degrees over the horizon, in the east.
    let at = Vec3::new(200.0, 30.0, 0.0);
    assert_eq!(plain.into_sky(None), plain);
    assert_eq!(plain.colour_along(at), DREAM_HORIZON);
    assert_ne!(dream.colour_along(at), DREAM_HORIZON);
    // How thick it is does not change.
    assert_eq!(dream.amount(at, 192.0), plain.amount(at, 192.0));
    let ramp = (RENDER_RAMP_START * 192.0, 192.0);
    assert_eq!((plain.melt(192.0), dream.melt(192.0)), (None, Some(ramp)));
    // The sky of a blind player is black, and so is what he sees far away.
    for share in [0.5, 1.0] {
      let blind = plain.with_blindness(share, 192.0);
      assert_eq!(blind.into_sky(sky), blind);
      assert_eq!(dream.with_blindness(share, 192.0), blind);
    }
  }

  use crate::sky_hour::SkyHour;
  use haiku_world::{Clock, SkyLevels};

  /// The render distance of the drawing tool, 24 chunks in blocks (R713).
  const FAR: f64 = 384.0;

  /// The colour that the tool asks for behind the air and the fog (R713).
  const OWN: Rgb = Rgb::from_hex(0x5A_7896);

  /// The mood at `levels` at the tick `time` of the day 4, in the hour of
  /// the drawing tool (R713).
  fn mood_at(levels: SkyLevels, time: u64) -> SkyMood {
    let mut clock = Clock::new();
    clock.set(4 * 24_000 + time);
    SkyMood::of(levels, &SkyHour::reference(&clock))
  }

  /// Clouds that have shut half of the sky (R713).
  const HALF: SkyLevels = SkyLevels {
    rain: 0.5,
    thunder: 0.25,
    gather: 0.75,
    tower: 0.5,
    cover: 0.8,
    trace: 0.25,
  };

  /// Clouds that have shut all of it (R713).
  const SHUT: SkyLevels = SkyLevels {
    rain: 1.0,
    thunder: 0.0,
    gather: 1.0,
    tower: 0.0,
    cover: 1.1,
    trace: 0.0,
  };

  /// The fog of the colour `colour` under the open sky (R713).
  fn open_fog(colour: u32) -> Fog {
    Fog {
      colour: Rgb::from_hex(colour),
      environment: None,
      sky: None,
      hour: None,
    }
  }

  /// Whether no channel of `got` is more than a level from `want` (R713).
  fn alike(got: Rgb, want: [f64; 3]) -> bool {
    let mut pairs = channels_of(got).into_iter().zip(want);
    pairs.all(|(a, b)| (a - b).abs() <= 1.0)
  }

  #[test]
  fn r713_the_land_goes_into_the_very_sky_behind_it() {
    let mood = mood_at(SkyLevels::CLEAR, 12_300);
    let tones = mood.twilight.expect("it is evening");
    let fog = open_fog(0xB4_C0D0).into_mood(&mood);
    for dir in [
      Vec3::new(-1.0, 0.0, 0.1),
      Vec3::new(1.0, 0.1, 0.0),
      Vec3::new(0.0, 0.3, 1.0),
      Vec3::new(-0.5, 0.9, -0.5),
      Vec3::new(-0.8, -0.6, 0.0),
    ] {
      let offset = dir * 1_000.0;
      let sky = twilight_sky(&tones, mood.sun, dir.normalized());
      let seen = fog.over(OWN, offset, 1.0, FAR);
      assert!(alike(seen, sky), "{seen:?} and {sky:?} along {dir:?}");
      assert_eq!(fog.colour_along(offset), seen);
      // In a cave there is no air, and the fog is the same.
      assert_eq!(fog.over(OWN, offset, 0.0, FAR), seen);
    }
  }

  #[test]
  fn r713_the_air_and_the_fog_are_those_of_the_drawing_tool() {
    // Three places from the eye, each under the open sky and where four
    // tenths of its light come in.
    let places = [
      Vec3::new(120.0, 90.0, 0.0),
      Vec3::new(-328.3, 33.0, 0.0),
      Vec3::new(0.0, 18.5, 369.5),
    ];
    let cases = [
      (
        (SkyLevels::CLEAR, 12_150, 0xBB_C8D7),
        [
          [[91.57, 117.449, 152.45], [90.628, 118.979, 150.98]],
          [[152.677, 133.308, 123.335], [115.071, 125.323, 139.334]],
          [[183.157, 114.618, 166.196], [171.248, 115.324, 164.12]],
        ],
      ),
      (
        (SkyLevels::CLEAR, 23_800, 0xB6_C2D1),
        [
          [[93.856, 119.909, 152.97], [91.542, 119.963, 151.188]],
          [[129.224, 134.092, 178.72], [105.689, 125.637, 161.488]],
          [[180.995, 152.801, 185.108], [169.359, 148.613, 180.604]],
        ],
      ),
      (
        (HALF, 12_100, 0xB3_BAC3),
        [
          [[90.998, 119.149, 151.232], [90.399, 119.66, 150.493]],
          [[113.318, 129.47, 148.724], [99.327, 123.788, 149.49]],
          [[162.611, 144.332, 174.514], [157.641, 142.679, 172.834]],
        ],
      ),
      (
        (SHUT, 9_000, 0xC3_C8CF),
        [
          [[90.0, 120.0, 150.0]; 2],
          [[90.0, 120.0, 150.0]; 2],
          [[155.352, 169.792, 185.477]; 2],
        ],
      ),
    ];
    for ((levels, time, colour), want) in cases {
      let fog = open_fog(colour).into_mood(&mood_at(levels, time));
      for (place, want) in places.into_iter().zip(want) {
        for (open, want) in [1.0, 0.4].into_iter().zip(want) {
          let got = fog.over(OWN, place, open, FAR);
          let same = alike(got, want);
          assert!(same, "{got:?} for {want:?} at {place:?}, tick {time}");
        }
      }
    }
  }

  #[test]
  fn r713_water_shows_the_evening_or_the_grey_of_the_rain() {
    // The same places, looked at from the eye, and one close by and steep.
    let places = [
      Vec3::new(120.0, -90.0, 0.0),
      Vec3::new(-328.3, -33.0, 0.0),
      Vec3::new(0.0, -18.5, 369.5),
      Vec3::new(36.0, -48.0, 0.0),
    ];
    let cases = [
      (
        (SkyLevels::CLEAR, 12_150, 0xBB_C8D7),
        [
          [100.707, 117.235, 158.024],
          [198.742, 147.054, 108.202],
          [176.282, 117.313, 165.51],
          [94.529, 116.984, 157.558],
        ],
      ),
      (
        (SkyLevels::CLEAR, 23_800, 0xB6_C2D1),
        [
          [110.25, 127.841, 154.725],
          [152.609, 140.723, 192.841],
          [173.916, 149.906, 181.47],
          [97.834, 124.155, 159.006],
        ],
      ),
      (
        (HALF, 12_100, 0xB3_BAC3),
        [
          [101.533, 118.776, 158.635],
          [158.612, 137.884, 129.538],
          [143.972, 122.603, 160.253],
          [95.911, 118.145, 158.69],
        ],
      ),
      (
        (SHUT, 9_000, 0xC3_C8CF),
        [
          [122.558, 139.107, 158.116],
          [142.347, 151.989, 163.996],
          [146.901, 155.058, 165.441],
          [121.742, 138.593, 157.888],
        ],
      ),
    ];
    for ((levels, time, colour), want) in cases {
      let (mood, fog) = (mood_at(levels, time), Rgb::from_hex(colour));
      for (place, want) in places.into_iter().zip(want) {
        let dir = place.normalized();
        let (face, share) = water_face(&mood, fog, OWN, dir, 1.0);
        assert!(alike(face, want), "{face:?} for {want:?} at tick {time}");
        assert!((0.05..0.9).contains(&share), "{share}");
        // With less light of the sky it shows less of the sky.
        let (_, less) = water_face(&mood, fog, OWN, dir, 0.4);
        assert!((less - 0.4 * share).abs() < 1e-9);
        // A pool in a cave stays as it is.
        let cave = water_face(&mood, fog, OWN, dir, 0.0);
        assert_eq!(cave, (OWN, 0.0));
      }
    }
    // Straight down, and in a plain mood.
    let (down, evening) = (
      Vec3::new(0.0, -1.0, 0.0),
      mood_at(SkyLevels::CLEAR, 12_300),
    );
    let (_, share) = water_face(&evening, OWN, OWN, down, 1.0);
    assert!((share - WATER_LEAST).abs() < 1e-9, "{share}");
    let plain = water_face(&SkyMood::PLAIN, OWN, OWN, down, 1.0);
    assert_eq!(plain, (OWN, 0.0));
  }

  #[test]
  fn r713_a_far_lake_under_a_shut_sky_is_grey() {
    // The water of the plains at noon, in the light under rain clouds.
    let mood = mood_at(SHUT, 6_000);
    let own = Rgb::from_hex(0x25_4587);
    let dir = Vec3::new(0.3, -0.1, 0.9).normalized();
    let fog = Rgb::from_hex(0xC3_C8CF);
    let (face, _) = water_face(&mood, fog, own, dir, 1.0);
    assert!(own.b - own.r > 90, "it is royal blue");
    assert!(face.b - face.r <= 30, "{face:?}");
  }

  #[test]
  fn r713_the_fog_takes_an_hour_only_where_it_has_no_ramp_and_no_sky() {
    let evening = mood_at(SkyLevels::CLEAR, 12_300);
    let fog = open_fog(0xB4_C0D0);
    let ramp = Some((RENDER_RAMP_START * FAR, FAR));
    // By day nothing changes.
    let noon = mood_at(SkyLevels::CLEAR, 6_000);
    assert_eq!(fog.into_mood(&noon), fog);
    assert_eq!(fog.melt(FAR), None);
    assert_ne!(fog.into_mood(&evening), fog);
    assert_eq!(fog.into_mood(&evening).melt(FAR), ramp);
    // Far showers are seen through the end of the land by day too.
    let wet = fog.into_mood(&mood_at(SHUT, 6_000));
    assert_eq!(wet.melt(FAR), ramp);
    let at = Vec3::new(100.0, 30.0, 300.0);
    assert_eq!(wet.colour_along(at), fog.colour());
    assert_eq!(wet.over(OWN, at, 1.0, 256.0), fog.over(OWN, at, 1.0, 256.0));
    // Water, a blind player and the dream keep what they have.
    let deep = Fog {
      environment: Some((0.0, WATER_FOG_END)),
      ..fog
    };
    assert_eq!(deep.into_mood(&evening), deep);
    let blind = fog.with_blindness(0.5, FAR);
    assert_eq!(blind.into_mood(&evening), blind);
    let dream = open_fog(0).into_sky(Some(dream_haze()));
    assert_eq!(dream.into_mood(&evening), dream);
  }

  #[test]
  fn r713_the_air_lies_before_what_the_fog_has_not_reached() {
    let cam = Camera {
      eye: Vec3::ZERO,
      yaw: 90.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 512.0,
    };
    let fog = open_fog(0xB4_C0D0);
    let evening = fog.into_mood(&mood_at(SkyLevels::CLEAR, 12_300));
    // Four pixels of a wall 200 blocks away, the second one of a body.
    let wall = || {
      let mut fb = Framebuffer::new(2, 2);
      fb.clear(OWN);
      fb.depth.fill(1.0 / 200.0);
      fb.depth[1] = 1.0 / 100.0;
      fb
    };
    let mut fb = wall();
    fog.apply(&mut fb, &cam, FAR);
    assert_eq!(fb.color, wall().color, "by day the fog begins farther away");
    evening.apply(&mut fb, &cam, FAR);
    assert!(fb.color.iter().all(|&px| px != OWN.to_u32()), "the air");
    // The bodies alone, and those in a cave, where there is none.
    let picks = |_: usize, depth: f32| depth > 1.0 / 150.0;
    let mut bodies = wall();
    evening.apply_where(&mut bodies, &cam, FAR, 1.0, picks);
    assert_eq!(bodies.color[1], fb.color[1]);
    assert_eq!(bodies.color[2], OWN.to_u32());
    let mut dark = wall();
    evening.apply_where(&mut dark, &cam, FAR, 0.0, picks);
    assert_eq!(dark.color, wall().color);
  }

  #[test]
  fn r596_blindness_fades_over_its_last_second_and_not_before() {
    let of = |ticks| {
      EffectInstance::timed(StatusEffect::Blindness, 0, ticks)
    };
    let share = |ticks, partial| blindness_share(Some(&of(ticks)), partial);
    assert_eq!(share(220, 0.0), 1.0, "a stew of an azure bluet");
    assert_eq!(share(20, 0.0), 1.0);
    assert_eq!(share(20, 1.0), share(19, 0.0), "smooth between ticks");
    assert_eq!(share(10, 0.0), 0.5);
    assert_eq!(share(1, 1.0), 0.0, "gone when the effect ends");
    assert_eq!(blindness_share(None, 0.5), 0.0);
    let mut endless = of(1);
    endless.duration = None;
    assert_eq!(blindness_share(Some(&endless), 0.5), 1.0);
    // A longer, weaker one takes over, so nothing fades yet.
    let mut strong = of(1);
    strong.amplifier = 1;
    strong.hidden = Some(Box::new(of(100)));
    assert_eq!(blindness_share(Some(&strong), 0.5), 1.0);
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
