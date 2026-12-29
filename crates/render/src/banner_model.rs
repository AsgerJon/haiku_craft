//! The banner as a body: a pole with a bar across its top, and a cloth that
//! hangs from the bar and swings (6.10.1, L6093; R652).
//!
//! The model is in units of the banner sheet. Its origin is the middle of
//! the foot of the pole, x goes to the right of one who looks at the cloth,
//! y up, and z out of the front of the cloth.
//!
//! The cloth is one box of the sheet cut into strips from the bar down.
//! Each strip leans a little more than the one above it and hangs from its
//! end, so that the cloth has no gap and no step in it.
//!
//! APPROX: L6093 names a model that is made by code and gives no measure of
//! it. The parts are read off the picture of the pack, and how they stand
//! to each other, their size in the world and the swing are our own.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BannerArms;
use haiku_core::{BlockPos, Vec3};

use crate::arms_key::ArmsKey;
use crate::entity_model::EntityModel;
use crate::flat_batch::FlatBatch;
use crate::shield_model::held_light;
use crate::skin_face::{SkinFace, FACE_TRIANGLES};
use crate::skin_faces::{push_part_faces, Net};
use crate::skin_key::SkinKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The size of a unit of the sheet in the world, in blocks: the cloth is 14
/// sixteenths wide and 28 high, and the banner stands just under two blocks
/// high (APPROX, R652).
pub(crate) const BANNER_UNIT: f64 = 0.7 / 16.0;

/// The height of the whole banner in units: the pole and the bar on it.
pub(crate) const BANNER_HIGH: f64 = 44.0;

/// The net of the pole in the sheet, read off the picture.
const POLE: Net = ((44, 0), [2, 42, 2]);

/// The net of the bar in the sheet, read off the picture.
const BAR: Net = ((0, 42), [20, 2, 2]);

/// The low corner of the pole in the model.
const POLE_LOW: Vec3 = Vec3::new(-1.0, 0.0, -1.0);

/// The low corner of the bar in the model.
const BAR_LOW: Vec3 = Vec3::new(-10.0, 42.0, -1.0);

/// The width and the height of the cloth, in units. It is one unit thick.
const CLOTH: (u32, u32) = (20, 40);

/// The upper left corner of the cloth at its back: it hangs before the bar,
/// from the upper edge of it down.
const CLOTH_TOP: Vec3 = Vec3::new(-10.0, 44.0, 1.0);

/// The strips that the cloth is cut into, 10 units high each (APPROX, R652).
const STRIPS: usize = 4;

/// The lean of the strips of a cloth that hangs still: one whole strip.
pub(crate) const STILL: [f64; 1] = [0.0];

/// The most that the lowest strip leans in a light air, in degrees (APPROX,
/// R652).
const LEAN_DEG: f64 = 4.0;

/// The time of one swing in ticks: 5 seconds (APPROX, R652).
const SWING_TICKS: f64 = 100.0;

/// How much later than the one above it each strip swings, as a share of a
/// whole swing (APPROX, R652).
const LAG: f64 = 0.09;

/// The middle of the swing and half its width, as shares of the most. The
/// cloth leans to the front only, for behind it are the pole and the wall.
const LEAN: (f64, f64) = (0.55, 0.45);

/// How much lighter a face of the cloth is for a lean that turns it up, so
/// that the folds are seen (own art, R652).
const FOLD_LIGHT: f32 = 0.9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How far each strip of a cloth leans to its front, in radians from the
/// bar down, at the game time `time` in ticks, for the banner at `at` in a
/// wind of `wind`, 0 for none and 1 for a light air.
///
/// The place sets when the swing begins, so two banners beside each other
/// do not swing alike.
pub(crate) fn sway(time: f64, at: BlockPos, wind: f64) -> [f64; STRIPS] {
  let [x, y, z] = [at.x, at.y, at.z].map(f64::from);
  let own = x * 0.37 + y * 0.23 + z * 0.61;
  let gone = time.rem_euclid(SWING_TICKS) / SWING_TICKS + own;
  let most = LEAN_DEG.to_radians() * wind;
  let mut strip = 0.0;
  [0.0; STRIPS].map(|_| {
    let turn = (gone - LAG * strip) * std::f64::consts::TAU;
    strip += 1.0;
    most * strip / STRIPS as f64 * (LEAN.0 + LEAN.1 * turn.sin())
  })
}

