//! SpawnerEntity: the block entity of a Spawner, the creature kind it
//! makes and its clock (R540).
//!
//! The game description puts a monster spawner in a monster room (2.11,
//! L884) and says that spawners do not ask for darkness (1.7.2), and the
//! stronghold design has the ring of spawners of the sanctuary (13.4).
//! Neither gives a figure for a spawner's range, delay, count or cap, and
//! the description does not name the creatures of a monster room. Every
//! figure here is APPROX and labelled. What the design does give is the
//! rule: a spawner wakes only when a player comes within its usual range.
//!
//! The session makes these for the ring (R540) and for the monster rooms
//! (R578).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MobKind;
use haiku_core::{BinReader, BinWriter, BlockPos, CodecError, Rng, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The radius, in blocks, within which a player wakes a spawner (APPROX:
/// the design says only "its usual range"; 16 is the figure the sanctuary
/// plan was laid out for, R529). The distance runs from the middle of the
/// spawner block to the player's feet.
pub const ACTIVATION_RANGE: u8 = 16;

/// The ticks a spawner waits, awake, before its first batch (APPROX).
pub const FIRST_DELAY: u16 = 20;

/// The fewest ticks between two batches (APPROX): ten seconds.
pub const MIN_DELAY: u16 = 200;

/// The most ticks between two batches (APPROX): forty seconds.
pub const MAX_DELAY: u16 = 800;

/// The creatures a batch tries to make (APPROX).
pub const SPAWN_COUNT: u32 = 4;

/// The blocks from the spawner's middle, on each side and horizontally,
/// within which a creature may appear (APPROX).
pub const SPAWN_RANGE: i32 = 4;

/// The most living creatures of its kind a spawner allows near itself
/// (APPROX): a batch makes none past it.
pub const NEARBY_CAP: u32 = 6;

/// The half width, in blocks, of the box around a spawner in which its
/// creatures are counted against `NEARBY_CAP` (APPROX).
pub const NEARBY_RANGE: f64 = 8.0;

/// Field name for a kind that has no save slot (R540).
const KIND_FIELD: &str = "spawner creature kind";

/// Field name for a delay above the longest (R540).
const DELAY_FIELD: &str = "spawner delay";

/// Field name for a range of 0 (R540).
const RANGE_FIELD: &str = "spawner range";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a Spawner block keeps: the creature it makes, the range at which
/// a player wakes it, and the ticks left until its next batch (R540).
///
/// The clock runs only while a player is within range (`wakes_for`), and
/// it is saved, so a reload keeps the wait. A Spawner block with no such
/// entity does nothing: that is still so in a mineshaft, a Nether fortress
/// and a woodland mansion, whose creatures do not exist (R578).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpawnerEntity {
  /// The creature it makes.
  kind: MobKind,
  /// The radius in blocks within which a player wakes it, at least 1.
  range: u8,
  /// The ticks left before the next batch, at most `MAX_DELAY`.
  delay: u16,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SpawnerEntity {
  /// A spawner of `kind` with the usual range `ACTIVATION_RANGE` and the
  /// first delay.
  pub fn new(kind: MobKind) -> SpawnerEntity {
    SpawnerEntity::with_range(kind, ACTIVATION_RANGE)
  }

  /// A spawner of `kind` that a player wakes within `range` blocks.
  ///
  /// # Panics
  ///
  /// When `range` is 0, since no player could ever wake it.
  pub fn with_range(kind: MobKind, range: u8) -> SpawnerEntity {
    assert!(range > 0, "a spawner needs a range of at least 1");
    SpawnerEntity {
      kind,
      range,
      delay: FIRST_DELAY,
    }
  }

  /// The creature it makes.
  pub fn kind(&self) -> MobKind {
    self.kind
  }

  /// The radius in blocks within which a player wakes it.
  pub fn range(&self) -> u8 {
    self.range
  }

  /// The ticks left before its next batch.
  pub fn delay(&self) -> u16 {
    self.delay
  }

  /// Whether a player at `feet` wakes the spawner block at `at`: the
  /// distance from the middle of the block to the feet is at most the
  /// range.
  pub fn wakes_for(&self, at: BlockPos, feet: Vec3) -> bool {
    let middle = Vec3::new(
      f64::from(at.x) + 0.5,
      f64::from(at.y) + 0.5,
      f64::from(at.z) + 0.5,
    );
    (feet - middle).length() <= f64::from(self.range)
  }

  /// Counts one awake tick. Returns true when a batch is due, and then
  /// rolls the delay to the next one, from `MIN_DELAY` to `MAX_DELAY`
  /// ticks.
  pub fn tick(&mut self, rng: &mut Rng) -> bool {
    self.delay = self.delay.saturating_sub(1);
    if self.delay > 0 {
      return false;
    }
    let next = rng.range_i32(i32::from(MIN_DELAY), i32::from(MAX_DELAY));
    self.delay = u16::try_from(next).expect("the delay range fits u16");
    true
  }

  /// Writes the kind as its save slot, then the range, then the delay.
  ///
  /// # Panics
  ///
  /// When the kind has no save slot, which every kind of `MobKind` has.
  pub(crate) fn encode(&self, w: &mut BinWriter) {
    let slot = MobKind::SAVE_SLOTS
      .iter()
      .position(|s| *s == Some(self.kind))
      .expect("every live kind has a save slot");
    w.u8(u8::try_from(slot).expect("save slots fit u8"));
    w.u8(self.range);
    w.u16(self.delay);
  }

  /// Reads a spawner written by `encode`.
  ///
  /// # Errors
  ///
  /// `InvalidValue` for a slot that holds no kind (empty or retired), a
  /// range of 0, or a delay above `MAX_DELAY`; or a short record.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
  ) -> Result<SpawnerEntity, CodecError> {
    let slot = r.u8()?;
    let kind = MobKind::SAVE_SLOTS
      .get(usize::from(slot))
      .copied()
      .flatten()
      .ok_or(CodecError::InvalidValue {
        what: KIND_FIELD,
        value: u64::from(slot),
      })?;
    let range = r.u8()?;
    if range == 0 {
      return Err(CodecError::InvalidValue {
        what: RANGE_FIELD,
        value: 0,
      });
    }
    let delay = r.u16()?;
    if delay > MAX_DELAY {
      return Err(CodecError::InvalidValue {
        what: DELAY_FIELD,
        value: u64::from(delay),
      });
    }
    Ok(SpawnerEntity { kind, range, delay })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn round_trip(e: &SpawnerEntity) -> SpawnerEntity {
    let mut w = BinWriter::new();
    e.encode(&mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let got = SpawnerEntity::decode(&mut r).expect("a good record");
    r.finish().expect("the record is read whole");
    got
  }

  #[test]
  fn r540_a_spawner_round_trips_with_its_kind_range_and_clock() {
    let mut e = SpawnerEntity::with_range(MobKind::Vex, 18);
    let mut rng = Rng::new(5);
    for _ in 0..30 {
      e.tick(&mut rng);
    }
    let got = round_trip(&e);
    assert_eq!(got, e);
    assert_eq!(got.kind(), MobKind::Vex);
    assert_eq!(got.range(), 18);
    assert_eq!(got.delay(), e.delay());
  }

  #[test]
  fn r540_a_new_spawner_has_the_usual_range_and_first_delay() {
    let e = SpawnerEntity::new(MobKind::Vex);
    assert_eq!(e.range(), ACTIVATION_RANGE);
    assert_eq!(e.delay(), FIRST_DELAY);
  }

  #[test]
  fn r540_the_clock_gives_a_batch_after_the_first_delay_then_by_the_pace()
  {
    let mut e = SpawnerEntity::new(MobKind::Vex);
    let mut rng = Rng::new(9);
    let mut due: Vec<u32> = Vec::new();
    for t in 1..=20_000_u32 {
      if e.tick(&mut rng) {
        due.push(t);
      }
    }
    assert_eq!(due[0], u32::from(FIRST_DELAY), "the first batch");
    for pair in due.windows(2) {
      let gap = pair[1] - pair[0];
      assert!(
        (u32::from(MIN_DELAY)..=u32::from(MAX_DELAY)).contains(&gap),
        "batches {gap} ticks apart"
      );
    }
    // The mean of a uniform delay is the middle of the range.
    let mean = f64::from(*due.last().expect("batches") - due[0])
      / (due.len() - 1) as f64;
    assert!((mean - 500.0).abs() < 60.0, "mean gap {mean}");
  }

  #[test]
  fn r540_a_player_wakes_it_within_the_range_of_the_block_middle() {
    let e = SpawnerEntity::with_range(MobKind::Vex, 16);
    let at = BlockPos::new(100, 50, 100);
    let middle = Vec3::new(100.5, 50.5, 100.5);
    assert!(e.wakes_for(at, middle));
    assert!(e.wakes_for(at, middle + Vec3::new(16.0, 0.0, 0.0)));
    assert!(!e.wakes_for(at, middle + Vec3::new(16.01, 0.0, 0.0)));
    let diagonal = 16.0 / 3.0_f64.sqrt() + 0.01;
    let far = Vec3::new(diagonal, diagonal, diagonal);
    assert!(!e.wakes_for(at, middle + far), "the range is a sphere");
  }

  #[test]
  fn r540_a_bad_record_is_refused() {
    let bad = |bytes: &[u8]| {
      let mut r = BinReader::new(bytes);
      SpawnerEntity::decode(&mut r)
    };
    // The retired Spider slot, 7, holds no kind.
    assert!(bad(&[7, 16, 0, 20]).is_err());
    // The slot of the vex with the same bytes is good.
    assert!(bad(&[18, 16, 0, 20]).is_ok());
    // A slot past the table.
    assert!(bad(&[200, 16, 0, 20]).is_err());
    // A range of 0.
    assert!(bad(&[18, 0, 0, 20]).is_err());
    // A delay of 801 (big endian 0x0321).
    assert!(bad(&[18, 16, 0x03, 0x21]).is_err());
    // A short record.
    assert!(bad(&[18, 16]).is_err());
  }

  #[test]
  #[should_panic(expected = "range of at least 1")]
  fn r540_a_range_of_zero_is_refused() {
    let _ = SpawnerEntity::with_range(MobKind::Vex, 0);
  }
}
