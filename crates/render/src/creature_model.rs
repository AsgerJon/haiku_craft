//! The models of the friendly creatures, and of the iron golem, the zombie
//! villager and the witch (R576): the boxes that their pictures in the
//! resource pack are drawn for (R557).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MobKind;
use haiku_core::{Aabb, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// A quarter turn, which lays a box on its front: the top of its picture
/// then looks forward and its front down, as the bodies of most animals
/// are drawn.
const LYING: f64 = std::f64::consts::FRAC_PI_2;

/// The side of a model unit in blocks: 16 units make a block, as 16 texels
/// of the sheets do.
const UNIT: f64 = 1.0 / 16.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How a box moves.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Joint {
  /// It keeps its pose.
  Still,
  /// A leg, which swings with this share of the walk's swing from its top.
  Leg(f64),
}

/// One box of a creature.
///
/// The size is the one of the box's net in the sheet, read off the
/// picture. The place is our own fit (APPROX): no document gives one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ModelBox {
  /// The top-left corner of the box's net in the sheet, in units.
  pub(crate) net: (u32, u32),
  /// The width, height and depth of the box in the sheet, in units.
  pub(crate) size: [u32; 3],
  /// The middle of the box, before it is turned: to the creature's left,
  /// up from the ground, and forward, in units.
  middle: [f64; 3],
  /// How far the box stands off its size on every side, in units.
  grow: f64,
  /// The turn about the axis from side to side, in radians: a positive one
  /// brings the top forward.
  pitch: f64,
  /// The height and the forward place of the axis of that turn, in units.
  axis: (f64, f64),
  /// How the box moves.
  joint: Joint,
}

/// A box in model space with the pivot and the pitch of its turn.
pub(crate) type PosedBox = (Aabb, Vec3, f64);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ModelBox {
  /// An upright box of the net at `net`, with its low middle at (`x`, `y`,
  /// `z`).
  pub(crate) fn on(
    net: (u32, u32),
    size: [u32; 3],
    x: f64,
    y: f64,
    z: f64,
  ) -> Self {
    let middle = [x, y + 0.5 * f64::from(size[1]), z];
    ModelBox {
      net,
      size,
      middle,
      grow: 0.0,
      pitch: 0.0,
      axis: (middle[1], middle[2]),
      joint: Joint::Still,
    }
  }

  /// A box that lies on its front: its height runs from back to front and
  /// its depth from the ground up. Its low middle is at (0, `y`, `z`).
  pub(crate) fn lying(
    net: (u32, u32),
    size: [u32; 3],
    y: f64,
    z: f64,
  ) -> Self {
    let middle = [0.0, y + 0.5 * f64::from(size[2]), z];
    ModelBox {
      middle,
      pitch: LYING,
      axis: (middle[1], middle[2]),
      ..ModelBox::on(net, size, 0.0, y, z)
    }
  }

  /// A leg standing on the ground that swings with `phase`.
  pub(crate) fn leg(
    net: (u32, u32),
    size: [u32; 3],
    x: f64,
    z: f64,
    phase: f64,
  ) -> Self {
    ModelBox {
      joint: Joint::Leg(phase),
      axis: (f64::from(size[1]), z),
      ..ModelBox::on(net, size, x, 0.0, z)
    }
  }

  /// The box turned by `pitch` about the axis at (`y`, `z`).
  pub(crate) fn turned(self, pitch: f64, y: f64, z: f64) -> Self {
    ModelBox {
      pitch,
      axis: (y, z),
      ..self
    }
  }

  /// The box grown by `grow` on every side.
  pub(crate) fn grown(self, grow: f64) -> Self {
    ModelBox { grow, ..self }
  }

  /// The upper `height` units of the box as a box of its own with the
  /// same net, turn and joint, as the wool on the upper part of a leg
  /// (R571).
  pub(crate) fn upper(self, height: u32) -> Self {
    let top = self.middle[1] + 0.5 * f64::from(self.size[1]);
    let middle = top - 0.5 * f64::from(height);
    ModelBox {
      size: [self.size[0], height, self.size[2]],
      middle: [self.middle[0], middle, self.middle[2]],
      ..self
    }
  }

  /// The box swinging with `phase` about the axis at (`y`, `z`), as a
  /// foot does with the leg it hangs on (R571).
  pub(crate) fn swinging(self, phase: f64, y: f64, z: f64) -> Self {
    ModelBox {
      joint: Joint::Leg(phase),
      axis: (y, z),
      ..self
    }
  }

  /// Whether the box is a leg.
  pub(crate) fn is_leg(&self) -> bool {
    matches!(self.joint, Joint::Leg(_))
  }

  /// The box in model space, with a unit of `unit` blocks and the walk's
  /// swing at `swing`.
  fn posed(&self, unit: f64, swing: f64) -> PosedBox {
    let [x, y, z] = self.middle.map(|v| v * unit);
    let [w, h, d] =
      self.size.map(|s| (0.5 * f64::from(s) + self.grow) * unit);
    let aabb = Aabb::new(
      Vec3::new(x - w, y - h, z - d),
      Vec3::new(x + w, y + h, z + d),
    );
    let pivot = Vec3::new(x, self.axis.0 * unit, self.axis.1 * unit);
    let pitch = match self.joint {
      Joint::Still => self.pitch,
      Joint::Leg(phase) => self.pitch + phase * swing,
    };
    (aabb, pivot, pitch)
  }
}