/// Records a banner with `arms` on its cloth, whose strips lean by `leans`
/// (`sway` or `STILL`), and with its pole when it is `standing`. `to_world`
/// places a point of the model, and `light` gives the brightness for the
/// normal of a face in the world. Returns the number of triangles that the
/// faces are on the GPU.
pub(crate) fn push_banner(
  batch: &mut FlatBatch,
  models: &EntityModel,
  arms: BannerArms,
  (leans, standing): (&[f64], bool),
  to_world: impl Fn(Vec3) -> Vec3,
  light: impl Fn(Vec3) -> f32,
) -> u32 {
  let wood = (SkinKey::Banner, models.wood_fine());
  let mut count = 0;
  if standing {
    let pole = (POLE_LOW, ([0; 3], POLE.1));
    count += push_part_faces(batch, wood, POLE, pole, &to_world, &light);
  }
  let bar = (BAR_LOW, ([0; 3], BAR.1));
  count += push_part_faces(batch, wood, BAR, bar, &to_world, &light);
  let key = ArmsKey::Cloth(arms);
  let origin = models.arms_origin(key);
  let mark = batch.mark();
  let fine = models.arms_fine(key);
  count += push_cloth(batch, fine, leans, &to_world, &light);
  batch.move_texels_since(mark, origin);
  count
}

/// Records the cloth in the picture of its own net, with `fine` texels to a
/// unit; the rest is as for `push_banner`.
///
/// # Panics
///
/// When the strips are not of a whole number of units.
fn push_cloth(
  batch: &mut FlatBatch,
  fine: u32,
  leans: &[f64],
  to_world: impl Fn(Vec3) -> Vec3,
  light: impl Fn(Vec3) -> f32,
) -> u32 {
  let (wide, high) = CLOTH;
  let strips = u32::try_from(leans.len()).expect("a handful of strips");
  assert!(strips > 0 && high.is_multiple_of(strips), "even strips");
  let row = high / strips;
  let width = f64::from(wide);
  let origin = to_world(Vec3::ZERO);
  let mut count = 0;
  // A face with its corners from its upper left one on, its texels in
  // units, and the way it looks.
  let mut face = |corners: [Vec3; 4],
                  (u, v, w, h): (u32, u32, u32, u32),
                  out: Vec3,
                  fold: f32| {
    let corners = corners.map(&to_world);
    let [tl, tr, _, bl] = corners;
    let mut normal = (tr - tl).cross(bl - tl).normalized();
    if normal.dot(to_world(out) - origin) < 0.0 {
      normal = -normal;
    }
    batch.push_face(SkinFace {
      corners,
      rect: (u * fine, v * fine, w * fine, h * fine),
      key: SkinKey::Arms,
      light: (light(normal) * fold).min(1.0),
      overlay: None,
      tint: None,
      glint: None,
    });
    count += FACE_TRIANGLES;
  };
  let across = Vec3::new(width, 0.0, 0.0);
  let through = Vec3::new(0.0, 0.0, 1.0);
  let up = Vec3::new(0.0, 1.0, 0.0);
  // The upper left corner of a strip at its back.
  let mut top = CLOTH_TOP;
  let edge = [top, top + across, top + across + through, top + through];
  face(edge, (1, 0, wide, 1), up, 1.0);
  for (strip, lean) in (0..strips).zip(leans) {
    let (s, c) = lean.sin_cos();
    let low = top + Vec3::new(0.0, -c, s) * f64::from(row);
    let v = 1 + strip * row;
    let lit = 1.0 + FOLD_LIGHT * s as f32;
    let front = [top, top + across, low + across, low].map(|p| p + through);
    face(front, (1, v, wide, row), Vec3::new(0.0, s, c), lit);
    let back = [top + across, top, low, low + across];
    let behind = Vec3::new(0.0, -s, -c);
    face(back, (wide + 2, v, wide, row), behind, 2.0 - lit);
    let left = [top, top + through, low + through, low];
    face(left, (0, v, 1, row), -across, 1.0);
    let right = left.map(|p| p + across);
    let right = [right[1], right[0], right[3], right[2]];
    face(right, (wide + 1, v, 1, row), across, 1.0);
    top = low;
  }
  let edge = [top + through, top + across + through, top + across, top];
  face(edge, (wide + 1, 0, wide, 1), -up, 1.0);
  count
}

