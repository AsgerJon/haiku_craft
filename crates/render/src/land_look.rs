//! LandLook: what a texel of the land goes through on the way without a GPU
//! after its picture is read (R710; docs/sky_design.md, 2.7 and 2.8): the
//! light, the fade of a new section, the sky in the water, the air and the
//! fog.
//!
//! On the GPU all of it is in `shaders/terrain.wgsl`. Here the renderer asks
//! for a texel of a section, for the depth of the land before the bodies are
//! drawn, and for the fog over all that is drawn, in this order. In an
//! evening the fog is in a texel of the land already, since it goes by the
//! light of the sky at its place, which no finished pixel knows (R713).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};

use crate::camera::Camera;
use crate::fog::{rgb_of, water_face, Fog};
use crate::framebuffer::Framebuffer;
use crate::light_pair::{shade_over, LightPair};
use crate::overhead::Overhead;
use crate::renderer::{lit_texel, Axes};
use crate::sky_look::fog_behind;
use crate::texture_atlas::TextureAtlas;
use crate::texture_id::TextureId;
use crate::vertex::Vertex;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The light of the sky in the open (Spec 1.7.1).
const FULL_LIGHT: f64 = 15.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What all texels of the land in one frame share (R710).
#[derive(Clone, Copy, Debug)]
pub(crate) struct LandLook<'a> {
  /// The lights of the frame.
  pub(crate) lights: &'a LightPair,
  /// The clouds over the land, with what the hour and the weather make of
  /// the frame.
  pub(crate) over: Overhead<'a>,
  /// The fog, already in the mood of the frame (`Fog::into_mood`).
  pub(crate) fog: &'a Fog,
  /// The colour that a new section fades in from.
  pub(crate) new: Rgb,
  /// The render distance in blocks.
  pub(crate) render_blocks: f64,
  /// The axes of the view, in which the vertices of a section are given.
  pub(crate) axes: Axes,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LandLook<'_> {
  /// The colour and the alpha of a texel of the opaque or of the cutout
  /// layer of a section that has faded in as far as `fade` says. The fog is
  /// not in it yet: `lay_fog` goes over the finished land. In an evening it
  /// is, with the air before it, and `lay_fog` leaves the land alone (R713).
  pub(crate) fn solid(
    &self,
    atlas: &TextureAtlas,
    fade: f32,
    v: &Vertex,
  ) -> (Rgb, f32) {
    let (colour, alpha) = self.lit(atlas, fade, v);
    if self.over.mood().twilight.is_none() {
      return (colour, alpha);
    }
    (self.in_fog(colour, v), alpha)
  }

  /// The same for the translucent layer. It is drawn after `lay_fog`, so the
  /// fog is in it, each texel by its own distance, as on the GPU. The upper
  /// face of water shows the sky before that (`water_face`, R713).
  pub(crate) fn clear(
    &self,
    atlas: &TextureAtlas,
    fade: f32,
    v: &Vertex,
  ) -> (Rgb, f32) {
    let (colour, alpha) = self.lit(atlas, fade, v);
    let mood = self.over.mood();
    let id = TextureId::from_index(v.tile as usize);
    if mood.is_plain() || !atlas.is_water_face(id) {
      return (self.in_fog(colour, v), alpha);
    }
    let dir = self.offset(v).normalized();
    let fog = self.fog.colour();
    let (face, share) = water_face(mood, fog, colour, dir, open_at(v));
    let thick = alpha + (1.0 - alpha) * share as f32;
    (self.in_fog(face, v), thick)
  }

  /// A texel of a section in the light of its place and as far as it has
  /// faded in, with its alpha, before all fog.
  ///
  /// The light is that of `LightPair::dry` and `wet` by the clouds over the
  /// place. A new section comes out of the sky behind it in an evening, as
  /// it goes into it far away, or it would flash up pale (R713).
  fn lit(
    &self,
    atlas: &TextureAtlas,
    fade: f32,
    v: &Vertex,
  ) -> (Rgb, f32) {
    let mood = self.over.mood();
    let shade = if mood.shower.is_some() {
      shade_over(&self.over, self.offset(v))
    } else {
      0.0
    };
    let lit = self.lights.sample(v.block_light, v.sky_light, shade);
    let new = if fade < 1.0 && mood.twilight.is_some() {
      rgb_of(fog_behind(mood, self.new, self.offset(v).normalized()))
    } else {
      self.new
    };
    lit_texel(atlas, lit, (new, fade), v)
  }

  /// The colour `colour` of the texel at `v` behind the air and the fog.
  fn in_fog(&self, colour: Rgb, v: &Vertex) -> Rgb {
    let offset = self.offset(v);
    self.fog.over(colour, offset, open_at(v), self.render_blocks)
  }

  /// The depth of the land in `frame`, before anything but the sections is
  /// drawn, when `lay_fog` has to know it: in a twilight. A texel of the
  /// land then takes the air and the fog by the light of the sky at its
  /// place, and what is drawn over it takes them by that at the eye.
  pub(crate) fn land_depth(&self, frame: &Framebuffer) -> Option<Vec<f32>> {
    let evening = self.over.mood().twilight.is_some();
    evening.then(|| frame.depth.clone())
  }

  /// Lays the fog over all that is drawn in `frame`, which `cam` sees: the
  /// sections, the textured batch and the bodies. `land` is what
  /// `land_depth` gave. With it, in a twilight, the pixels that still have
  /// the depth of the land have their fog already (`solid`), and the others
  /// take the air by the openness of the sky over the eye (R713).
  ///
  /// # Panics
  ///
  /// When `land` is of a frame of another size.
  pub(crate) fn lay_fog(
    &self,
    frame: &mut Framebuffer,
    cam: &Camera,
    land: Option<&[f32]>,
  ) {
    let Some(land) = land else {
      self.fog.apply(frame, cam, self.render_blocks);
      return;
    };
    assert!(land.len() == frame.depth.len(), "the land of another frame");
    let open = self.over.mood().open;
    let bodies = |index: usize, depth: f32| depth != land[index];
    self
      .fog
      .apply_where(frame, cam, self.render_blocks, open, bodies);
  }

  /// The place of `v`, a vertex or a point between three of them in the
  /// space of the camera, from the eye in blocks.
  fn offset(&self, v: &Vertex) -> Vec3 {
    let (forward, right, up) = self.axes;
    let [x, y, z] = v.position.map(f64::from);
    right * x + up * y + forward * z
  }
}

