//! The models of the baby animals: the boxes that the baby sheets of the
//! resource pack are drawn for (R571).
//!
//! The size and the net of every box are read off the sheets of the
//! Faithful pack, which are twice the layout: the nets of the boxes below
//! cover every painted texel of each sheet but those of the armadillo's
//! ball. Where each box stands is our own fit (APPROX), as for the grown
//! animals (R557).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MobKind;

use crate::creature_model::ModelBox;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width and the height in units of the sheet of a lamb's wool, which
/// is laid out as the lamb's own sheet.
pub(crate) const BABY_WOOL_SHEET: (u32, u32) = (64, 32);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Four legs of `size`, each with a net of its own: the front pair, then
/// the hind pair, each `x` from the middle and `z` from it to the front or
/// to the back. The legs across from one another move together. Which net
/// belongs to which leg is our choice (APPROX).
fn four_legs(
  nets: [(u32, u32); 4],
  size: [u32; 3],
  x: f64,
  z: f64,
) -> [ModelBox; 4] {
  [
    ModelBox::leg(nets[0], size, -x, z, 1.0),
    ModelBox::leg(nets[1], size, x, z, -1.0),
    ModelBox::leg(nets[2], size, -x, -z, -1.0),
    ModelBox::leg(nets[3], size, x, -z, 1.0),
  ]
}

/// The legs of a lamb, which its wool covers too.
fn lamb_legs() -> [ModelBox; 4] {
  four_legs([(24, 5), (24, 12), (0, 23), (8, 23)], [2, 5, 2], 2.0, 3.5)
}

/// The width and the height in units of the baby sheet of `kind`, or None
/// for a kind whose baby has no model of its own.
pub(crate) fn baby_sheet(kind: MobKind) -> Option<(u32, u32)> {
  match kind {
    MobKind::Chicken => Some((16, 16)),
    MobKind::Pig
    | MobKind::Wolf
    | MobKind::Cat
    | MobKind::Rabbit
    | MobKind::Fox => Some((32, 32)),
    MobKind::Sheep => Some((64, 32)),
    MobKind::Cow
    | MobKind::Mooshroom
    | MobKind::Villager
    | MobKind::Horse
    | MobKind::Armadillo
    | MobKind::Llama
    | MobKind::Camel => Some((64, 64)),
    MobKind::Zombie
    | MobKind::Skeleton
    | MobKind::WitherSkeleton
    | MobKind::Creeper
    | MobKind::Vex
    | MobKind::IronGolem
    | MobKind::ZombieVillager
    | MobKind::Witch => None,
  }
}

