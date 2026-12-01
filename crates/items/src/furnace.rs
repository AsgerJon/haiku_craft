//! Furnace: furnace family block state (Spec 7.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, CookingRecipe, CookingStation, DecodeContext};
use haiku_core::{BinReader, BinWriter, CodecError, Rng};

use crate::{FurnaceTick, ItemStack};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Base cooking time of a recipe, in ticks (Spec 7.4.1 (L2897)).
const BASE_COOK_TICKS: u32 = 200;

/// Progress lost per tick while the furnace is unlit (L2899).
const UNLIT_DECAY: u32 = 2;

/// Field name for an unknown station code in a furnace record (crate
/// README, Disk layout; decision R83).
const STATION_FIELD: &str = "cooking station";

/// Field name for burn time left above the fuel's total (crate README,
/// Disk layout; decision R83).
const BURN_FIELD: &str = "furnace burn time";

/// Field name for experience credit that is negative or not finite
/// (crate README, Disk layout; decision R83).
const XP_FIELD: &str = "furnace experience credit";

/// Disk code of a Furnace in the furnace record of the crate README's
/// Disk layout note (decision R83).
const STATION_CODE_FURNACE: u8 = 0;

/// Disk code of a Blast Furnace in the furnace record of the crate
/// README's Disk layout note (decision R83).
const STATION_CODE_BLAST_FURNACE: u8 = 1;