/// How open the sky is over the texel at `v`: the level of its light there
/// over 15, from 0 to 1.
fn open_at(v: &Vertex) -> f64 {
  (f64::from(v.sky_light) / FULL_LIGHT).clamp(0.0, 1.0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::light_map::LightMap;
  use crate::renderer::{texel_colour, view_basis};
  use crate::sky_mood::SkyMood;
  use haiku_content::{Biome, BlockKind, Content, RockKind};
  use haiku_core::{Direction, Rng};
  use haiku_world::World;

  #[test]
  fn r710_a_plain_mood_changes_no_texel_of_the_land() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let white = Rgb::from_hex(0xFF_FF_FF);
    let light = LightMap::build(0.8, white, 0.5);
    let lights = LightPair::one(light.clone());
    let world = World::new(1, Rng::new(1), content);
    let biome = content.biome(Biome::Plains);
    let new = Rgb::from_hex(0xC0_D8_FF);
    let fog = Fog::for_view(&world, Vec3::ZERO, biome, new);
    let cam = Camera {
      eye: Vec3::ZERO,
      yaw: 30.0,
      pitch: 10.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 512.0,
    };
    let look = LandLook {
      lights: &lights,
      over: Overhead::new(None, cam.eye, &SkyMood::PLAIN),
      fog: &fog,
      new,
      render_blocks: 64.0,
      axes: view_basis(&cam),
    };
    let stone = content.blocks.id(BlockKind::Rock(RockKind::Stone));
    let tile = crate::texture_id::TextureId::for_face(
      stone,
      Direction::North,
      None,
    );
    for (ahead, fade) in [(3.0, 1.0), (60.0, 0.5), (90.0, 1.0)] {
      let v = Vertex {
        position: [1.0, -2.0, ahead],
        uv: [0.3, 0.6],
        tile: tile.index() as u32,
        block_light: 3.5,
        sky_light: 12.25,
        shade: 0.8,
        tint: [1.0; 3],
        looks: None,
      };
      let own = texel_colour(&atlas, &light, (new, fade), &v);
      assert_eq!(look.solid(&atlas, fade, &v), own);
      // The way that the renderer blended the fog into a clear texel.
      let (forward, right, up) = look.axes;
      let [x, y, z] = v.position.map(f64::from);
      let offset = right * x + up * y + forward * z;
      let mist = fog.amount(offset, 64.0);
      let seen = own.0.lerp(fog.colour_along(offset), mist);
      assert_eq!(look.clear(&atlas, fade, &v), (seen, own.1));
    }
    let frame = Framebuffer::new(4, 4);
    assert_eq!(look.land_depth(&frame), None, "no copy is made by day");
  }

  use crate::cloud_map::CloudMap;
  use crate::cloud_sky::CloudSky;
  use crate::fog::channels_of;
  use crate::sky_hour::SkyHour;
  use crate::sky_look::twilight_sky;
  use haiku_world::{Clock, SkyLevels};

  /// The colour of the fog by day in the tests of the evening (R713).
  const HAZE: Rgb = Rgb::from_hex(0xBB_C8D7);

  /// The camera of the tests of the evening: it looks to the west, over the
  /// land (R713).
  const VIEW: Camera = Camera {
    eye: Vec3::ZERO,
    yaw: 90.0,
    pitch: 20.0,
    roll: 0.0,
    fov_y_degrees: 70.0,
    near: 0.05,
    far: 512.0,
  };

  /// The mood at `levels` at the tick `time` of the day 4 (R713).
  fn mood_at(levels: SkyLevels, time: u64) -> SkyMood {
    let mut clock = Clock::new();
    clock.set(4 * 24_000 + time);
    SkyMood::of(levels, &SkyHour::reference(&clock))
  }

  /// The fog of the open sky in the mood `mood` (R713).
  fn fog_in(mood: &SkyMood) -> Fog {
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    let biome = content.biome(Biome::Plains);
    Fog::for_view(&world, Vec3::ZERO, biome, HAZE).into_mood(mood)
  }

  /// The look of the land under no clouds that are known, at a render
  /// distance of 64 blocks (R713).
  fn look_in<'a>(
    mood: &'a SkyMood,
    fog: &'a Fog,
    lights: &'a LightPair,
  ) -> LandLook<'a> {
    LandLook {
      lights,
      over: Overhead::new(None, VIEW.eye, mood),
      fog,
      new: HAZE,
      render_blocks: 64.0,
      axes: view_basis(&VIEW),
    }
  }

  /// A texel of the face of `kind` that looks along `face`, `ahead` blocks
  /// before the camera, in the light `sky` of the sky (R713).
  fn texel(
    kind: BlockKind,
    face: Direction,
    (ahead, sky): (f32, f32),
  ) -> Vertex {
    let block = Content::get().blocks.id(kind);
    let tile = TextureId::for_face(block, face, None);
    Vertex {
      position: [1.0, -2.0, ahead],
      uv: [0.3, 0.6],
      tile: tile.index() as u32,
      block_light: 6.0,
      sky_light: sky,
      shade: 1.0,
      tint: [0.3, 0.5, 0.9],
      looks: None,
    }
  }

  #[test]
  fn r713_the_upper_face_of_water_alone_shows_the_evening() {
    let atlas = TextureAtlas::build(Content::get());
    let light = LightMap::build(0.6, Rgb::from_hex(0xFF_FFFF), 0.5);
    let lights = LightPair::one(light);
    let plain = SkyMood::PLAIN;
    let evening = mood_at(SkyLevels::CLEAR, 12_300);
    let (day_fog, dusk_fog) = (fog_in(&plain), fog_in(&evening));
    let day = look_in(&plain, &day_fog, &lights);
    let dusk = look_in(&evening, &dusk_fog, &lights);
    // So near that there is neither air nor fog before it.
    let at = |face: Direction, sky: f32| {
      let v = texel(BlockKind::Water, face, (4.0, sky));
      (day.clear(&atlas, 1.0, &v), dusk.clear(&atlas, 1.0, &v))
    };
    let (before, open) = at(Direction::Up, 15.0);
    assert_ne!(open.0, before.0, "the sky is in it");
    assert!(open.1 > before.1 && open.1 < 1.0, "{open:?} and {before:?}");
    // A pool under a roof, and the side of a fall of water.
    let (before, roofed) = at(Direction::Up, 0.0);
    assert_eq!(roofed, before);
    let (before, side) = at(Direction::North, 15.0);
    assert_eq!(side, before);
    // A shut sky by day is in it as well.
    let shut = SkyLevels {
      rain: 1.0,
      gather: 1.0,
      cover: 1.1,
      ..SkyLevels::CLEAR
    };
    let grey = mood_at(shut, 6_000);
    let grey_fog = fog_in(&grey);
    let v = texel(BlockKind::Water, Direction::Up, (4.0, 15.0));
    let wet = look_in(&grey, &grey_fog, &lights).clear(&atlas, 1.0, &v);
    let dry = day.clear(&atlas, 1.0, &v);
    assert!(wet.0.r > dry.0.r + 20 && wet.1 > dry.1, "{wet:?}, {dry:?}");
  }

  #[test]
  fn r713_the_land_has_its_fog_and_the_bodies_get_theirs() {
    let atlas = TextureAtlas::build(Content::get());
    let light = LightMap::build(0.6, Rgb::from_hex(0xFF_FFFF), 0.5);
    let lights = LightPair::one(light);
    let evening = mood_at(SkyLevels::CLEAR, 12_300);
    let fog = fog_in(&evening);
    let look = look_in(&evening, &fog, &lights);
    let stone = BlockKind::Rock(RockKind::Stone);
    // Past the end of the fog the land is the sky behind it.
    let far = texel(stone, Direction::North, (90.0, 15.0));
    let (seen, _) = look.solid(&atlas, 1.0, &far);
    let tones = evening.twilight.expect("it is evening");
    let dir = look.offset(&far).normalized();
    let sky = rgb_of(twilight_sky(&tones, evening.sun, dir));
    assert_eq!(seen, sky);
    // On the way there it goes through the air, and in a cave it does not.
    let near = |sky: f32| {
      let v = texel(stone, Direction::North, (40.0, sky));
      let lit = lights.sample(v.block_light, v.sky_light, 0.0);
      let bare = lit_texel(&atlas, lit, (HAZE, 1.0), &v).0;
      (look.solid(&atlas, 1.0, &v).0, bare)
    };
    let (open, bare) = near(15.0);
    assert_ne!(open, bare);
    let (cave, bare) = near(0.0);
    assert_eq!(cave, bare);
    // The finished land stays, and what is drawn over it gets its fog.
    let mut frame = Framebuffer::new(2, 2);
    frame.clear(Rgb::from_hex(0x20_3040));
    frame.depth.fill(1.0 / 200.0);
    let land = look.land_depth(&frame).expect("a twilight has it");
    frame.depth[3] = 1.0 / 100.0;
    look.lay_fog(&mut frame, &VIEW, Some(&land));
    assert_eq!(frame.color[..3], [0x20_3040; 3]);
    let body = Rgb::from_hex(frame.color[3]);
    assert!(body.r > 100, "{body:?} has gone into the sunset");
  }

  #[test]
  fn r713_a_new_section_comes_out_of_the_sky_behind_it() {
    let atlas = TextureAtlas::build(Content::get());
    let light = LightMap::build(0.6, Rgb::from_hex(0xFF_FFFF), 0.5);
    let lights = LightPair::one(light);
    let evening = mood_at(SkyLevels::CLEAR, 12_300);
    let fog = fog_in(&evening);
    let look = look_in(&evening, &fog, &lights);
    let stone = BlockKind::Rock(RockKind::Stone);
    let v = texel(stone, Direction::North, (3.0, 0.0));
    let dir = look.offset(&v).normalized();
    let sky = rgb_of(fog_behind(&evening, HAZE, dir));
    assert_eq!(look.solid(&atlas, 0.0, &v).0, sky);
    assert_ne!(sky, HAZE);
    // By day it is the colour of the frame.
    let plain = SkyMood::PLAIN;
    let day_fog = fog_in(&plain);
    let day = look_in(&plain, &day_fog, &lights);
    assert_eq!(day.solid(&atlas, 0.0, &v).0, HAZE);
  }

  #[test]
  fn r713_the_land_is_darker_under_the_clouds_that_rain() {
    let atlas = TextureAtlas::build(Content::get());
    let light = |factor: f32| {
      LightMap::build(factor, Rgb::from_hex(0xFF_FFFF), 0.5)
    };
    let lights = LightPair {
      dry: light(1.0),
      wet: light(0.3),
      here: light(1.0),
    };
    let levels = SkyLevels {
      rain: 1.0,
      gather: 1.0,
      cover: 0.45,
      ..SkyLevels::CLEAR
    };
    let mood = mood_at(levels, 6_000);
    let fog = fog_in(&mood);
    let sky = CloudSky::dream(0.0, false);
    let clouds = Some((CloudMap::title(), &sky));
    let look = LandLook {
      over: Overhead::new(clouds, VIEW.eye, &mood),
      ..look_in(&mood, &fog, &lights)
    };
    let stone = BlockKind::Rock(RockKind::Stone);
    // Along a line of 4,000 blocks there is land in the sun, land in the
    // shade, and land in between, each by the clouds over it.
    let mut shades = Vec::new();
    for step in 0..400 {
      let v = Vertex {
        position: [0.0, 0.0, 10.0 * step as f32 + 5.0],
        ..texel(stone, Direction::North, (0.0, 15.0))
      };
      let shade = shade_over(&look.over, look.offset(&v));
      let lit = lights.sample(v.block_light, v.sky_light, shade);
      let want = lit_texel(&atlas, lit, (HAZE, 1.0), &v);
      assert_eq!(look.lit(&atlas, 1.0, &v), want);
      shades.push(shade);
    }
    assert!(shades.contains(&0.0) && shades.contains(&1.0));
    assert!(shades.iter().any(|&shade| shade > 0.2 && shade < 0.8));
    // The colours of the two differ, so that one sees where it rains.
    let brightest = |shade: f32| {
      let c = channels_of(lights.sample(0.0, 15.0, shade));
      c[0].max(c[1]).max(c[2])
    };
    assert!(brightest(0.0) > brightest(1.0) + 40.0);
  }
}