/// The boxes of a baby of `kind`, with the nets of its baby sheet, or None
/// for a kind whose baby has no model of its own: such a baby is the grown
/// creature made small (R448).
pub(crate) fn baby_boxes(kind: MobKind) -> Option<Vec<ModelBox>> {
  let mut model: Vec<ModelBox> = Vec::new();
  match kind {
    MobKind::Pig => {
      let nets = [(0, 0), (23, 0), (0, 4), (23, 4)];
      model.extend(four_legs(nets, [2, 2, 2], 2.5, 3.5));
      model.push(ModelBox::on((0, 0), [7, 6, 9], 0.0, 2.0, 0.0));
      model.push(ModelBox::on((0, 15), [7, 6, 6], 0.0, 3.0, 6.5));
      model.push(ModelBox::on((6, 27), [3, 2, 1], 0.0, 4.0, 10.0));
    }
    // The baby sheets of a mooshroom are laid out as the calf's (R596).
    MobKind::Cow | MobKind::Mooshroom => {
      let nets = [(22, 18), (34, 18), (22, 27), (34, 27)];
      model.extend(four_legs(nets, [3, 6, 3], 2.5, 4.5));
      model.push(ModelBox::on((0, 0), [8, 6, 12], 0.0, 6.0, 0.0));
      model.push(ModelBox::on((0, 18), [6, 6, 5], 0.0, 8.0, 8.0));
      model.push(ModelBox::on((12, 29), [4, 3, 1], 0.0, 8.0, 11.0));
      model.push(ModelBox::on((4, 29), [1, 2, 1], -3.5, 13.0, 8.0));
      model.push(ModelBox::on((8, 29), [1, 2, 1], 3.5, 13.0, 8.0));
    }
    MobKind::Sheep => {
      model.extend(lamb_legs());
      model.push(ModelBox::on((0, 10), [6, 4, 9], 0.0, 5.0, 0.0));
      model.push(ModelBox::on((0, 0), [5, 5, 5], 0.0, 7.0, 6.0));
    }
    MobKind::Chicken => {
      // The legs, the feet and the wings are single faces: a box with no
      // depth, no height or no width takes one painted face of the sheet,
      // and the face behind it is clear. Both feet take the one foot whose
      // net lies inside the sheet (APPROX: the other is its mirror), and
      // each swings with its leg, about the top of the leg.
      model.push(ModelBox::leg((1, 0), [1, 2, 0], -1.0, 0.0, 1.0));
      model.push(ModelBox::leg((1, 0), [1, 2, 0], 1.0, 0.0, -1.0));
      for (x, phase) in [(-1.0, 1.0), (1.0, -1.0)] {
        let foot = ModelBox::on((0, 2), [1, 0, 2], x, 0.1, 0.5);
        model.push(foot.swinging(phase, 2.0, 0.0));
      }
      model.push(ModelBox::on((0, 0), [4, 4, 4], 0.0, 2.0, 0.0));
      model.push(ModelBox::on((10, 8), [2, 1, 1], 0.0, 3.5, 2.5));
      model.push(ModelBox::on((6, 7), [0, 2, 1], -2.05, 3.0, 0.0));
      model.push(ModelBox::on((8, 7), [0, 2, 1], 2.05, 3.0, 0.0));
    }
    MobKind::Villager => {
      model.push(ModelBox::leg((0, 23), [2, 3, 2], -1.0, 0.0, 1.0));
      model.push(ModelBox::leg((8, 23), [2, 3, 2], 1.0, 0.0, -1.0));
      model.push(ModelBox::on((0, 15), [4, 5, 3], 0.0, 3.0, 0.0));
      model.push(ModelBox::on((0, 0), [8, 8, 7], 0.0, 8.0, 0.0));
      model.push(ModelBox::on((23, 0), [2, 2, 1], 0.0, 9.0, 4.0));
      // The arms are folded in front, with the hands between them, as
      // those of the grown villager are.
      let folded = [
        ModelBox::on((16, 15), [2, 4, 2], -3.0, 4.0, 0.0),
        ModelBox::on((36, 15), [2, 4, 2], 3.0, 4.0, 0.0),
        ModelBox::on((24, 17), [4, 2, 2], 0.0, 4.0, 0.0),
      ];
      model.extend(folded.map(|b| b.turned(-0.75, 7.5, 0.0)));
    }
    MobKind::Wolf => {
      let nets = [(0, 0), (20, 0), (0, 22), (8, 22)];
      model.extend(four_legs(nets, [2, 3, 2], 2.0, 3.0));
      model.push(ModelBox::on((0, 0), [6, 4, 8], 0.0, 3.0, 0.0));
      model.push(ModelBox::on((0, 12), [6, 5, 5], 0.0, 5.0, 5.5));
      model.push(ModelBox::on((17, 12), [3, 2, 2], 0.0, 5.0, 9.0));
      model.push(ModelBox::on((0, 5), [2, 2, 1], -2.0, 10.0, 5.5));
      model.push(ModelBox::on((20, 5), [2, 2, 1], 2.0, 10.0, 5.5));
      let tail = ModelBox::on((22, 16), [2, 6, 2], 0.0, 0.5, -4.5);
      model.push(tail.turned(0.9, 6.5, -4.5));
    }
    MobKind::Cat => {
      let nets = [(12, 18), (18, 18), (12, 22), (18, 22)];
      model.extend(four_legs(nets, [1, 2, 2], 1.5, 2.5));
      model.push(ModelBox::on((0, 8), [4, 3, 7], 0.0, 2.0, 0.0));
      model.push(ModelBox::on((0, 0), [5, 4, 4], 0.0, 3.5, 5.0));
      model.push(ModelBox::on((18, 3), [3, 2, 1], 0.0, 3.5, 7.5));
      model.push(ModelBox::on((18, 0), [1, 1, 2], -1.5, 7.5, 5.0));
      model.push(ModelBox::on((24, 0), [1, 1, 2], 1.5, 7.5, 5.0));
      let tail = ModelBox::on((0, 18), [1, 1, 5], 0.0, 4.0, -6.0);
      model.push(tail.turned(0.6, 4.5, -3.5));
    }
    MobKind::Horse => {
      let nets = [(0, 34), (12, 34), (0, 46), (12, 46)];
      model.extend(four_legs(nets, [3, 9, 3], 2.5, 5.5));
      model.push(ModelBox::on((0, 13), [8, 7, 14], 0.0, 9.0, 0.0));
      // The neck, the head and the ears lean forward together.
      let top = [
        ModelBox::on((30, 0), [4, 8, 4], 0.0, 14.0, 5.0),
        ModelBox::on((0, 0), [6, 4, 9], 0.0, 20.0, 7.5),
        ModelBox::on((0, 0), [2, 3, 1], -2.0, 24.0, 4.0),
        ModelBox::on((0, 4), [2, 3, 1], 2.0, 24.0, 4.0),
      ];
      model.extend(top.map(|b| b.turned(0.4, 15.0, 5.0)));
      let tail = ModelBox::on((24, 34), [3, 3, 8], 0.0, 12.0, -11.0);
      model.push(tail.turned(-0.9, 13.5, -7.0));
    }
    MobKind::Rabbit => {
      model.push(ModelBox::leg((14, 8), [1, 3, 1], -1.5, 2.0, 1.0));
      model.push(ModelBox::leg((18, 8), [1, 3, 1], 1.5, 2.0, -1.0));
      model.push(ModelBox::leg((0, 17), [2, 1, 3], -2.0, -1.5, -0.5));
      model.push(ModelBox::leg((10, 17), [2, 1, 3], 2.0, -1.5, 0.5));
      model.push(ModelBox::on((0, 8), [4, 3, 6], 0.0, 1.0, 0.0));
      model.push(ModelBox::on((0, 0), [5, 4, 4], 0.0, 3.0, 3.5));
      model.push(ModelBox::on((18, 0), [2, 4, 1], -1.3, 7.0, 3.5));
      model.push(ModelBox::on((24, 0), [2, 4, 1], 1.3, 7.0, 3.5));
      model.push(ModelBox::on((0, 21), [3, 3, 3], 0.0, 1.5, -4.0));
    }
    MobKind::Fox => {
      // The sheet has two leg nets: one for each side.
      let nets = [(22, 0), (22, 4), (22, 0), (22, 4)];
      model.extend(four_legs(nets, [2, 2, 2], 1.5, 2.0));
      model.push(ModelBox::on((0, 10), [5, 4, 6], 0.0, 2.0, 0.0));
      model.push(ModelBox::on((0, 0), [6, 5, 5], 0.0, 3.0, 5.0));
      model.push(ModelBox::on((18, 20), [2, 2, 2], 0.0, 3.0, 8.5));
      model.push(ModelBox::on((22, 8), [2, 2, 1], -2.0, 8.0, 5.0));
      model.push(ModelBox::on((22, 11), [2, 2, 1], 2.0, 8.0, 5.0));
      model.push(ModelBox::on((0, 20), [3, 3, 6], 0.0, 2.5, -6.0));
    }
    MobKind::Armadillo => {
      let nets = [(24, 0), (24, 4), (20, 23), (20, 27)];
      model.extend(four_legs(nets, [2, 2, 2], 1.5, 2.0));
      model.push(ModelBox::on((0, 11), [5, 4, 6], 0.0, 1.5, 0.0));
      let shell = ModelBox::on((0, 0), [5, 4, 7], 0.0, 1.5, 0.0);
      model.push(shell.grown(0.3));
      model.push(ModelBox::on((20, 17), [2, 2, 4], 0.0, 2.0, 4.5));
      // The ears are single faces in front of the shell.
      model.push(ModelBox::on((24, 8), [2, 3, 0], -1.5, 3.5, 4.0));
      model.push(ModelBox::on((28, 8), [2, 3, 0], 1.5, 3.5, 4.0));
      let tail = ModelBox::on((22, 11), [1, 1, 4], 0.0, 2.0, -5.0);
      model.push(tail.turned(-0.4, 2.5, -3.0));
    }
    MobKind::Llama => {
      let nets = [(0, 34), (12, 34), (0, 45), (12, 45)];
      model.extend(four_legs(nets, [3, 8, 3], 2.5, 5.0));
      model.push(ModelBox::on((0, 15), [8, 6, 13], 0.0, 8.0, 0.0));
      model.push(ModelBox::on((0, 0), [6, 11, 4], 0.0, 10.0, 6.0));
      model.push(ModelBox::on((0, 15), [3, 3, 3], 0.0, 17.0, 9.5));
      model.push(ModelBox::on((20, 0), [2, 2, 2], -2.0, 21.0, 6.0));
      model.push(ModelBox::on((20, 4), [2, 2, 2], 2.0, 21.0, 6.0));
    }
    MobKind::Camel => {
      let nets = [(36, 14), (48, 14), (0, 38), (12, 38)];
      model.extend(four_legs(nets, [3, 13, 3], 3.0, 6.5));
      model.push(ModelBox::on((0, 14), [9, 8, 16], 0.0, 13.0, 0.0));
      // The hump, then the neck with the head, whose eyes are on its
      // sides, and the muzzle in front of it.
      model.push(ModelBox::on((20, 0), [5, 5, 7], 0.0, 20.0, -0.5));
      model.push(ModelBox::on((0, 0), [5, 9, 5], 0.0, 17.0, 9.0));
      model.push(ModelBox::on((0, 14), [5, 4, 3], 0.0, 21.0, 13.0));
      model.push(ModelBox::on((37, 0), [3, 1, 2], -3.5, 25.0, 8.0));
      model.push(ModelBox::on((47, 0), [3, 1, 2], 3.5, 25.0, 8.0));
      model.push(ModelBox::on((53, 38), [3, 9, 0], 0.0, 11.0, -8.05));
    }
    MobKind::Zombie
    | MobKind::Skeleton
    | MobKind::WitherSkeleton
    | MobKind::Creeper
    | MobKind::Vex
    | MobKind::IronGolem
    | MobKind::ZombieVillager
    | MobKind::Witch => return None,
  }
  Some(model)
}