/// The boxes `model` of a creature at `scale` of its grown size, with the
/// walk's swing at `swing`.
pub(crate) fn pose(
  model: &[ModelBox],
  scale: f64,
  swing: f64,
) -> Vec<PosedBox> {
  model.iter().map(|b| b.posed(UNIT * scale, swing)).collect()
}

/// The width in units of the sheet of `kind`.
pub(crate) fn sheet_units(kind: MobKind) -> u32 {
  match kind {
    MobKind::Llama | MobKind::Camel | MobKind::IronGolem => 128,
    MobKind::Fox => 48,
    _ => 64,
  }
}

/// The size of a grown creature of `kind` as a share of its model's size
/// in the sheet (APPROX: chosen so that the model fits the box of the
/// roster).
pub(crate) fn model_scale(kind: MobKind) -> f64 {
  match kind {
    MobKind::Villager | MobKind::ZombieVillager | MobKind::Witch => 0.92,
    MobKind::Cat => 0.8,
    MobKind::Rabbit => 0.75,
    _ => 1.0,
  }
}

/// Four legs of the net `net`: the front pair at `front`, the hind pair at
/// `hind`, each `x` from the middle. The legs across from one another move
/// together.
fn legs(
  net: (u32, u32),
  size: [u32; 3],
  x: f64,
  front: f64,
  hind: f64,
) -> [ModelBox; 4] {
  [
    ModelBox::leg(net, size, -x, front, 1.0),
    ModelBox::leg(net, size, x, front, -1.0),
    ModelBox::leg(net, size, -x, hind, -1.0),
    ModelBox::leg(net, size, x, hind, 1.0),
  ]
}

