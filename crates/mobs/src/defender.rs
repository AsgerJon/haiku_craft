//! Defender: the mark of a creature that belongs to a stronghold fight
//! (stronghold design 11.1, R534).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, CodecError, Vec3};
use haiku_player::Body;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The cells a defender's feet may be above the top of its home box
/// before the leash pulls it down, which keeps a launched creature under
/// the arena's ceiling (R534). APPROX: the design gives no figure.
const CEILING_SLACK: f64 = 0.0;

/// The cells a defender's feet may sink below the floor of its home box
/// before the leash lifts it, so that a collision's rounding never pulls
/// a creature that stands on the floor (R534).
const FLOOR_SLACK: f64 = 0.5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The fight a creature belongs to and the box it may not leave (R534).
///
/// A defender is persistent, drops nothing and gives no experience (the
/// design says only "nothing can be farmed", so this is APPROX), and is
/// held to its home box: the inside of its arena. The mark is saved with
/// the creature in the `TAG_MOB_DEFENDER` record, so that a loaded chunk
/// gives the fight its creatures back. Ids are not saved, so the three
/// numbers are the only way to find them again.
///
/// `site` is the stronghold index 0 to 127, `level` the level number 1
/// to 5 and `arena` 0 first rank, 1 second rank, 2 champion. The home box
/// is a pair of inclusive cell corners, low then high.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Defender {
  /// The stronghold site index, 0 to 127.
  pub site: u32,
  /// The level number, 1 to 5.
  pub level: u8,
  /// The arena of the level: 0 first rank, 1 second rank, 2 champion.
  pub arena: u8,
  /// The low corner of the home box, in cells.
  pub home_lo: [i32; 3],
  /// The high corner of the home box, in cells, inclusive.
  pub home_hi: [i32; 3],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Defender {
  /// The mark for a fight of `(site, level, arena)` held to the cells
  /// from `home_lo` to `home_hi`, both inclusive.
  ///
  /// # Panics
  ///
  /// When the arena is not 0 to 2, or a low corner lies above its high
  /// corner.
  pub fn new(
    (site, level, arena): (u32, u8, u8),
    home_lo: [i32; 3],
    home_hi: [i32; 3],
  ) -> Defender {
    assert!(arena < 3, "an arena is 0 to 2, got {arena}");
    assert!(
      (0..3).all(|a| home_lo[a] <= home_hi[a]),
      "a home box needs lo <= hi, got {home_lo:?} to {home_hi:?}"
    );
    Defender {
      site,
      level,
      arena,
      home_lo,
      home_hi,
    }
  }

  /// The key of the fight: site, level and arena.
  pub fn key(&self) -> (u32, u8, u8) {
    (self.site, self.level, self.arena)
  }

  /// Pulls `body` back into the home box when a step took it out, and
  /// stops the motion that carried it (R534). The body's width is kept
  /// inside the box. Returns whether it had to pull.
  pub fn leash(&self, body: &mut Body) -> bool {
    let half = body.params.width / 2.0;
    let mut pulled = false;
    let mut pos = body.pos;
    let mut velocity = body.velocity;
    let low = |a: usize| f64::from(self.home_lo[a]);
    let high = |a: usize| f64::from(self.home_hi[a]) + 1.0;
    if pos.x < low(0) + half {
      pos.x = low(0) + half;
      velocity.x = 0.0;
      pulled = true;
    } else if pos.x > high(0) - half {
      pos.x = high(0) - half;
      velocity.x = 0.0;
      pulled = true;
    }
    if pos.z < low(2) + half {
      pos.z = low(2) + half;
      velocity.z = 0.0;
      pulled = true;
    } else if pos.z > high(2) - half {
      pos.z = high(2) - half;
      velocity.z = 0.0;
      pulled = true;
    }
    if pos.y < low(1) - FLOOR_SLACK {
      pos.y = low(1);
      velocity.y = velocity.y.max(0.0);
      pulled = true;
    } else if pos.y + body.params.height > high(1) + CEILING_SLACK {
      pos.y = high(1) - body.params.height;
      velocity.y = velocity.y.min(0.0);
      pulled = true;
    }
    if pulled {
      body.pos = pos;
      body.velocity = velocity;
    }
    pulled
  }

  /// Whether the feet point `feet` lies inside the home box.
  pub fn holds(&self, feet: Vec3) -> bool {
    let inside = |v: f64, a: usize| {
      v >= f64::from(self.home_lo[a]) && v < f64::from(self.home_hi[a]) + 1.0
    };
    inside(feet.x, 0) && inside(feet.y, 1) && inside(feet.z, 2)
  }

  /// Writes the mark: the three numbers and the two corners.
  pub(crate) fn encode(&self, w: &mut BinWriter) {
    w.u32(self.site);
    w.u8(self.level);
    w.u8(self.arena);
    for v in self.home_lo.iter().chain(&self.home_hi) {
      w.i32(*v);
    }
  }

  /// Reads the mark that `encode` wrote.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, an arena above 2, or a low corner
  /// above its high corner.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
  ) -> Result<Defender, CodecError> {
    let site = r.u32()?;
    let level = r.u8()?;
    let arena = r.u8()?;
    if arena >= 3 {
      return Err(CodecError::InvalidValue {
        what: "defender arena",
        value: u64::from(arena),
      });
    }
    let mut home_lo = [0; 3];
    let mut home_hi = [0; 3];
    for v in &mut home_lo {
      *v = r.i32()?;
    }
    for v in &mut home_hi {
      *v = r.i32()?;
    }
    if (0..3).any(|a| home_lo[a] > home_hi[a]) {
      return Err(CodecError::InvalidValue {
        what: "defender home box",
        value: 0,
      });
    }
    Ok(Defender {
      site,
      level,
      arena,
      home_lo,
      home_hi,
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_player::BodyParams;

  fn body(feet: Vec3) -> Body {
    Body::new(
      feet,
      BodyParams {
        width: 0.6,
        height: 1.8,
        eye_height: 1.62,
        gravity: 0.08,
        step_height: 0.6,
        fall_immune: false,
        fire_immune: false,
      },
    )
  }

  fn mark() -> Defender {
    Defender::new((7, 3, 1), [10, 20, 30], [24, 28, 40])
  }

  #[test]
  fn r534_the_mark_round_trips_through_its_bytes() {
    let mut w = BinWriter::new();
    mark().encode(&mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert_eq!(Defender::decode(&mut r).expect("decodes"), mark());
    r.finish().expect("nothing follows");
    // An arena of 3 and a turned box are refused.
    let mut bad = bytes.clone();
    bad[5] = 3;
    assert!(Defender::decode(&mut BinReader::new(&bad)).is_err());
  }

  #[test]
  fn r534_the_leash_keeps_the_body_inside_the_home_box() {
    let d = mark();
    let mut b = body(Vec3::new(9.0, 20.0, 35.0));
    b.velocity = Vec3::new(-0.5, 0.0, 0.1);
    assert!(d.leash(&mut b));
    assert!((b.pos.x - 10.3).abs() < 1e-9);
    assert_eq!(b.velocity.x, 0.0);
    assert_eq!(b.velocity.z, 0.1, "the other axis keeps its motion");
    let mut inside = body(Vec3::new(17.0, 20.0, 35.0));
    assert!(!d.leash(&mut inside));
    let mut high = body(Vec3::new(17.0, 28.5, 41.5));
    assert!(d.leash(&mut high));
    assert!((high.pos.z - (41.0 - 0.3)).abs() < 1e-9);
    assert!(high.pos.y + 1.8 <= 29.0 + 1e-9);
    assert!(d.holds(Vec3::new(17.0, 21.0, 35.0)));
    assert!(!d.holds(Vec3::new(25.5, 21.0, 35.0)));
  }
}