/// The boxes of a lamb's wool over its body, with the nets of the wool's
/// own sheet, which is laid out as the lamb's. The wool covers the upper
/// three units of each leg, and how far it stands off is ours (APPROX).
pub(crate) fn baby_wool_boxes() -> Vec<ModelBox> {
  let mut wool: Vec<ModelBox> = lamb_legs()
    .into_iter()
    .map(|leg| leg.upper(3).grown(0.3))
    .collect();
  wool.push(ModelBox::on((0, 10), [6, 4, 9], 0.0, 5.0, 0.0).grown(0.5));
  wool.push(ModelBox::on((0, 0), [5, 5, 5], 0.0, 7.0, 6.0).grown(0.4));
  wool
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::creature_model::{creature_boxes, pose, PosedBox};
  use haiku_core::Vec3;

  /// The corners of `posed` after its turn.
  fn corners((aabb, pivot, pitch): PosedBox) -> Vec<Vec3> {
    let (s, c) = pitch.sin_cos();
    let mut out = Vec::new();
    for x in [aabb.min.x, aabb.max.x] {
      for y in [aabb.min.y, aabb.max.y] {
        for z in [aabb.min.z, aabb.max.z] {
          let p = Vec3::new(x, y, z) - pivot;
          let turned = Vec3::new(p.x, p.y * c - p.z * s, p.y * s + p.z * c);
          out.push(turned + pivot);
        }
      }
    }
    out
  }

  /// The lowest and the highest point of `model` standing still, in
  /// blocks at its full size.
  fn span(model: &[ModelBox]) -> (f64, f64) {
    let ys: Vec<f64> = pose(model, 1.0, 0.0)
      .into_iter()
      .flat_map(corners)
      .map(|p| p.y)
      .collect();
    (
      ys.iter().copied().fold(f64::MAX, f64::min),
      ys.iter().copied().fold(f64::MIN, f64::max),
    )
  }

  #[test]
  fn r571_every_friendly_kind_has_a_baby_model_and_no_other_kind() {
    // R576: the three kinds of the villagers' dangers have a grown model
    // and no baby model. The golem and the witch have no young, and the
    // child of a zombie villager is the grown one made small. The pack has
    // a picture of it (zombie_villager_baby.png), which is not used yet.
    let no_baby =
      [MobKind::IronGolem, MobKind::ZombieVillager, MobKind::Witch];
    for kind in MobKind::ALL {
      let friendly =
        creature_boxes(kind).is_some() && !no_baby.contains(&kind);
      assert_eq!(baby_boxes(kind).is_some(), friendly, "{kind:?}");
      assert_eq!(baby_sheet(kind).is_some(), friendly, "{kind:?}");
    }
  }

  #[test]
  fn r571_every_baby_net_lies_inside_its_sheet() {
    for kind in MobKind::ALL {
      let (Some(model), Some((wide, high))) =
        (baby_boxes(kind), baby_sheet(kind))
      else {
        continue;
      };
      for b in model {
        let [w, h, d] = b.size;
        let right = b.net.0 + 2 * (w + d);
        let low = b.net.1 + h + d;
        assert!(right <= wide && low <= high, "{kind:?} {b:?}");
      }
    }
    let (wide, high) = BABY_WOOL_SHEET;
    for b in baby_wool_boxes() {
      let [w, h, d] = b.size;
      assert!(b.net.0 + 2 * (w + d) <= wide, "wool {b:?}");
      assert!(b.net.1 + h + d <= high, "wool {b:?}");
    }
  }

  #[test]
  fn r571_every_baby_stands_on_the_ground_below_its_grown_form() {
    for kind in MobKind::ALL {
      let (Some(baby), Some(grown)) =
        (baby_boxes(kind), creature_boxes(kind))
      else {
        continue;
      };
      let (low, high) = span(&baby);
      let (_, full) = span(&grown);
      assert!(low.abs() < 1e-9, "a baby {kind:?} stands at {low}");
      let share = high / full;
      assert!((0.3..0.85).contains(&share), "{kind:?}: {share} of grown");
    }
  }

  #[test]
  fn r571_the_feet_of_a_chick_swing_with_its_legs() {
    let chick = baby_boxes(MobKind::Chicken).expect("a chick has a model");
    // The two legs come first, then the foot of each in the same order.
    assert!(chick[2..4].iter().all(|b| b.net == (0, 2)), "the feet");
    let posed = pose(&chick, 1.0, 0.4);
    let (legs, rest) = posed.split_at(2);
    for (&(_, hip, turn), &(_, axis, pitch)) in legs.iter().zip(rest) {
      assert_eq!((axis, pitch), (hip, turn), "a foot leaves its leg");
      assert_eq!(turn.abs(), 0.4, "a leg does not swing");
    }
  }

  #[test]
  fn r571_the_wool_of_a_lamb_covers_its_body_and_the_top_of_its_legs() {
    let lamb = baby_boxes(MobKind::Sheep).expect("a lamb has a model");
    let wool = baby_wool_boxes();
    assert_eq!(wool.len(), lamb.len());
    let bare = pose(&lamb, 1.0, 0.0);
    let woolly = pose(&wool, 1.0, 0.0);
    for (index, (skin, coat)) in bare.iter().zip(&woolly).enumerate() {
      let (skin, coat) = (skin.0, coat.0);
      // The wool stands off the box under it on its sides and on top.
      assert!(coat.max.y > skin.max.y, "box {index}");
      assert!(coat.min.x < skin.min.x, "box {index}");
      assert!(coat.max.z > skin.max.z, "box {index}");
    }
    // The legs come first, and their wool ends above the ground.
    for (leg, coat) in lamb.iter().zip(&woolly).take(4) {
      assert!(leg.is_leg());
      let low = coat.0.min.y;
      assert!(low > 0.05, "the wool of a leg reaches down to {low}");
    }
  }
}