/// Disk code of a Smoker in the furnace record of the crate README's
/// Disk layout note (decision R83).
const STATION_CODE_SMOKER: u8 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A Furnace, Blast Furnace, or Smoker: input, fuel, and output slots
/// plus the burn and cook timers (Spec 7.4.1).
#[derive(Clone, Debug, PartialEq)]
pub struct Furnace {
  /// Which block this is; it cooks only its own recipe kind.
  pub station: CookingStation,
  /// The item being cooked.
  pub input: Option<ItemStack>,
  /// Fuel waiting to burn.
  pub fuel: Option<ItemStack>,
  /// Cooked items, taken by the player.
  pub output: Option<ItemStack>,
  /// Ticks of burning left; lit while above 0.
  pub burn_left: u32,
  /// Burn ticks of the last fuel item, for the flame gauge.
  pub burn_total: u32,
  /// Ticks of cooking done on the current item.
  pub progress: u32,
  /// Experience earned and not yet taken (L2899).
  pub xp_credit: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Furnace {
  /// An empty, unlit furnace of `station`.
  pub fn new(station: CookingStation) -> Furnace {
    Furnace {
      station,
      input: None,
      fuel: None,
      output: None,
      burn_left: 0,
      burn_total: 0,
      progress: 0,
      xp_credit: 0.0,
    }
  }

  /// Runs one game tick (Spec 7.4.1 (L2899)).
  ///
  /// A lit furnace burns one tick of fuel. When the input has a
  /// recipe of the station's kind and the output has room, an unlit
  /// furnace with fuel consumes one fuel item (a fuel's container
  /// remainder, the Lava Bucket's Bucket, stays in the fuel slot) for
  /// its burn time divided by the station's burn divisor. While lit
  /// and cooking, progress rises by 1; at `cook_total` one input
  /// becomes one result and the recipe's experience is credited. Lit
  /// with nothing to cook, progress resets to 0 (APPROX: L2899 states
  /// only the decay, so this reset is not in the spec); unlit, it
  /// decays by 2 per tick.
  ///
  /// # Panics
  ///
  /// When a fuel with a remainder stacks above 1, or a fuel burns for
  /// less than one tick at this station.
  pub fn tick(&mut self, c: &Content) -> FurnaceTick {
    let was_lit = self.burn_left > 0;
    if was_lit {
      self.burn_left -= 1;
    }
    let recipe = self.recipe(c);
    let can_cook = recipe.is_some_and(|r| self.has_room(r, c));
    if self.burn_left == 0 && can_cook && self.has_fuel(c) {
      self.ignite(c);
    }
    match recipe {
      Some(r) if self.burn_left > 0 && can_cook => {
        self.progress += 1;
        if self.progress >= self.cook_ticks(r) {
          self.progress = 0;
          self.cook(r, c);
        }
      }
      _ if self.burn_left > 0 => self.progress = 0,
      _ => self.progress = self.progress.saturating_sub(UNLIT_DECAY),
    }
    let lit = self.burn_left > 0;
    FurnaceTick {
      lit,
      lit_changed: lit != was_lit,
    }
  }

  /// Ticks to cook the current input: its recipe time divided by the
  /// station's speed multiplier, rounded up (L2897); with no
  /// cookable input, the base 200 ticks divided the same way.
  pub fn cook_total(&self, c: &Content) -> u32 {
    match self.recipe(c) {
      Some(r) => self.cook_ticks(r),
      None => BASE_COOK_TICKS.div_ceil(self.station.speed_multiplier()),
    }
  }

  /// Releases the experience credit: its whole part, plus 1 with the
  /// fractional part as chance (L2899, inferred).
  pub fn take_xp(&mut self, rng: &mut Rng) -> u32 {
    let credit = self.xp_credit;
    self.xp_credit = 0.0;
    let whole = credit.floor();
    let bonus = rng.chance(f64::from(credit - whole));
    whole as u32 + u32::from(bonus)
  }

  /// Writes the station, the three slots, the timers, and the credit.
  pub(crate) fn encode(&self, w: &mut BinWriter, c: &Content) {
    w.u8(station_code(self.station));
    ItemStack::encode_slot(&self.input, w, c);
    ItemStack::encode_slot(&self.fuel, w, c);
    ItemStack::encode_slot(&self.output, w, c);
    w.u32(self.burn_left);
    w.u32(self.burn_total);
    w.u32(self.progress);
    w.f32(self.xp_credit);
  }

  /// Reads a furnace written by `encode`.
  ///
  /// # Errors
  ///
  /// Any slot or reader error; `InvalidValue` for an unknown station,
  /// burn time left above its total, or a negative or non-finite
  /// credit.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Furnace, CodecError> {
    let code = r.u8()?;
    let station =
      station_from_code(code).ok_or(CodecError::InvalidValue {
        what: STATION_FIELD,
        value: u64::from(code),
      })?;
    let input = ItemStack::decode_slot(r, ctx)?;
    let fuel = ItemStack::decode_slot(r, ctx)?;
    let output = ItemStack::decode_slot(r, ctx)?;
    let burn_left = r.u32()?;
    let burn_total = r.u32()?;
    let progress = r.u32()?;
    let xp_credit = r.f32()?;
    if burn_left > burn_total {
      return Err(CodecError::InvalidValue {
        what: BURN_FIELD,
        value: u64::from(burn_left),
      });
    }
    if !xp_credit.is_finite() || xp_credit < 0.0 {
      return Err(CodecError::InvalidValue {
        what: XP_FIELD,
        value: u64::from(xp_credit.to_bits()),
      });
    }
    Ok(Furnace {
      station,
      input,
      fuel,
      output,
      burn_left,
      burn_total,
      progress,
      xp_credit,
    })
  }