/// The brightness of a face of a banner in the world with the unit normal
/// `n`: that of the faces of a block, so that the cloth is as light as the
/// wall it hangs on, and has no step where it is turned.
pub(crate) fn banner_light(n: Vec3) -> f32 {
  held_light(n)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{Content, DyeColor};

  /// The faces of a red banner whose cloth leans by `leans`.
  fn faces(leans: &[f64], standing: bool) -> Vec<SkinFace> {
    let models = EntityModel::new(Content::get());
    let mut batch = FlatBatch::new();
    let arms = BannerArms::plain(DyeColor::Red);
    let how = (leans, standing);
    let drawn =
      push_banner(&mut batch, &models, arms, how, |p| p, banner_light);
    assert_eq!(drawn as usize, 2 * batch.faces().len());
    batch.faces().to_vec()
  }

  /// The faces of the cloth among `faces`.
  fn cloth(faces: &[SkinFace]) -> Vec<SkinFace> {
    let is = |f: &&SkinFace| f.key == SkinKey::Arms;
    faces.iter().filter(is).copied().collect()
  }

  #[test]
  fn r652_a_banner_is_a_pole_a_bar_and_a_cloth_of_strips() {
    let lean = sway(0.0, BlockPos::new(0, 64, 0), 1.0);
    assert_eq!(faces(&lean, true).len(), 6 + 6 + 4 * 4 + 2);
    // Far away the cloth is one box, and on a wall there is no pole.
    assert_eq!(faces(&STILL, false).len(), 6 + 6);
    // The front of the still cloth is 20 by 40 units of its picture and
    // hangs before the bar.
    let still = cloth(&faces(&STILL, true));
    let front = still.iter().find(|f| f.rect == (1, 1, 20, 40));
    let front = front.expect("the front of the cloth");
    assert!(front.corners.iter().all(|p| (p.z - 2.0).abs() < 1e-12));
    assert_eq!(front.corners[0], Vec3::new(-10.0, 44.0, 2.0));
    assert_eq!(front.corners[2], Vec3::new(10.0, 4.0, 2.0));
  }

  #[test]
  fn r652_the_strips_join_and_show_the_picture_from_top_to_bottom() {
    let lean = [0.02, 0.03, 0.05, 0.07];
    let all = cloth(&faces(&lean, true));
    let mut fronts: Vec<&SkinFace> =
      all.iter().filter(|f| f.rect.0 == 1 && f.rect.3 == 10).collect();
    fronts.sort_by_key(|f| f.rect.1);
    let rows: Vec<u32> = fronts.iter().map(|f| f.rect.1).collect();
    assert_eq!(rows, [1, 11, 21, 31]);
    for pair in fronts.windows(2) {
      assert_eq!(pair[0].corners[3], pair[1].corners[0], "no gap");
      assert_eq!(pair[0].corners[2], pair[1].corners[1], "no gap");
    }
    // Each strip keeps its length, and the cloth leans to the front.
    for strip in &fronts {
      let long = (strip.corners[3] - strip.corners[0]).length();
      assert!((long - 10.0).abs() < 1e-9);
      assert!(strip.corners[3].z > strip.corners[0].z);
    }
  }

  #[test]
  fn r652_the_cloth_swings_a_little_and_never_into_its_pole() {
    let at = BlockPos::new(3, 70, -9);
    let most = LEAN_DEG.to_radians();
    let (mut low, mut high) = (f64::MAX, f64::MIN);
    for tick in 0..200 {
      let lean = sway(f64::from(tick), at, 1.0);
      for (strip, angle) in lean.iter().enumerate() {
        let share = (strip + 1) as f64 / 4.0;
        assert!((0.0..=most * share + 1e-12).contains(angle));
      }
      low = low.min(lean[3]);
      high = high.max(lean[3]);
    }
    assert!(high > 0.99 * most, "4 degrees at the lower edge");
    assert!(low < 0.11 * most, "and back again");
    // One swing takes 5 seconds, and the wind makes it wider.
    let near = |a: [f64; 4], b: [f64; 4], by: f64| {
      a.iter().zip(b).all(|(a, b)| (a * by - b).abs() < 1e-9)
    };
    let now = sway(7.0, at, 1.0);
    assert!(near(now, sway(107.0, at, 1.0), 1.0));
    assert!(near(now, sway(7.0, at, 2.0), 2.0), "twice as far in a storm");
    assert!(near(now, sway(7.0, at, 0.0), 0.0), "still without any air");
  }

  #[test]
  fn r652_the_strips_and_two_neighbours_do_not_swing_alike() {
    let of = |x: i32| sway(12.0, BlockPos::new(x, 70, 0), 1.0);
    let (one, other) = (of(0), of(1));
    assert!((one[3] - other[3]).abs() > 0.005, "{one:?} {other:?}");
    // The top strip is ahead: it is at its widest before the lowest is.
    let widest = |strip: usize| {
      (0..1000)
        .map(|t| f64::from(t) / 10.0)
        .max_by(|a, b| {
          let at = BlockPos::new(0, 0, 0);
          let lean = |t: f64| sway(t, at, 1.0)[strip];
          lean(*a).total_cmp(&lean(*b))
        })
        .expect("a thousand times")
    };
    let behind = (widest(3) - widest(0)).rem_euclid(SWING_TICKS);
    assert!((behind - 27.0).abs() < 0.2, "{behind} ticks behind");
  }

  #[test]
  fn r652_a_leaning_strip_is_lighter_and_no_face_is_too_light() {
    let still = cloth(&faces(&STILL, true));
    let leaning = cloth(&faces(&[0.0, 0.0, 0.0, 0.1], true));
    let front = |all: &[SkinFace], row: u32| {
      let found = all.iter().find(|f| f.rect.0 == 1 && f.rect.1 == row);
      found.expect("a front").light
    };
    assert!((front(&still, 1) - 0.8).abs() < 1e-6, "as a wall");
    assert!((front(&leaning, 1) - 0.8).abs() < 1e-6);
    assert!(front(&leaning, 31) > 0.85, "the fold is seen");
    assert!(leaning.iter().all(|f| (0.4..=1.0).contains(&f.light)));
  }
}
