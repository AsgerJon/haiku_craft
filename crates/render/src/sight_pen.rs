//! SightPen: what the crystals, the figures and the fireballs are recorded
//! with (docs/dragon_design.md, 6.2; R641).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Placement, Rgb, Vec3};

use crate::dragon_net::Rect;
use crate::entity_model::{light, EntityModel};
use crate::fight_pictures::sheet_of;
use crate::flat_batch::FlatBatch;
use crate::net_piece::NetPiece;
use crate::skin_face::SkinFace;
use crate::skin_key::SkinKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The length below which a side has no way that it faces (structural).
const FLAT: f64 = 1e-12;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Records the parts of one figure into a batch, for an eye that is known.
///
/// Two kinds of parts go into it. Those with a picture (`piece`, `face`)
/// are darkened afterwards by the light of the frame. Those of one colour
/// (`plate`, `front`) shine by themselves and keep the colour they are
/// given. Both ways of drawing read
/// the same batch, so both show the same.
pub(crate) struct SightPen<'a> {
  /// What is recorded into.
  batch: &'a mut FlatBatch,
  /// Where the eye is.
  eye: Vec3,
  /// How much nearer to the eye everything is drawn, 1 for not at all.
  nearer: f64,
  /// The picture.
  key: SkinKey,
  /// The texels of the picture to a unit of its sheet.
  fine: u32,
  /// What is laid over each texel from now on, and how much of it.
  pub(crate) overlay: Option<(Rgb, f32)>,
  /// Whether the sides of a piece that look away are recorded too, since
  /// one sees them through the holes of the others.
  pub(crate) see_through: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> SightPen<'a> {
  /// A pen for the picture `key` of `models` and an eye at `eye`.
  ///
  /// # Panics
  ///
  /// When `key` is no picture of the story of the dragon.
  pub(crate) fn new(
    batch: &'a mut FlatBatch,
    models: &EntityModel,
    key: SkinKey,
    eye: Vec3,
  ) -> SightPen<'a> {
    SightPen {
      batch,
      eye,
      nearer: 1.0,
      key,
      fine: models.skin_size(key).0 / sheet_of(key).0,
      overlay: None,
      see_through: false,
    }
  }

  /// This pen for a figure whose middle is `at`. Is that farther from the
  /// eye than `near` blocks, all its corners are drawn nearer by one factor:
  /// the same picture, before the fog.
  pub(crate) fn within(mut self, at: Vec3, near: f64) -> SightPen<'a> {
    let far = (at - self.eye).length();
    self.nearer = if far > near { near / far } else { 1.0 };
    self
  }

  /// The place in the batch from which `darken_since` can start.
  pub(crate) fn mark(&self) -> (usize, usize) {
    self.batch.mark()
  }

  /// Darkens what was recorded since `mark` by the light `lit`.
  ///
  /// # Panics
  ///
  /// As `FlatBatch::darken_since`.
  pub(crate) fn darken_since(&mut self, mark: (usize, usize), lit: Rgb) {
    self.batch.darken_since(mark, lit);
  }

  /// Records the sides of `piece` that face the eye, or all of them for a
  /// pen that sees through.
  ///
  /// # Panics
  ///
  /// When the piece leaves its net.
  pub(crate) fn piece(&mut self, piece: &NetPiece) {
    let middle = piece.middle();
    for (corners, rect) in piece.sides() {
      let from = (corners[0] + corners[2]) * 0.5 - middle;
      let Some(out) = facing(corners, from) else {
        continue;
      };
      if self.see_through || self.is_before(corners, out) {
        self.face(corners, rect, light(out));
      }
    }
  }

  /// Records one face that is seen from both sides, with the rectangle
  /// `rect` of the sheet, `bright` of 1. `corners` begin at the top left of
  /// the texels and go round by the top right.
  pub(crate) fn face(
    &mut self,
    corners: [Vec3; 4],
    rect: Rect,
    bright: f32,
  ) {
    let ((u, v, wide, high), fine) = (rect, self.fine);
    let corners = self.drawn(corners);
    self.batch.push_face(SkinFace {
      corners,
      rect: (u * fine, v * fine, wide * fine, high * fine),
      key: self.key,
      light: bright,
      overlay: self.overlay,
      tint: None,
      glint: None,
    });
  }

  /// Records a flat plate in `colour`, seen from both sides. `corners` go
  /// round it.
  pub(crate) fn plate(&mut self, corners: [Vec3; 4], colour: Rgb) {
    let [a, b, c, d] = self.drawn(corners);
    self.batch.push_triangle([a, b, c], colour);
    self.batch.push_triangle([a, c, d], colour);
  }

  /// Records a plate across the way that `joint` looks, `z` ahead of it,
  /// from the first to the second of `x` to its left and of `y` up.
  pub(crate) fn front(
    &mut self,
    joint: &Placement,
    x: (f64, f64),
    y: (f64, f64),
    z: f64,
    colour: Rgb,
  ) {
    let at = |left: f64, up: f64| joint.at(Vec3::new(left, up, z));
    let corners = [at(x.0, y.1), at(x.1, y.1), at(x.1, y.0), at(x.0, y.0)];
    self.plate(corners, colour);
  }

  /// Whether the eye lies on the side of the face `corners` that `out`
  /// points to.
  fn is_before(&self, corners: [Vec3; 4], out: Vec3) -> bool {
    let middle = (corners[0] + corners[2]) * 0.5;
    out.dot(self.eye - middle) > 0.0
  }

  /// Where the corners are drawn.
  fn drawn(&self, corners: [Vec3; 4]) -> [Vec3; 4] {
    corners.map(|corner| self.eye + (corner - self.eye) * self.nearer)
  }
}