  /// The recipe of the station's kind for the current input.
  fn recipe<'c>(&self, c: &'c Content) -> Option<&'c CookingRecipe> {
    let input = self.input.as_ref()?;
    c.cooking.find(self.station.kind(), input.item)
  }

  /// Cook time of `r` at this station, rounded up (L2897).
  fn cook_ticks(&self, r: &CookingRecipe) -> u32 {
    r.ticks.div_ceil(self.station.speed_multiplier())
  }

  /// Whether one more result of `r` fits in the output slot.
  fn has_room(&self, r: &CookingRecipe, c: &Content) -> bool {
    match &self.output {
      None => true,
      Some(out) => {
        let one = ItemStack::new(r.result, 1, c);
        out.stacks_with(&one) && out.count < out.max_stack(c)
      }
    }
  }

  /// Whether the fuel slot holds an item with a burn time (L2926).
  fn has_fuel(&self, c: &Content) -> bool {
    self.fuel.as_ref().is_some_and(|f| f.def(c).fuel_ticks > 0)
  }

  /// Burns one fuel item (L2898-L2899).
  fn ignite(&mut self, c: &Content) {
    let fuel = self.fuel.clone().expect("ignite needs fuel present");
    let def = fuel.def(c);
    // APPROX: an odd burn time rounds down when halved; L2898 gives no
    // rounding rule (R400). Wool carpets (67) and Dried Kelp Block
    // (4001) are the odd cases.
    let ticks = def.fuel_ticks / self.station.burn_divisor();
    assert!(
      ticks > 0,
      "{} burns for no ticks in a {:?}",
      def.name,
      self.station
    );
    self.burn_total = ticks;
    self.burn_left = ticks;
    self.fuel = match (fuel.count, def.craft_remainder) {
      (1, remainder) => remainder.map(|k| ItemStack::of(k, 1, c)),
      (n, None) => Some(ItemStack {
        count: n - 1,
        ..fuel
      }),
      (n, Some(_)) => {
        panic!("{n} of {} with a remainder in one slot", def.name)
      }
    };
  }

  /// Turns one input into one result of `r`, crediting experience.
  fn cook(&mut self, r: &CookingRecipe, c: &Content) {
    let input = self.input.clone().expect("cook is called with an input");
    self.input = match input.count {
      1 => None,
      n => Some(ItemStack {
        count: n - 1,
        ..input
      }),
    };
    self.output = Some(match self.output.clone() {
      None => ItemStack::new(r.result, 1, c),
      Some(out) => ItemStack {
        count: out.count + 1,
        ..out
      },
    });
    self.xp_credit += r.xp;
  }
}

/// The stable disk code of a station; one arm per station.
fn station_code(s: CookingStation) -> u8 {
  match s {
    CookingStation::Furnace => STATION_CODE_FURNACE,
    CookingStation::BlastFurnace => STATION_CODE_BLAST_FURNACE,
    CookingStation::Smoker => STATION_CODE_SMOKER,
  }
}

