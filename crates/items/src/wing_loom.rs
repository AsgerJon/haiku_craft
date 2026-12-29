//! WingLoom: the machine of an End ship that makes a new Elytra of Chorus
//! Fruit (the End ship design, 7.6; R601).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, DecodeContext, FoodKind, ItemKind};
use haiku_core::{BinReader, BinWriter, CodecError};

use crate::{ItemStack, LoomStep};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks the work on one pair of wings takes (APPROX, R601): those of a
/// potion, as the owner asks.
pub const LOOM_TICKS: u32 = 400;

/// Chorus Fruit one pair of wings takes (APPROX, R601): half a stack.
pub const FRUIT_PER_PAIR: u8 = 32;

/// The one item the fruit slot takes.
const FRUIT: ItemKind = ItemKind::Food(FoodKind::ChorusFruit);

/// Field name for work that is longer than one pair takes (R601).
const WORK_FIELD: &str = "wing loom work left";

/// Field name for work that runs while wings lie in their slot (R601).
const BUSY_FIELD: &str = "wing loom work over a full wings slot";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A Wing Loom: its fruit slot, its wings slot and the work in progress.
///
/// The fruit of a pair is taken when the work starts, so nothing that is
/// done to the slots afterwards breaks the work off. The wings slot only
/// gives. While it holds a pair no new work starts, so the wings slot is
/// always empty while the loom works.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WingLoom {
  /// The fruit slot: Chorus Fruit, up to a full stack.
  pub fruit: Option<ItemStack>,
  /// The wings slot: the finished Elytra.
  pub wings: Option<ItemStack>,
  /// Ticks of the work in progress left, 0 when none runs.
  pub work_left: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WingLoom {
  /// An empty loom at rest.
  pub fn new() -> WingLoom {
    WingLoom::default()
  }

  /// Whether `stack` is Chorus Fruit, all that the fruit slot takes.
  pub fn is_fruit(stack: &ItemStack, c: &Content) -> bool {
    stack.def(c).kind == FRUIT
  }

  /// One tick of the loom.
  ///
  /// It starts by itself with 32 or more fruit, no wings in the other slot
  /// and no work running, and takes the 32 fruit in that tick (`Started`).
  /// The new Elytra lies in the wings slot 400 ticks later (`Finished`). A
  /// loom that has finished can start again on the next tick, once the
  /// wings are taken out.
  ///
  /// # Panics
  ///
  /// When wings were put into their slot while the loom worked. No click
  /// and no hopper does that, and `decode` refuses such a loom.
  pub fn tick(&mut self, c: &Content) -> LoomStep {
    if self.work_left > 0 {
      self.work_left -= 1;
      if self.work_left > 0 {
        return LoomStep::Working;
      }
      assert!(self.wings.is_none(), "a loom at work has no wings yet");
      self.wings = Some(ItemStack::of(ItemKind::Elytra, 1, c));
      return LoomStep::Finished;
    }
    let enough = self.fruit.as_ref().is_some_and(|stack| {
      WingLoom::is_fruit(stack, c) && stack.count >= FRUIT_PER_PAIR
    });
    if !enough || self.wings.is_some() {
      return LoomStep::Idle;
    }
    self.fruit = self
      .fruit
      .take()
      .filter(|stack| stack.count > FRUIT_PER_PAIR)
      .map(|stack| ItemStack {
        count: stack.count - FRUIT_PER_PAIR,
        ..stack
      });
    self.work_left = LOOM_TICKS;
    LoomStep::Started
  }

  /// Ticks of the work in progress already done, 0 when none runs.
  pub fn progress_ticks(&self) -> u32 {
    match self.work_left {
      0 => 0,
      left => LOOM_TICKS - left,
    }
  }

  /// Whether a hopper may put one item of `stack` in: Chorus Fruit, while
  /// the fruit slot has room for it. APPROX (R601): from above and from
  /// the sides alike, and a hopper below takes finished wings only.
  pub fn has_room_for(&self, stack: &ItemStack, c: &Content) -> bool {
    let room = match &self.fruit {
      None => true,
      Some(have) => {
        have.stacks_with(stack) && have.count < have.max_stack(c)
      }
    };
    room && WingLoom::is_fruit(stack, c)
  }

  /// Puts one item of `stack` into the fruit slot.
  ///
  /// # Panics
  ///
  /// When the slot has no room for it (`has_room_for`).
  pub fn hopper_insert(&mut self, stack: &ItemStack, c: &Content) {
    assert!(self.has_room_for(stack, c), "the fruit slot has no room");
    match &mut self.fruit {
      Some(have) => have.count += 1,
      None => {
        self.fruit = Some(ItemStack {
          count: 1,
          ..stack.clone()
        });
      }
    }
  }

  /// All that the loom gives back when its block goes: the fruit in the
  /// slot, the fruit of the pair in progress, and the wings. APPROX
  /// (R601): the wings in progress are not made, so their fruit comes back
  /// and nothing is lost. No tool breaks a loom, but a command may.
  pub fn into_stacks(self, c: &Content) -> Vec<ItemStack> {
    let working = self.work_left > 0;
    let taken = working.then(|| ItemStack::of(FRUIT, FRUIT_PER_PAIR, c));
    self.fruit.into_iter().chain(taken).chain(self.wings).collect()
  }

  /// Writes the fruit slot, the wings slot, then the work left.
  pub(crate) fn encode(&self, w: &mut BinWriter, c: &Content) {
    ItemStack::encode_slot(&self.fruit, w, c);
    ItemStack::encode_slot(&self.wings, w, c);
    w.u32(self.work_left);
  }

  /// Reads a loom written by `encode`.
  ///
  /// # Errors
  ///
  /// Any slot or reader error; `InvalidValue` for work above 400 ticks, or
  /// for work that runs while wings lie in their slot.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<WingLoom, CodecError> {
    let fruit = ItemStack::decode_slot(r, ctx)?;
    let wings = ItemStack::decode_slot(r, ctx)?;
    let work_left = r.u32()?;
    if work_left > LOOM_TICKS {
      return Err(CodecError::InvalidValue {
        what: WORK_FIELD,
        value: u64::from(work_left),
      });
    }
    if work_left > 0 && wings.is_some() {
      return Err(CodecError::InvalidValue {
        what: BUSY_FIELD,
        value: u64::from(work_left),
      });
    }
    Ok(WingLoom {
      fruit,
      wings,
      work_left,
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn c() -> &'static Content {
    Content::get()
  }

  /// A stack of `n` Chorus Fruit.
  fn fruit(n: u8) -> ItemStack {
    ItemStack::of(FRUIT, n, c())
  }

  /// A new Elytra.
  fn wings() -> ItemStack {
    ItemStack::of(ItemKind::Elytra, 1, c())
  }

  /// A loom at rest with `n` fruit in its slot.
  fn loom(n: u8) -> WingLoom {
    WingLoom {
      fruit: Some(fruit(n)),
      ..WingLoom::new()
    }
  }

  /// The fruit left in the slot of `l`.
  fn left(l: &WingLoom) -> u8 {
    l.fruit.as_ref().map_or(0, |s| s.count)
  }

  /// Runs `n` ticks, each of which must give `step`.
  fn run(l: &mut WingLoom, n: u32, step: LoomStep) {
    for i in 0..n {
      assert_eq!(l.tick(c()), step, "tick {i} of {n}");
    }
  }

  /// `l` written and read back.
  fn round_trip(l: &WingLoom) -> Result<WingLoom, CodecError> {
    let mut w = BinWriter::new();
    l.encode(&mut w, c());
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c());
    let out = WingLoom::decode(&mut r, &mut ctx)?;
    r.finish().expect("no trailing bytes");
    Ok(out)
  }

  #[test]
  fn r601_31_fruit_do_nothing() {
    let mut l = loom(FRUIT_PER_PAIR - 1);
    run(&mut l, 2 * LOOM_TICKS, LoomStep::Idle);
    assert_eq!(l, loom(31), "nothing was taken and nothing made");
    let mut empty = WingLoom::new();
    run(&mut empty, 5, LoomStep::Idle);
  }

  #[test]
  fn r601_32_fruit_give_one_new_elytra_after_400_ticks() {
    let mut l = loom(FRUIT_PER_PAIR);
    assert_eq!(l.tick(c()), LoomStep::Started);
    assert_eq!(left(&l), 0, "the fruit is taken at the start");
    assert_eq!((l.work_left, l.progress_ticks()), (LOOM_TICKS, 0));
    run(&mut l, LOOM_TICKS - 1, LoomStep::Working);
    assert_eq!((l.work_left, l.progress_ticks()), (1, 399));
    assert!(l.wings.is_none(), "not at 399");
    assert_eq!(l.tick(c()), LoomStep::Finished, "at 400");
    assert_eq!(l.wings, Some(wings()), "one, and it is new");
    assert_eq!((l.work_left, l.progress_ticks()), (0, 0));
    run(&mut l, 5, LoomStep::Idle);
  }

  #[test]
  fn r601_a_stack_of_64_gives_two_pairs() {
    let mut l = loom(64);
    assert_eq!(l.tick(c()), LoomStep::Started);
    assert_eq!(left(&l), 32);
    run(&mut l, LOOM_TICKS - 1, LoomStep::Working);
    assert_eq!(l.tick(c()), LoomStep::Finished);
    assert_eq!(l.wings.take(), Some(wings()));
    assert_eq!(l.tick(c()), LoomStep::Started, "the second pair");
    assert_eq!(left(&l), 0);
    run(&mut l, LOOM_TICKS - 1, LoomStep::Working);
    assert_eq!(l.tick(c()), LoomStep::Finished);
    assert_eq!(l.wings.take(), Some(wings()));
    run(&mut l, 5, LoomStep::Idle);
  }

  #[test]
  fn r601_a_full_wings_slot_stops_the_next_start() {
    let mut l = loom(64);
    l.wings = Some(wings());
    run(&mut l, LOOM_TICKS + 1, LoomStep::Idle);
    assert_eq!(left(&l), 64, "the fruit waits in its slot");
    l.wings = None;
    assert_eq!(l.tick(c()), LoomStep::Started);
  }

  #[test]
  fn r601_fruit_that_goes_in_or_out_does_not_touch_the_work() {
    let mut l = loom(40);
    assert_eq!(l.tick(c()), LoomStep::Started);
    l.fruit = None;
    run(&mut l, 200, LoomStep::Working);
    l.fruit = Some(fruit(64));
    run(&mut l, 199, LoomStep::Working);
    assert_eq!(l.tick(c()), LoomStep::Finished);
    assert_eq!(left(&l), 64, "only the first 32 were used");
  }

  #[test]
  fn r601_the_loom_goes_on_after_a_save_at_every_state() {
    // 64 fruit, the wings taken as soon as they are made: two starts, 800
    // ticks of work, and then rest.
    let mut l = loom(64);
    let mut made = 0;
    for tick in 0..(2 * LOOM_TICKS + 5) {
      let mut back = round_trip(&l).expect("a loom reads back");
      assert_eq!(back, l, "before tick {tick}");
      assert_eq!(back.tick(c()), l.tick(c()), "tick {tick}");
      assert_eq!(round_trip(&l), Ok(back), "after tick {tick}");
      made += u32::from(l.wings.take().is_some());
    }
    assert_eq!((made, left(&l), l.work_left), (2, 0, 0));
  }

  #[test]
  fn r601_a_damaged_loom_record_is_an_error() {
    let mut l = loom(1);
    l.work_left = LOOM_TICKS;
    assert_eq!(round_trip(&l), Ok(l.clone()));
    l.work_left = LOOM_TICKS + 1;
    let too_long = CodecError::InvalidValue {
      what: WORK_FIELD,
      value: 401,
    };
    assert_eq!(round_trip(&l), Err(too_long));
    l.work_left = 7;
    l.wings = Some(wings());
    let busy = CodecError::InvalidValue {
      what: BUSY_FIELD,
      value: 7,
    };
    assert_eq!(round_trip(&l), Err(busy));
    l.work_left = 0;
    assert_eq!(round_trip(&l), Ok(l.clone()), "finished");
  }

  #[test]
  fn r601_a_hopper_puts_fruit_in_up_to_a_stack_and_nothing_else() {
    let mut l = WingLoom::new();
    let one = fruit(1);
    for n in 1..=64 {
      assert!(l.has_room_for(&one, c()));
      l.hopper_insert(&one, c());
      assert_eq!(left(&l), n);
    }
    assert!(!l.has_room_for(&one, c()), "the slot is full");
    assert!(!WingLoom::new().has_room_for(&wings(), c()));
    let bread = ItemStack::of(ItemKind::Food(FoodKind::Bread), 1, c());
    assert!(!WingLoom::new().has_room_for(&bread, c()));
  }

  #[test]
  fn r601_a_loom_that_goes_gives_back_all_that_was_put_in() {
    let mut l = loom(50);
    assert_eq!(l.clone().into_stacks(c()), vec![fruit(50)]);
    l.tick(c());
    let stacks = l.clone().into_stacks(c());
    assert_eq!(stacks, vec![fruit(18), fruit(32)], "in the work");
    run(&mut l, LOOM_TICKS - 1, LoomStep::Working);
    l.tick(c());
    assert_eq!(l.into_stacks(c()), vec![fruit(18), wings()]);
  }
}