/// The unit vector across the face `corners` on the side that `toward`
/// points to, or None for a face without an area.
fn facing(corners: [Vec3; 4], toward: Vec3) -> Option<Vec3> {
  let [a, b, _, d] = corners;
  let across = (b - a).cross(d - a);
  let length = across.length();
  if length < FLAT {
    return None;
  }
  let sign = if across.dot(toward) < 0.0 { -1.0 } else { 1.0 };
  Some(across * (sign / length))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::Content;

  use super::*;
  use crate::dragon_net::DragonNet;

  /// A joint at the origin that looks south, with units of one block.
  fn joint() -> Placement {
    let south = Vec3::new(0.0, 0.0, 1.0);
    Placement::facing(Vec3::ZERO, south, 0.0, 1.0)
  }

  /// A box of 16 blocks round the origin.
  fn cube() -> NetPiece {
    let net = DragonNet::new((64, 0), [16, 16, 16]);
    NetPiece::whole(&joint(), net, [-8.0, -8.0, -8.0])
  }

  #[test]
  fn r641_a_side_that_looks_away_is_left_out() {
    let models = EntityModel::new(Content::get());
    let mut batch = FlatBatch::new();
    let eye = Vec3::new(1.0, 0.0, 40.0);
    let mut pen = SightPen::new(&mut batch, &models, SkinKey::Crystal, eye);
    pen.piece(&cube());
    assert_eq!(pen.mark(), (0, 1), "the front alone");
    pen.see_through = true;
    pen.piece(&cube());
    assert_eq!(pen.mark(), (0, 7), "all six");
    let gold = Rgb::from_hex(0xFF_D0_40);
    pen.front(&joint(), (-1.0, 1.0), (-2.0, 2.0), 3.0, gold);
    assert_eq!(pen.mark(), (2, 7), "a plate is two triangles");
    let front = batch.faces()[0];
    // Its texels are those of the front of the box.
    assert_eq!(front.rect, (80, 16, 16, 16));
    assert!(front.corners.iter().all(|c| c.z == 8.0));
    assert!(batch.triangles().iter().all(|t| t.colour == gold));
    assert!(batch
      .triangles()
      .iter()
      .flat_map(|t| t.corners)
      .all(|c| c.z == 3.0));
  }

  #[test]
  fn r641_what_is_far_is_drawn_nearer_and_looks_the_same() {
    let models = EntityModel::new(Content::get());
    let eye = Vec3::new(3.0, 5.0, 300.0);
    let drawn = |near: f64| {
      let mut batch = FlatBatch::new();
      let key = SkinKey::Crystal;
      SightPen::new(&mut batch, &models, key, eye)
        .within(Vec3::ZERO, near)
        .piece(&cube());
      batch.faces()[0]
    };
    let (there, here) = (drawn(1000.0), drawn(100.0));
    assert_eq!(there.light, here.light);
    let far = eye.length();
    for (a, b) in there.corners.into_iter().zip(here.corners) {
      let (a, b) = (a - eye, b - eye);
      assert!((a * (100.0 / far) - b).length() < 1e-9, "{a:?} {b:?}");
    }
  }
}