/// The station whose disk code is `code`, or `None`.
fn station_from_code(code: u8) -> Option<CookingStation> {
  [
    CookingStation::Furnace,
    CookingStation::BlastFurnace,
    CookingStation::Smoker,
  ]
  .into_iter()
  .find(|&s| station_code(s) == code)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, CookingKind, FoodKind, ItemKind, OreKind};

  fn content() -> &'static Content {
    Content::get()
  }

  fn stack(kind: ItemKind, n: u8) -> ItemStack {
    ItemStack::of(kind, n, content())
  }

  fn kind_of(s: Option<ItemStack>) -> Option<(ItemKind, u8)> {
    s.map(|s| (s.def(content()).kind, s.count))
  }

  /// Iron ore block item kind, a furnace input.
  const IRON_ORE: ItemKind = ItemKind::Block(BlockKind::Ore(OreKind::Iron));
  /// Raw beef food item kind, a furnace input.
  const BEEF: ItemKind = ItemKind::Food(FoodKind::Beef);
  /// Cooked beef food item kind, a furnace output.
  const COOKED_BEEF: ItemKind = ItemKind::Food(FoodKind::CookedBeef);

  /// Ticks until the output holds `n` items, at most `limit`.
  fn ticks_until(f: &mut Furnace, n: u8, limit: u32) -> Option<u32> {
    let c = content();
    for t in 1..=limit {
      f.tick(c);
      if f.output.as_ref().is_some_and(|o| o.count >= n) {
        return Some(t);
      }
    }
    None
  }

  #[test]
  fn spec_7_4_1_furnace_smelts_in_200_ticks() {
    let c = content();
    let mut f = Furnace::new(CookingStation::Furnace);
    f.input = Some(stack(ItemKind::RawIron, 2));
    f.fuel = Some(stack(ItemKind::Coal, 1));
    assert_eq!(f.cook_total(c), 200);
    assert_eq!(ticks_until(&mut f, 1, 1000), Some(200));
    assert_eq!(kind_of(f.output.clone()), Some((ItemKind::IronIngot, 1)));
    assert_eq!(kind_of(f.input.clone()), Some((ItemKind::RawIron, 1)));
    assert_eq!(ticks_until(&mut f, 2, 1000), Some(200));
  }

  #[test]
  fn spec_7_4_1_blast_furnace_and_smoker_cook_in_100_ticks() {
    let c = content();
    let mut blast = Furnace::new(CookingStation::BlastFurnace);
    blast.input = Some(stack(IRON_ORE, 1));
    blast.fuel = Some(stack(ItemKind::Coal, 1));
    assert_eq!(blast.cook_total(c), 100);
    assert_eq!(ticks_until(&mut blast, 1, 1000), Some(100));
    let mut smoker = Furnace::new(CookingStation::Smoker);
    smoker.input = Some(stack(BEEF, 1));
    smoker.fuel = Some(stack(ItemKind::Coal, 1));
    assert_eq!(ticks_until(&mut smoker, 1, 1000), Some(100));
    assert_eq!(kind_of(smoker.output), Some((COOKED_BEEF, 1)));
  }

  #[test]
  fn spec_7_4_1_cook_total_without_a_recipe_is_the_base_time() {
    let c = content();
    assert_eq!(Furnace::new(CookingStation::Furnace).cook_total(c), 200);
    assert_eq!(Furnace::new(CookingStation::Smoker).cook_total(c), 100);
  }

  #[test]
  fn spec_7_4_2_coal_burns_1600_ticks_and_cooks_8_items() {
    let c = content();
    let mut f = Furnace::new(CookingStation::Furnace);
    f.input = Some(stack(IRON_ORE, 10));
    f.fuel = Some(stack(ItemKind::Coal, 1));
    f.tick(c);
    assert_eq!(f.burn_total, 1600);
    assert!(f.fuel.is_none());
    for _ in 1..2000 {
      f.tick(c);
    }
    assert_eq!(kind_of(f.output.clone()), Some((ItemKind::IronIngot, 8)));
    assert_eq!(f.burn_left, 0);
  }

  #[test]
  fn spec_7_4_1_blast_furnace_halves_burn_time_same_item_count() {
    let c = content();
    let mut f = Furnace::new(CookingStation::BlastFurnace);
    f.input = Some(stack(IRON_ORE, 10));
    f.fuel = Some(stack(ItemKind::Coal, 1));
    f.tick(c);
    assert_eq!(f.burn_total, 800);
    for _ in 1..1000 {
      f.tick(c);
    }
    assert_eq!(kind_of(f.output.clone()), Some((ItemKind::IronIngot, 8)));
  }

  #[test]
  fn spec_7_4_1_lava_bucket_leaves_its_bucket() {
    let c = content();
    let mut f = Furnace::new(CookingStation::Furnace);
    f.input = Some(stack(ItemKind::RawIron, 1));
    f.fuel = Some(stack(ItemKind::LavaBucket, 1));
    f.tick(c);
    assert_eq!(f.burn_total, 20_000);
    assert_eq!(kind_of(f.fuel.clone()), Some((ItemKind::Bucket, 1)));
  }

  #[test]
  fn spec_7_4_1_unlit_progress_decays_by_2() {
    let c = content();
    let mut f = Furnace::new(CookingStation::Furnace);
    f.input = Some(stack(ItemKind::RawIron, 1));
    f.progress = 7;
    let t = f.tick(c);
    assert!(!t.lit);
    assert_eq!(f.progress, 5);
    f.tick(c);
    f.tick(c);
    assert_eq!(f.progress, 1);
    f.tick(c);
    assert_eq!(f.progress, 0);
  }

  #[test]
  fn spec_7_4_1_station_cooks_only_its_own_kind() {
    let c = content();
    let mut blast = Furnace::new(CookingStation::BlastFurnace);
    blast.input = Some(stack(BEEF, 1));
    blast.fuel = Some(stack(ItemKind::Coal, 1));
    let t = blast.tick(c);
    assert!(!t.lit);
    assert_eq!(kind_of(blast.fuel), Some((ItemKind::Coal, 1)));
    let mut smoker = Furnace::new(CookingStation::Smoker);
    smoker.input = Some(stack(IRON_ORE, 1));
    smoker.fuel = Some(stack(ItemKind::Coal, 1));
    assert!(!smoker.tick(c).lit);
    let mut furnace = Furnace::new(CookingStation::Furnace);
    furnace.input = Some(stack(BEEF, 1));
    furnace.fuel = Some(stack(ItemKind::Coal, 1));
    assert!(furnace.tick(c).lit);
  }

  #[test]
  fn spec_7_4_2_items_without_burn_time_are_not_fuel() {
    let c = content();
    let mut f = Furnace::new(CookingStation::Furnace);
    f.input = Some(stack(ItemKind::RawIron, 1));
    f.fuel = Some(stack(ItemKind::IronIngot, 1));
    assert!(!f.tick(c).lit);
    assert_eq!(kind_of(f.fuel.clone()), Some((ItemKind::IronIngot, 1)));
  }

  #[test]
  fn spec_7_4_1_full_output_burns_no_fuel() {
    let c = content();
    let mut f = Furnace::new(CookingStation::Furnace);
    f.input = Some(stack(ItemKind::RawIron, 1));
    f.fuel = Some(stack(ItemKind::Coal, 1));
    f.output = Some(stack(ItemKind::IronIngot, 64));
    assert!(!f.tick(c).lit);
    f.output = Some(stack(ItemKind::Flint, 1));
    assert!(!f.tick(c).lit);
    assert_eq!(kind_of(f.fuel.clone()), Some((ItemKind::Coal, 1)));
  }

  #[test]
  fn spec_7_4_1_lit_with_nothing_to_cook_resets_progress() {
    let c = content();
    let mut f = Furnace::new(CookingStation::Furnace);
    f.input = Some(stack(ItemKind::RawIron, 1));
    f.fuel = Some(stack(ItemKind::Coal, 1));
    for _ in 0..50 {
      f.tick(c);
    }
    assert_eq!(f.progress, 50);
    f.input = None;
    assert!(f.tick(c).lit);
    assert_eq!(f.progress, 0);
  }

  #[test]
  fn spec_7_4_1_lit_changes_on_ignite_and_burn_out() {
    let c = content();
    let mut f = Furnace::new(CookingStation::Furnace);
    f.input = Some(stack(ItemKind::RawIron, 64));
    f.fuel = Some(stack(ItemKind::Stick, 1));
    let first = f.tick(c);
    assert_eq!(
      first,
      FurnaceTick {
        lit: true,
        lit_changed: true,
      }
    );
    assert_eq!(f.burn_total, 100);
    for _ in 1..100 {
      assert!(!f.tick(c).lit_changed);
    }
    let out = f.tick(c);
    assert_eq!(
      out,
      FurnaceTick {
        lit: false,
        lit_changed: true,
      }
    );
  }

  #[test]
  fn spec_7_4_1_next_fuel_burns_without_a_gap() {
    let c = content();
    let mut f = Furnace::new(CookingStation::Furnace);
    f.input = Some(stack(ItemKind::RawIron, 64));
    f.fuel = Some(stack(ItemKind::Stick, 2));
    for _ in 0..100 {
      f.tick(c);
    }
    let t = f.tick(c);
    assert!(t.lit && !t.lit_changed);
    assert!(f.fuel.is_none());
    assert_eq!(f.progress, 101);
  }

  #[test]
  fn spec_7_4_3_experience_is_credited_per_item() {
    let mut f = Furnace::new(CookingStation::Furnace);
    f.input = Some(stack(ItemKind::RawIron, 3));
    f.fuel = Some(stack(ItemKind::Coal, 1));
    ticks_until(&mut f, 3, 1000).expect("three ingots");
    assert!((f.xp_credit - 2.1).abs() < 1e-5);
  }

  #[test]
  fn spec_7_4_1_take_xp_pays_whole_points_and_a_fraction_by_chance() {
    let mut rng = Rng::new(7);
    let mut f = Furnace::new(CookingStation::Furnace);
    let mut seen = [false; 2];
    for _ in 0..200 {
      f.xp_credit = 2.5;
      let xp = f.take_xp(&mut rng);
      assert!(xp == 2 || xp == 3, "{xp}");
      seen[(xp - 2) as usize] = true;
      assert_eq!(f.xp_credit, 0.0);
    }
    assert_eq!(seen, [true, true]);
    f.xp_credit = 4.0;
    assert_eq!(f.take_xp(&mut rng), 4);
    assert_eq!(f.take_xp(&mut rng), 0);
  }

  #[test]
  fn codec_round_trips() {
    let c = content();
    let mut f = Furnace::new(CookingStation::Smoker);
    f.input = Some(stack(BEEF, 5));
    f.fuel = Some(stack(ItemKind::Coal, 3));
    f.output = Some(stack(COOKED_BEEF, 2));
    f.burn_left = 300;
    f.burn_total = 800;
    f.progress = 40;
    f.xp_credit = 0.7;
    let mut w = BinWriter::new();
    f.encode(&mut w, c);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    assert_eq!(Furnace::decode(&mut r, &mut ctx), Ok(f));
    r.finish().expect("no trailing bytes");
  }

  fn decode_with(
    station: u8,
    left: u32,
    total: u32,
    xp: f32,
  ) -> Result<Furnace, CodecError> {
    let mut w = BinWriter::new();
    w.u8(station);
    for _ in 0..3 {
      w.bool(false);
    }
    w.u32(left);
    w.u32(total);
    w.u32(0);
    w.f32(xp);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content());
    Furnace::decode(&mut r, &mut ctx)
  }

  #[test]
  fn decode_rejects_broken_records() {
    assert!(decode_with(1, 5, 10, 0.5).is_ok());
    assert_eq!(
      decode_with(3, 0, 0, 0.0),
      Err(CodecError::InvalidValue {
        what: STATION_FIELD,
        value: 3,
      })
    );
    assert!(decode_with(0, 11, 10, 0.0).is_err());
    assert!(decode_with(0, 0, 0, -1.0).is_err());
    assert!(decode_with(0, 0, 0, f32::NAN).is_err());
  }

  #[test]
  fn every_station_code_round_trips() {
    for s in [
      CookingStation::Furnace,
      CookingStation::BlastFurnace,
      CookingStation::Smoker,
    ] {
      assert_eq!(station_from_code(station_code(s)), Some(s));
    }
  }

  /// Whether `station` lights with one `kind` and coal in its fuel slot.
  fn lit_with(station: CookingStation, kind: ItemKind) -> bool {
    let mut f = Furnace::new(station);
    f.input = Some(stack(kind, 1));
    f.fuel = Some(stack(ItemKind::Coal, 1));
    f.tick(content()).lit
  }

  #[test]
  fn r400_coal_burns_1600_ticks_in_a_furnace_and_800_in_the_others() {
    let c = content();
    let cases = [
      (CookingStation::Furnace, ItemKind::RawIron, 1600),
      (CookingStation::BlastFurnace, ItemKind::RawIron, 800),
      (CookingStation::Smoker, BEEF, 800),
    ];
    for (station, input, want) in cases {
      let mut f = Furnace::new(station);
      f.input = Some(stack(input, 1));
      f.fuel = Some(stack(ItemKind::Coal, 1));
      assert!(f.tick(c).lit, "{station:?} lights [L2898]");
      assert_eq!(f.burn_total, want, "{station:?} coal burn time");
      assert!(f.fuel.is_none(), "{station:?} took one coal");
    }
  }

  #[test]
  fn r400_progress_rises_one_per_lit_tick_at_the_spec_time() {
    let c = content();
    let cases = [
      (CookingStation::Furnace, ItemKind::RawIron, 200),
      (CookingStation::BlastFurnace, ItemKind::RawIron, 100),
      (CookingStation::Smoker, BEEF, 100),
    ];
    for (station, input, total) in cases {
      let mut f = Furnace::new(station);
      f.input = Some(stack(input, 2));
      f.fuel = Some(stack(ItemKind::Coal, 1));
      assert_eq!(f.cook_total(c), total, "{station:?} cook time");
      f.tick(c);
      assert_eq!(f.progress, 1, "{station:?} after one tick");
      for _ in 1..total - 1 {
        f.tick(c);
      }
      assert_eq!(f.progress, total - 1, "{station:?} one tick short");
      assert!(f.output.is_none(), "{station:?} not done yet");
      f.tick(c);
      assert_eq!(f.progress, 0, "{station:?} resets after a result");
      assert_eq!(kind_of(f.output.clone()).map(|o| o.1), Some(1));
    }
  }

  #[test]
  fn r400_coal_cooks_8_items_in_each_station_at_its_rate() {
    let mut furnace = Furnace::new(CookingStation::Furnace);
    furnace.input = Some(stack(ItemKind::RawIron, 10));
    furnace.fuel = Some(stack(ItemKind::Coal, 1));
    assert_eq!(ticks_until(&mut furnace, 8, 3000), Some(1600));
    let mut blast = Furnace::new(CookingStation::BlastFurnace);
    blast.input = Some(stack(IRON_ORE, 10));
    blast.fuel = Some(stack(ItemKind::Coal, 1));
    assert_eq!(ticks_until(&mut blast, 8, 3000), Some(800));
    let mut smoker = Furnace::new(CookingStation::Smoker);
    smoker.input = Some(stack(BEEF, 10));
    smoker.fuel = Some(stack(ItemKind::Coal, 1));
    assert_eq!(ticks_until(&mut smoker, 8, 3000), Some(800));
    assert!(smoker.fuel.is_none(), "the coal is spent");
  }

  #[test]
  fn r400_the_blast_furnace_takes_only_blasting_recipes() {
    let c = content();
    let blasting = c
      .cooking
      .all()
      .iter()
      .filter(|r| r.kind == CookingKind::Blasting)
      .count();
    assert_eq!(blasting, 13, "the blasting rows of L2940");
    for kind in [
      ItemKind::ClayBall,
      ItemKind::Block(BlockKind::Clay),
      BEEF,
    ] {
      let refused = !lit_with(CookingStation::BlastFurnace, kind);
      assert!(refused, "{kind:?} is not a blasting input");
    }
    for kind in [
      IRON_ORE,
      ItemKind::RawIron,
      ItemKind::Block(BlockKind::NetherGoldOre),
      ItemKind::Block(BlockKind::AncientDebris),
      ItemKind::Block(BlockKind::NetherQuartzOre),
    ] {
      let taken = lit_with(CookingStation::BlastFurnace, kind);
      assert!(taken, "{kind:?} is a blasting input");
    }
  }

  #[test]
  fn r400_each_station_takes_only_the_recipes_of_its_kind() {
    let c = content();
    let stations = [
      CookingStation::Furnace,
      CookingStation::BlastFurnace,
      CookingStation::Smoker,
    ];
    for station in stations {
      for r in c.cooking.all() {
        for &id in &r.input.items {
          let mut f = Furnace::new(station);
          f.input = Some(ItemStack::new(id, 1, c));
          f.fuel = Some(stack(ItemKind::Coal, 1));
          let accepted = f.tick(c).lit;
          let wanted = c.cooking.find(station.kind(), id).is_some();
          assert_eq!(accepted, wanted, "{station:?} with {id:?}");
        }
      }
    }
  }

  #[test]
  fn r400_the_smoker_takes_only_food_recipes() {
    let c = content();
    let smoking: Vec<_> = c
      .cooking
      .all()
      .iter()
      .filter(|r| r.kind == CookingKind::Smoking)
      .collect();
    assert_eq!(smoking.len(), 9, "the nine smoking recipes (L2941)");
    for r in smoking {
      for &id in &r.input.items {
        let kind = c.items.def(id).kind;
        let food = matches!(
          kind,
          ItemKind::Food(_) | ItemKind::Block(BlockKind::Kelp)
        );
        assert!(food, "{kind:?} is not smokable food");
        let lit = {
          let mut f = Furnace::new(CookingStation::Smoker);
          f.input = Some(ItemStack::new(id, 1, c));
          f.fuel = Some(stack(ItemKind::Coal, 1));
          f.tick(c).lit
        };
        assert!(lit, "{kind:?} smokes [L2941]");
      }
    }
    assert!(!lit_with(CookingStation::Smoker, ItemKind::RawIron));
    assert!(!lit_with(CookingStation::Smoker, IRON_ORE));
    assert!(!lit_with(CookingStation::Smoker, ItemKind::ClayBall));
  }
}