/// The boxes of a creature of `kind`, legs first, or None for a creature
/// that has a model elsewhere.
pub(crate) fn creature_boxes(kind: MobKind) -> Option<Vec<ModelBox>> {
  let mut model: Vec<ModelBox> = Vec::new();
  let pair = |net: (u32, u32), other: (u32, u32), size, x: f64, y, z| {
    [
      ModelBox::on(net, size, -x, y, z),
      ModelBox::on(other, size, x, y, z),
    ]
  };
  match kind {
    MobKind::Pig => {
      model.extend(legs((0, 16), [4, 6, 4], 3.0, 5.0, -6.0));
      model.push(ModelBox::lying((28, 8), [10, 16, 8], 6.0, 0.0));
      model.push(ModelBox::on((0, 0), [8, 8, 8], 0.0, 8.0, 10.0));
      model.push(ModelBox::on((16, 16), [4, 3, 1], 0.0, 9.0, 14.5));
    }
    // The sheets of a mooshroom are laid out as the cow's (R596).
    MobKind::Cow | MobKind::Mooshroom => {
      model.extend(legs((0, 16), [4, 12, 4], 4.0, 6.0, -7.0));
      model.push(ModelBox::lying((18, 4), [12, 18, 10], 12.0, 0.0));
      model.push(ModelBox::lying((52, 0), [4, 6, 1], 11.0, -5.0));
      model.push(ModelBox::on((0, 0), [8, 8, 6], 0.0, 16.0, 11.0));
      model.push(ModelBox::on((1, 33), [6, 3, 1], 0.0, 16.0, 14.5));
      model.extend(pair((22, 0), (22, 0), [1, 3, 1], 4.5, 22.0, 10.5));
    }
    MobKind::Sheep => {
      model.extend(legs((0, 16), [4, 12, 4], 3.0, 5.0, -6.0));
      model.push(ModelBox::lying((28, 8), [8, 16, 6], 12.0, 0.0));
      model.push(ModelBox::on((0, 0), [6, 6, 8], 0.0, 16.0, 10.0));
    }
    MobKind::Chicken => {
      model.push(ModelBox::leg((26, 0), [3, 5, 3], -1.5, 0.5, 1.0));
      model.push(ModelBox::leg((26, 0), [3, 5, 3], 1.5, 0.5, -1.0));
      model.push(ModelBox::lying((0, 9), [6, 8, 6], 5.0, 0.0));
      model.push(ModelBox::on((0, 0), [4, 6, 3], 0.0, 9.0, 4.5));
      model.push(ModelBox::on((14, 0), [4, 2, 2], 0.0, 11.0, 7.0));
      model.push(ModelBox::on((14, 4), [2, 2, 2], 0.0, 9.0, 6.0));
      model.extend(pair((24, 13), (24, 13), [1, 4, 6], 3.5, 7.0, 0.0));
    }
    // The witch has the body and the clothes of the villager that it was,
    // and a hat on top (R576).
    MobKind::Villager | MobKind::Witch => {
      model.push(ModelBox::leg((0, 22), [4, 12, 4], -2.0, 0.0, 1.0));
      model.push(ModelBox::leg((0, 22), [4, 12, 4], 2.0, 0.0, -1.0));
      model.push(ModelBox::on((16, 20), [8, 12, 6], 0.0, 12.0, 0.0));
      let robe = ModelBox::on((0, 38), [8, 20, 6], 0.0, 4.0, 0.0);
      model.push(robe.grown(0.5));
      model.push(ModelBox::on((0, 0), [8, 10, 8], 0.0, 24.0, 0.0));
      model.push(ModelBox::on((24, 0), [2, 4, 2], 0.0, 23.0, 5.0));
      // The arms are folded in front: the two sleeves and the hands
      // between them.
      for arm in pair((44, 22), (44, 22), [4, 8, 4], 6.0, 15.0, 0.0) {
        model.push(arm.turned(-0.75, 22.0, 0.0));
      }
      let hands = ModelBox::on((40, 38), [8, 4, 4], 0.0, 15.0, 0.0);
      model.push(hands.turned(-0.75, 22.0, 0.0));
      if kind == MobKind::Witch {
        // The brim of the hat, and its three pieces, each narrower.
        model.push(ModelBox::on((0, 64), [10, 2, 10], 0.0, 33.0, 0.0));
        model.push(ModelBox::on((0, 76), [7, 4, 7], 0.0, 35.0, 0.0));
        model.push(ModelBox::on((0, 87), [4, 4, 4], 0.0, 39.0, 0.0));
        model.push(ModelBox::on((0, 95), [1, 2, 1], 0.0, 43.0, 0.0));
      }
    }
    // The first six boxes are those of a zombie in their order, so that
    // what it wears and holds finds its place (`BIPED_LAYOUT` of
    // `entity_model.rs`). It has no robe, and its arms point straight ahead
    // (R576).
    MobKind::ZombieVillager => {
      model.push(ModelBox::leg((0, 22), [4, 12, 4], -2.0, 0.0, 1.0));
      model.push(ModelBox::leg((0, 22), [4, 12, 4], 2.0, 0.0, -1.0));
      model.push(ModelBox::on((16, 20), [8, 12, 6], 0.0, 12.0, 0.0));
      model.push(ModelBox::on((0, 0), [8, 10, 8], 0.0, 24.0, 0.0));
      for arm in pair((44, 22), (44, 22), [4, 12, 4], 6.0, 12.0, 0.0) {
        model.push(arm.turned(-1.5, 22.0, 0.0));
      }
      model.push(ModelBox::on((24, 0), [2, 4, 2], 0.0, 23.0, 5.0));
    }
    // R576: legs, waist, body, head with its nose, and two long arms.
    MobKind::IronGolem => {
      model.push(ModelBox::leg((37, 0), [6, 16, 5], -4.5, 0.0, 1.0));
      model.push(ModelBox::leg((60, 0), [6, 16, 5], 4.5, 0.0, -1.0));
      model.push(ModelBox::on((0, 70), [9, 5, 6], 0.0, 16.0, 0.0));
      model.push(ModelBox::on((0, 40), [18, 12, 11], 0.0, 21.0, 0.0));
      model.push(ModelBox::on((0, 0), [8, 10, 8], 0.0, 33.0, 2.0));
      model.push(ModelBox::on((24, 0), [2, 4, 2], 0.0, 34.0, 7.0));
      model.extend(pair((60, 21), (60, 58), [4, 30, 6], 11.0, 3.0, 0.0));
    }
    MobKind::Wolf => {
      model.extend(legs((0, 18), [2, 8, 2], 1.5, 4.5, -5.5));
      model.push(ModelBox::lying((18, 14), [6, 9, 6], 8.0, -2.5));
      model.push(ModelBox::lying((21, 0), [8, 6, 7], 7.5, 4.0));
      model.push(ModelBox::on((0, 0), [6, 6, 4], 0.0, 9.5, 9.0));
      model.push(ModelBox::on((0, 10), [3, 3, 4], 0.0, 9.5, 12.5));
      model.extend(pair((16, 14), (16, 14), [2, 2, 1], 2.0, 15.5, 8.5));
      let tail = ModelBox::on((9, 18), [2, 8, 2], 0.0, 5.0, -7.0);
      model.push(tail.turned(0.7, 13.0, -7.0));
    }
    MobKind::Cat => {
      model.push(ModelBox::leg((40, 0), [2, 10, 2], -1.2, 5.5, 1.0));
      model.push(ModelBox::leg((40, 0), [2, 10, 2], 1.2, 5.5, -1.0));
      model.push(ModelBox::leg((8, 13), [2, 6, 2], -1.1, -6.0, -1.0));
      model.push(ModelBox::leg((8, 13), [2, 6, 2], 1.1, -6.0, 1.0));
      model.push(ModelBox::lying((20, 0), [4, 16, 6], 5.5, 0.0));
      model.push(ModelBox::on((0, 0), [5, 4, 5], 0.0, 10.0, 9.5));
      model.push(ModelBox::on((0, 24), [3, 2, 2], 0.0, 10.0, 12.0));
      model.extend(pair((0, 10), (6, 10), [1, 1, 2], 1.5, 14.0, 9.0));
      let root = ModelBox::on((0, 15), [1, 8, 1], 0.0, 3.0, -8.0);
      model.push(root.turned(0.9, 11.0, -8.0));
      // The second half of the tail starts where the first ends.
      let (y, z) = (11.0 - 8.0 * 0.9_f64.cos(), -8.0 - 8.0 * 0.9_f64.sin());
      let tip = ModelBox::on((4, 15), [1, 8, 1], 0.0, y - 8.0, z);
      model.push(tip.turned(1.5, y, z));
    }
    MobKind::Horse => {
      model.extend(legs((48, 21), [4, 11, 4], 3.0, 8.5, -8.5));
      model.push(ModelBox::on((0, 32), [10, 10, 22], 0.0, 11.0, 0.0));
      // The neck and all on it lean forward together.
      let mut top = vec![
        ModelBox::on((0, 35), [4, 12, 7], 0.0, 17.0, 8.0),
        ModelBox::on((0, 13), [6, 5, 7], 0.0, 29.0, 8.5),
        ModelBox::on((0, 25), [4, 5, 5], 0.0, 29.0, 14.5),
        ModelBox::on((56, 36), [2, 16, 2], 0.0, 18.0, 3.6),
      ];
      top.extend(pair((19, 16), (19, 16), [2, 3, 1], 2.0, 34.0, 6.0));
      model.extend(top.into_iter().map(|b| b.turned(0.5, 18.0, 8.0)));
      let tail = ModelBox::on((42, 36), [3, 14, 4], 0.0, 6.0, -11.0);
      model.push(tail.turned(0.5, 20.0, -11.0));
    }
    MobKind::Rabbit => {
      model.push(ModelBox::leg((36, 18), [2, 4, 2], -2.0, 4.0, 1.0));
      model.push(ModelBox::leg((44, 18), [2, 4, 2], 2.0, 4.0, -1.0));
      model.push(ModelBox::leg((20, 24), [2, 1, 6], -3.0, -1.0, -0.5));
      model.push(ModelBox::leg((36, 24), [2, 1, 6], 3.0, -1.0, 0.5));
      model.push(ModelBox::on((0, 0), [8, 6, 10], 0.0, 1.0, 0.0));
      model.push(ModelBox::on((0, 16), [5, 5, 5], 0.0, 5.0, 6.5));
      model.extend(pair((26, 0), (32, 0), [2, 5, 1], 1.3, 10.0, 5.5));
      model.push(ModelBox::on((20, 16), [4, 4, 4], 0.0, 3.0, -6.0));
    }
    MobKind::Fox => {
      model.push(ModelBox::leg((13, 24), [2, 6, 2], -2.0, 3.5, 1.0));
      model.push(ModelBox::leg((4, 24), [2, 6, 2], 2.0, 3.5, -1.0));
      model.push(ModelBox::leg((13, 24), [2, 6, 2], -2.0, -4.5, -1.0));
      model.push(ModelBox::leg((4, 24), [2, 6, 2], 2.0, -4.5, 1.0));
      model.push(ModelBox::lying((24, 15), [6, 11, 6], 5.0, -0.5));
      model.push(ModelBox::on((1, 5), [8, 6, 6], 0.0, 5.0, 7.5));
      model.push(ModelBox::on((6, 18), [4, 2, 3], 0.0, 5.0, 12.0));
      model.extend(pair((8, 1), (15, 1), [2, 2, 1], 3.0, 11.0, 9.0));
      model.push(ModelBox::lying((30, 0), [4, 9, 5], 5.5, -10.0));
    }
    MobKind::Armadillo => {
      model.push(ModelBox::leg((42, 31), [2, 3, 2], -2.5, 3.5, 1.0));
      model.push(ModelBox::leg((51, 31), [2, 3, 2], 2.5, 3.5, -1.0));
      model.push(ModelBox::leg((42, 43), [2, 3, 2], -2.5, -3.5, -1.0));
      model.push(ModelBox::leg((51, 43), [2, 3, 2], 2.5, -3.5, 1.0));
      model.push(ModelBox::on((0, 40), [8, 8, 12], 0.0, 2.0, 0.0));
      let shell = ModelBox::on((0, 20), [8, 8, 12], 0.0, 2.0, 0.0);
      model.push(shell.grown(0.3));
      let head = ModelBox::on((43, 15), [3, 5, 2], 0.0, 3.0, 7.0);
      model.push(head.turned(-0.9, 8.0, 6.5));
      model.extend(pair((43, 10), (47, 10), [2, 5, 0], 1.8, 7.0, 7.0));
      let tail = ModelBox::on((44, 53), [1, 6, 1], 0.0, 1.0, -6.0);
      model.push(tail.turned(0.6, 7.0, -6.0));
    }
    MobKind::Llama => {
      model.extend(legs((29, 29), [4, 14, 4], 3.5, 6.0, -6.0));
      model.push(ModelBox::lying((29, 0), [12, 18, 10], 14.0, 0.0));
      model.push(ModelBox::on((0, 14), [8, 18, 6], 0.0, 16.0, 10.0));
      model.push(ModelBox::on((0, 0), [4, 4, 9], 0.0, 27.0, 12.0));
      model.extend(pair((17, 0), (17, 0), [3, 3, 2], 2.5, 34.0, 10.0));
    }
    MobKind::Camel => {
      model.push(ModelBox::leg((58, 16), [5, 21, 5], -4.9, 9.5, 1.0));
      model.push(ModelBox::leg((94, 16), [5, 21, 5], 4.9, 9.5, -1.0));
      model.push(ModelBox::leg((0, 0), [5, 21, 5], -4.9, -9.5, -1.0));
      model.push(ModelBox::leg((0, 26), [5, 21, 5], 4.9, -9.5, 1.0));
      model.push(ModelBox::on((0, 25), [15, 12, 27], 0.0, 20.0, 0.0));
      model.push(ModelBox::on((74, 0), [9, 5, 11], 0.0, 32.0, 0.0));
      model.push(ModelBox::on((60, 24), [7, 8, 19], 0.0, 20.0, 19.0));
      model.push(ModelBox::on((21, 0), [7, 14, 7], 0.0, 28.0, 25.0));
      model.push(ModelBox::on((50, 0), [5, 5, 6], 0.0, 35.0, 31.5));
      model.extend(pair((45, 0), (67, 0), [3, 1, 2], 5.0, 40.5, 23.0));
      model.push(ModelBox::on((122, 0), [3, 14, 0], 0.0, 16.0, -13.7));
    }
    MobKind::Zombie
    | MobKind::Skeleton
    | MobKind::WitherSkeleton
    | MobKind::Creeper
    | MobKind::Vex => return None,
  }
  Some(model)
}

/// The boxes of a sheep's wool over its body, with the nets of the wool's
/// own sheet, which is laid out as the sheep's.
pub(crate) fn wool_boxes() -> Vec<ModelBox> {
  let mut wool: Vec<ModelBox> = legs((0, 16), [4, 12, 4], 3.0, 5.0, -6.0)
    .into_iter()
    .map(|leg| {
      // The wool covers the upper half of each leg.
      let half = ModelBox::on(leg.net, [4, 6, 4], 0.0, 6.0, 0.0);
      ModelBox {
        size: half.size,
        middle: [leg.middle[0], half.middle[1], leg.middle[2]],
        ..leg.grown(0.5)
      }
    })
    .collect();
  wool.push(ModelBox::lying((28, 8), [8, 16, 6], 12.0, 0.0).grown(1.75));
  // The face stays bare: the wool of the head ends before it.
  let head = ModelBox::on((0, 0), [6, 6, 6], 0.0, 16.0, 9.0);
  wool.push(head.grown(0.6));
  wool
}

/// Whether a picture of `width` by `height` texels holds the nets of
/// `wool_boxes`: it is a whole number of times as wide as the sheet of a
/// sheep, and at that size every net lies inside it (R564). This is the
/// rule that `picture_regions` of `entity_model.rs` has for the picture of
/// a creature; a picture that fails it would be read outside its texels,
/// or at the wrong places.
pub(crate) fn holds_wool(width: u32, height: u32) -> bool {
  let units = sheet_units(MobKind::Sheep);
  if width == 0 || !width.is_multiple_of(units) {
    return false;
  }
  let fine = width / units;
  // The net of a box is 2 * (width + depth) wide and height + depth tall
  // (`skin_faces`).
  wool_boxes().iter().all(|b| {
    let [w, h, d] = b.size;
    (b.net.0 + 2 * (w + d)) * fine <= width
      && (b.net.1 + h + d) * fine <= height
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::Content;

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

  #[test]
  fn r557_every_creature_stands_on_the_ground_and_fits_its_box() {
    let content = Content::get();
    for kind in MobKind::ALL {
      let Some(model) = creature_boxes(kind) else {
        continue;
      };
      let points: Vec<Vec3> = pose(&model, model_scale(kind), 0.0)
        .into_iter()
        .flat_map(corners)
        .collect();
      let low = points.iter().map(|p| p.y).fold(f64::MAX, f64::min);
      let high = points.iter().map(|p| p.y).fold(f64::MIN, f64::max);
      let long = points.iter().map(|p| p.z).fold(f64::MIN, f64::max)
        - points.iter().map(|p| p.z).fold(f64::MAX, f64::min);
      assert!(low.abs() < 1e-9, "{kind:?} stands at {low}");
      let def = content.mob(kind);
      let share = high / def.height;
      assert!((0.9..1.95).contains(&share), "{kind:?}: {share} of its box");
      // Those that walk upright are not longer than wide (R576).
      let upright = matches!(
        kind,
        MobKind::Villager
          | MobKind::ZombieVillager
          | MobKind::Witch
          | MobKind::IronGolem
      );
      if !upright {
        assert!(long > def.width, "{kind:?} is only {long} long");
      }
    }
  }

  #[test]
  fn r557_every_net_lies_inside_its_sheet() {
    for kind in MobKind::ALL {
      for b in creature_boxes(kind).unwrap_or_default() {
        let [w, _, d] = b.size;
        let right = b.net.0 + 2 * (w + d);
        assert!(right <= sheet_units(kind), "{kind:?} {b:?}");
      }
    }
  }

  #[test]
  fn r576_the_witch_is_a_villager_with_a_hat() {
    let villager = creature_boxes(MobKind::Villager).expect("a model");
    let witch = creature_boxes(MobKind::Witch).expect("a model");
    assert_eq!(witch[..villager.len()], villager[..]);
    assert_eq!(witch.len(), villager.len() + 4, "the pieces of the hat");
  }

  #[test]
  fn r557_a_lying_body_is_as_long_as_its_picture_is_high() {
    let body = ModelBox::lying((28, 8), [10, 16, 8], 6.0, 0.0);
    let points = corners(body.posed(1.0, 0.0));
    let span = |of: fn(&Vec3) -> f64| {
      let values: Vec<f64> = points.iter().map(of).collect();
      (
        values.iter().copied().fold(f64::MAX, f64::min),
        values.iter().copied().fold(f64::MIN, f64::max),
      )
    };
    let near = |a: (f64, f64), b: (f64, f64)| {
      (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
    };
    assert!(near(span(|p| p.y), (6.0, 14.0)));
    assert!(near(span(|p| p.z), (-8.0, 8.0)));
  }

  #[test]
  fn r564_only_a_sheet_of_the_sheeps_layout_holds_the_wool() {
    // The sheets of the two default packs, and a square one.
    assert!(holds_wool(64, 32));
    assert!(holds_wool(128, 64));
    assert!(holds_wool(64, 64));
    // The nets end at column 56 and row 30 of a sheet 64 wide.
    assert!(holds_wool(64, 30));
    assert!(!holds_wool(64, 29));
    // Too low for its width, no whole multiple, too narrow, empty.
    assert!(!holds_wool(128, 32));
    assert!(!holds_wool(96, 48));
    assert!(!holds_wool(32, 16));
    assert!(!holds_wool(0, 0));
  }
}
