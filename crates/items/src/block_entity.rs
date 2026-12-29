//! BlockEntity: chest, furnace, dispenser, dropper, crafter, or hopper
//! contents.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BannerArms, BlockKind, Content, ContentCodec, DecodeContext,
};
use haiku_core::{BinReader, BinWriter, Codec, CodecError};

use crate::{
  BrewingStand, Container, Furnace, Hopper, ItemStack, Lectern, Pedestal,
  PedestalKind, SignText, SpawnerEntity, WingLoom,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Disk tag of a chest record: 0 in the block entity record of the
/// crate README's Disk layout note (decision R83).
const CHEST_TAG: u8 = 0;

/// Disk tag of a furnace record: 1 in the block entity record of the
/// crate README's Disk layout note (decision R83).
const FURNACE_TAG: u8 = 1;

/// Disk tag of a dispenser record: 2, after the chest and furnace tags
/// (R307). Its layout is the chest's (`Container`).
const DISPENSER_TAG: u8 = 2;

/// Disk tag of a dropper record: 3 (R307). Its layout is the chest's.
const DROPPER_TAG: u8 = 3;

/// Disk tag of a crafter record: 4 (R307). Its layout is the chest's.
const CRAFTER_TAG: u8 = 4;

/// Disk tag of a hopper record: 5, after the crafter's tag (R308). Its
/// layout is the store's `Container`, then the cooldown byte (`Hopper`).
const HOPPER_TAG: u8 = 5;

/// Disk tag of a brewing stand record: 6, after the hopper's tag (R402).
/// Its layout is `BrewingStand::encode`.
const BREWING_TAG: u8 = 6;

/// Disk tag of a sign record: 7, after the brewing stand's tag (R424).
/// Its layout is `SignText::encode`. A sign of which a side glows has the
/// tag `GLOWING_SIGN_TAG`.
const SIGN_TAG: u8 = 7;

/// Disk tag of a pedestal record: 8, after the sign's tag (R533). Its
/// layout is `Pedestal::encode`: one item slot, then the ritual clock.
const PEDESTAL_TAG: u8 = 8;

/// Disk tag of a spawner record: 9, after the pedestal's tag (R540). Its
/// layout is `SpawnerEntity::encode`: the kind's save slot, the range,
/// then the delay.
const SPAWNER_TAG: u8 = 9;

/// Disk tag of a Wing Loom record: 10, after the spawner's tag (R601).
/// Its layout is `WingLoom::encode`: the fruit slot, the wings slot, then
/// the ticks of work left.
const LOOM_TAG: u8 = 10;

/// Disk tag of a lectern record: 11, after the Wing Loom's tag (R601).
/// Its layout is `Lectern::encode`: the book, then whether it is fixed.
const LECTERN_TAG: u8 = 11;

/// Disk tag of a banner record: 12, after the lectern's tag (R652). Its
/// layout is `BannerArms::encode`: the field, then the layers.
const BANNER_TAG: u8 = 12;

/// Disk tag of the record of a sign that glows: 13, after the banner's tag
/// (R668). Its layout is that of a sign with one byte more at the end, the
/// sides that glow (`SignText::glow_byte`). A sign that does not glow is
/// written as before, and every older record reads as one.
const GLOWING_SIGN_TAG: u8 = 13;

/// Disk tag of the record of a sign that is dyed or waxed: 14, after that of
/// a glowing one (R686). Its layout is that of a sign with the four bytes of
/// `SignText::finish` at the end. Every other sign is written as before.
const FINISHED_SIGN_TAG: u8 = 14;

/// Field name for an unknown block entity tag (crate README, Disk
/// layout; decision R83).
const TAG_FIELD: &str = "block entity tag";

/// Field name for a banner record without a layer, which none is written
/// for (R652).
const BARE_BANNER_FIELD: &str = "layers of a banner entity";

/// Slots of a chest, barrel, or shulker box (Spec 12.4, L5521).
const CHEST_SLOTS: usize = 27;

/// Slots of a dispenser or dropper, a 3 by 3 grid (Spec 5.10, L5522; R307).
pub(crate) const DISPENSER_SLOTS: usize = 9;

/// Slots of a crafter, a 3 by 3 grid (Spec 5.8.11, L5523; R307).
pub(crate) const CRAFTER_SLOTS: usize = 9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The item state a block keeps beside its block state (architecture
/// 4.10; Spec 4.4.12, 7.4.1).
#[derive(Clone, Debug, PartialEq)]
pub enum BlockEntity {
  /// A chest's 27 slots; a large chest is two of these.
  Chest(Container),
  /// A Furnace, Blast Furnace, or Smoker. Boxed, since a furnace is
  /// far larger than the other variants (clippy large_enum_variant).
  Furnace(Box<Furnace>),
  /// A Dispenser's 9 slots, a 3 by 3 grid (R307).
  Dispenser(Container),
  /// A Dropper's 9 slots, a 3 by 3 grid (R307).
  Dropper(Container),
  /// A Crafter's 9 slots, its 3 by 3 grid of ingredients (R307). The
  /// result is ejected, not kept, so the grid is the only store.
  Crafter(Container),
  /// A Hopper's 5 slots and its transfer cooldown (Spec 5.11; R308).
  Hopper(Hopper),
  /// A Brewing Stand's bottles, ingredient, fuel, and brew (Spec 7.6;
  /// R402). Boxed, since it is larger than the containers.
  BrewingStand(Box<BrewingStand>),
  /// A sign's four lines on each side (Spec 4.4.5, 12.6.2; R424). Boxed,
  /// since it holds eight strings.
  Sign(Box<SignText>),
  /// A Pedestal's or Keystone Pedestal's one item, and the keystone's
  /// ritual clock (design 6.1, 6.3; R533). Boxed, as the stack inside is
  /// large.
  Pedestal(Box<Pedestal>),
  /// A Spawner's creature kind, wake range and clock (R540). Small, so
  /// not boxed.
  Spawner(SpawnerEntity),
  /// A Wing Loom's fruit, wings and work in progress (the End ship
  /// design, 7.6; R601). Boxed, as the stacks inside are large.
  WingLoom(Box<WingLoom>),
  /// The book on a lectern of an End ship or of the house at the harbour
  /// (the End ship design, 7.6; R601). Small, so not boxed.
  Lectern(Lectern),
  /// The arms of a placed banner that has layers (6.10.1, L1710; R652). A
  /// banner without a layer has no entity, as before R652: its block tells
  /// its colour. Small, so not boxed.
  Banner(BannerArms),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockEntity {
  /// The empty block entity a block of `kind` keeps, or `None` when the
  /// kind keeps none of these containers (R307).
  ///
  /// A furnace is not here, since its station is chosen by its kind at
  /// its screen. A chest, barrel, and shulker box all keep a chest's 27
  /// slots (R223, R237). Nor is a lectern: only the session gives one an
  /// entity, and one without takes no use (R601). Nor is a banner: only the
  /// placing of one with layers gives it an entity (R652).
  pub fn empty_for(kind: BlockKind) -> Option<BlockEntity> {
    match kind {
      BlockKind::Dispenser => {
        Some(BlockEntity::Dispenser(Container::new(DISPENSER_SLOTS)))
      }
      BlockKind::Dropper => {
        Some(BlockEntity::Dropper(Container::new(DISPENSER_SLOTS)))
      }
      BlockKind::Crafter => {
        Some(BlockEntity::Crafter(Container::new(CRAFTER_SLOTS)))
      }
      BlockKind::Hopper => Some(BlockEntity::Hopper(Hopper::new())),
      BlockKind::BrewingStand => {
        Some(BlockEntity::BrewingStand(Box::default()))
      }
      BlockKind::WingLoom => Some(BlockEntity::WingLoom(Box::default())),
      kind if kind.is_sign() => Some(BlockEntity::Sign(Box::default())),
      // R533: a pedestal of either kind keeps one item and a clock.
      kind if PedestalKind::of_block(kind).is_some() => {
        Some(BlockEntity::Pedestal(Box::default()))
      }
      // R535: a provision chest keeps its 27 slots in the chest's
      // container entity, as a barrel does. It is not a `keeps_store`
      // block, so no hopper or dropper reaches in.
      BlockKind::Barrel
      | BlockKind::ProvisionChest
      | BlockKind::ShulkerBox
      | BlockKind::DyedShulkerBox(_) => {
        Some(BlockEntity::Chest(Container::new(CHEST_SLOTS)))
      }
      kind if kind.is_chest() => {
        Some(BlockEntity::Chest(Container::new(CHEST_SLOTS)))
      }
      _ => None,
    }
  }

  /// The container of a chest, barrel, shulker box, dispenser, dropper, or
  /// crafter, or `None` for a furnace, whose slots are its input, fuel,
  /// and output.
  pub fn container(&self) -> Option<&Container> {
    match self {
      BlockEntity::Chest(c)
      | BlockEntity::Dispenser(c)
      | BlockEntity::Dropper(c)
      | BlockEntity::Crafter(c) => Some(c),
      BlockEntity::Hopper(h) => Some(h.store()),
      // R533: a pedestal is not a container, so a hopper, a dropper or
      // a comparator does not reach in: only the player's hands do.
      BlockEntity::Furnace(_)
      | BlockEntity::BrewingStand(_)
      | BlockEntity::Sign(_)
      | BlockEntity::Pedestal(_)
      | BlockEntity::Spawner(_)
      | BlockEntity::WingLoom(_)
      | BlockEntity::Lectern(_)
      | BlockEntity::Banner(_) => None,
    }
  }

  /// The container for writing, as `container` gives it.
  pub fn container_mut(&mut self) -> Option<&mut Container> {
    match self {
      BlockEntity::Chest(c)
      | BlockEntity::Dispenser(c)
      | BlockEntity::Dropper(c)
      | BlockEntity::Crafter(c) => Some(c),
      BlockEntity::Hopper(h) => Some(h.store_mut()),
      // R533: a pedestal is not a container, so a hopper, a dropper or
      // a comparator does not reach in: only the player's hands do.
      BlockEntity::Furnace(_)
      | BlockEntity::BrewingStand(_)
      | BlockEntity::Sign(_)
      | BlockEntity::Pedestal(_)
      | BlockEntity::Spawner(_)
      | BlockEntity::WingLoom(_)
      | BlockEntity::Lectern(_)
      | BlockEntity::Banner(_) => None,
    }
  }

  /// The analog reading of this block entity, from 0 to 15 (L2128, L2153;
  /// R364). A furnace reads its input, fuel, and output slots, and a
  /// hopper reads its store.
  pub fn fullness(&self, c: &Content) -> u8 {
    match self {
      BlockEntity::Furnace(f) => {
        signal(&[f.input.as_ref(), f.fuel.as_ref(), f.output.as_ref()], c)
      }
      BlockEntity::Chest(s)
      | BlockEntity::Dispenser(s)
      | BlockEntity::Dropper(s)
      | BlockEntity::Crafter(s) => container_signal(s, c),
      BlockEntity::Hopper(h) => container_signal(h.store(), c),
      BlockEntity::BrewingStand(b) => {
        let slots: Vec<Option<&ItemStack>> = b
          .bottles
          .iter()
          .map(Option::as_ref)
          .chain([b.ingredient.as_ref(), b.fuel.as_ref()])
          .collect();
        signal(&slots, c)
      }
      // A sign has no comparator reading: the spec's table of analog
      // blocks (L2153) lists no sign (R424).
      BlockEntity::Sign(_) => 0,
      // APPROX (R533): the spec's table of analog blocks lists no
      // pedestal, so it gives no reading.
      BlockEntity::Pedestal(_) => 0,
      // APPROX (R540): the spec's table of analog blocks lists no
      // spawner.
      BlockEntity::Spawner(_) => 0,
      // APPROX (R601): the loom is our own block, so it gives none. A
      // lectern gives none either, as it does without an entity.
      BlockEntity::WingLoom(_) | BlockEntity::Lectern(_) => 0,
      // The spec's table of analog blocks lists no banner (L2153; R652).
      BlockEntity::Banner(_) => 0,
    }
  }
}

impl ContentCodec for BlockEntity {
  fn encode(&self, w: &mut BinWriter, content: &Content) {
    match self {
      BlockEntity::Chest(chest) => {
        w.u8(CHEST_TAG);
        chest.encode(w, content);
      }
      BlockEntity::Furnace(furnace) => {
        w.u8(FURNACE_TAG);
        furnace.encode(w, content);
      }
      BlockEntity::Dispenser(c) => {
        w.u8(DISPENSER_TAG);
        c.encode(w, content);
      }
      BlockEntity::Dropper(c) => {
        w.u8(DROPPER_TAG);
        c.encode(w, content);
      }
      BlockEntity::Crafter(c) => {
        w.u8(CRAFTER_TAG);
        c.encode(w, content);
      }
      BlockEntity::Hopper(h) => {
        w.u8(HOPPER_TAG);
        h.encode(w, content);
      }
      BlockEntity::BrewingStand(b) => {
        w.u8(BREWING_TAG);
        b.encode(w, content);
      }
      BlockEntity::Sign(text) => match (text.finish(), text.glow_byte()) {
        (Some(finish), _) => {
          w.u8(FINISHED_SIGN_TAG);
          text.encode(w, content);
          for byte in finish {
            w.u8(byte);
          }
        }
        (None, 0) => {
          w.u8(SIGN_TAG);
          text.encode(w, content);
        }
        (None, glow) => {
          w.u8(GLOWING_SIGN_TAG);
          text.encode(w, content);
          w.u8(glow);
        }
      },
      BlockEntity::Pedestal(p) => {
        w.u8(PEDESTAL_TAG);
        p.encode(w, content);
      }
      BlockEntity::Spawner(s) => {
        w.u8(SPAWNER_TAG);
        s.encode(w);
      }
      BlockEntity::WingLoom(loom) => {
        w.u8(LOOM_TAG);
        loom.encode(w, content);
      }
      BlockEntity::Lectern(lectern) => {
        w.u8(LECTERN_TAG);
        lectern.encode(w);
      }
      BlockEntity::Banner(arms) => {
        w.u8(BANNER_TAG);
        arms.encode(w);
      }
    }
  }

  fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<BlockEntity, CodecError> {
    match r.u8()? {
      CHEST_TAG => Ok(BlockEntity::Chest(Container::decode(r, ctx)?)),
      FURNACE_TAG => {
        let furnace = Furnace::decode(r, ctx)?;
        Ok(BlockEntity::Furnace(Box::new(furnace)))
      }
      DISPENSER_TAG => {
        Ok(BlockEntity::Dispenser(Container::decode(r, ctx)?))
      }
      DROPPER_TAG => Ok(BlockEntity::Dropper(Container::decode(r, ctx)?)),
      CRAFTER_TAG => Ok(BlockEntity::Crafter(Container::decode(r, ctx)?)),
      HOPPER_TAG => Ok(BlockEntity::Hopper(Hopper::decode(r, ctx)?)),
      BREWING_TAG => {
        let stand = BrewingStand::decode(r, ctx)?;
        Ok(BlockEntity::BrewingStand(Box::new(stand)))
      }
      SIGN_TAG => {
        let text = SignText::decode(r, ctx)?;
        Ok(BlockEntity::Sign(Box::new(text)))
      }
      GLOWING_SIGN_TAG => {
        let text = SignText::decode(r, ctx)?.with_glow_byte(r.u8()?)?;
        Ok(BlockEntity::Sign(Box::new(text)))
      }
      FINISHED_SIGN_TAG => {
        let text = SignText::decode(r, ctx)?;
        let finish = [r.u8()?, r.u8()?, r.u8()?, r.u8()?];
        Ok(BlockEntity::Sign(Box::new(text.with_finish(finish)?)))
      }
      PEDESTAL_TAG => {
        let pedestal = Pedestal::decode(r, ctx)?;
        Ok(BlockEntity::Pedestal(Box::new(pedestal)))
      }
      SPAWNER_TAG => Ok(BlockEntity::Spawner(SpawnerEntity::decode(r)?)),
      LOOM_TAG => {
        let loom = WingLoom::decode(r, ctx)?;
        Ok(BlockEntity::WingLoom(Box::new(loom)))
      }
      LECTERN_TAG => Ok(BlockEntity::Lectern(Lectern::decode(r)?)),
      BANNER_TAG => {
        let arms = BannerArms::decode(r)?;
        if arms.is_plain() {
          return Err(CodecError::InvalidValue {
            what: BARE_BANNER_FIELD,
            value: 0,
          });
        }
        Ok(BlockEntity::Banner(arms))
      }
      tag => Err(CodecError::InvalidValue {
        what: TAG_FIELD,
        value: u64::from(tag),
      }),
    }
  }
}

/// The reading of a container of `slots` (L2128; R364). APPROX: the spec
/// gives the range 0 to 15 and no formula. This is the standard fill
/// rule: each held stack counts its count over its item's largest stack,
/// the sum is averaged over every slot, the mean is scaled to 14 and
/// floored, and 1 is added when anything is held. Empty reads 0 and full
/// reads 15. A container with no slots reads 0, and none is built.
fn signal(slots: &[Option<&ItemStack>], c: &Content) -> u8 {
  if slots.is_empty() {
    return 0;
  }
  let mut fill = 0.0_f64;
  for stack in slots.iter().flatten() {
    fill += f64::from(stack.count) / f64::from(stack.max_stack(c));
  }
  let mean = fill / slots.len() as f64;
  let level = ((mean * 14.0).floor() as u8).min(14);
  level + u8::from(fill > 0.0)
}

/// The reading of a container's slots, as `signal` gives it (R364).
fn container_signal(container: &Container, c: &Content) -> u8 {
  let slots: Vec<Option<&ItemStack>> =
    (0..container.len()).map(|i| container.slot(i)).collect();
  signal(&slots, c)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::ItemStack;
  use crate::SignSide;
  use haiku_content::{CookingStation, ItemKind, WoodType};

  fn content() -> &'static Content {
    Content::get()
  }

  fn round_trip(e: &BlockEntity) -> BlockEntity {
    let c = content();
    let mut w = BinWriter::new();
    e.encode(&mut w, c);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    let out = BlockEntity::decode(&mut r, &mut ctx).expect("decodes");
    r.finish().expect("no trailing bytes");
    out
  }

  #[test]
  fn chest_round_trips() {
    let c = content();
    let mut chest = Container::new(27);
    *chest.slot_mut(13) = Some(ItemStack::of(ItemKind::Diamond, 5, c));
    let e = BlockEntity::Chest(chest);
    assert_eq!(round_trip(&e), e);
  }

  #[test]
  fn r402_a_brewing_stand_round_trips_with_its_brew() {
    use haiku_content::{PotionBase, PotionTier, PotionType};
    let c = content();
    let awkward = PotionType::new(PotionBase::Awkward, PotionTier::Normal);
    let bottle =
      ItemStack::of(ItemKind::Potion, 1, c).with_potion(awkward, c);
    let mut stand = BrewingStand::new();
    stand.bottles[1] = Some(bottle);
    stand.ingredient = Some(ItemStack::of(ItemKind::Sugar, 4, c));
    stand.fuel = Some(ItemStack::of(ItemKind::BlazePowder, 2, c));
    stand.fuel_uses = 7;
    stand.brew_reagent = Some(ItemStack::of(ItemKind::Sugar, 1, c));
    stand.brew_left = 120;
    let e = BlockEntity::BrewingStand(Box::new(stand));
    assert_eq!(round_trip(&e), e);
  }

  #[test]
  fn r402_a_brewing_stand_is_empty_and_has_no_container() {
    let c = content();
    let e = BlockEntity::empty_for(BlockKind::BrewingStand)
      .expect("a brewing stand keeps a stand");
    assert!(matches!(e, BlockEntity::BrewingStand(_)));
    assert!(e.container().is_none(), "its slots are not a chest's");
    assert_eq!(e.fullness(c), 0, "an empty stand reads 0");
    let mut stand = BrewingStand::new();
    stand.fuel = Some(ItemStack::of(ItemKind::BlazePowder, 1, c));
    let full = BlockEntity::BrewingStand(Box::new(stand));
    assert!(full.fullness(c) > 0, "a held powder reads above 0");
  }

  #[test]
  fn r402_a_brew_timer_without_a_brew_is_refused() {
    let c = content();
    let mut stand = BrewingStand::new();
    stand.brew_left = 5;
    let e = BlockEntity::BrewingStand(Box::new(stand));
    let mut w = BinWriter::new();
    e.encode(&mut w, c);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    assert!(BlockEntity::decode(&mut r, &mut ctx).is_err());
  }

  #[test]
  fn furnace_round_trips() {
    let c = content();
    let mut f = Furnace::new(CookingStation::BlastFurnace);
    f.fuel = Some(ItemStack::of(ItemKind::Charcoal, 9, c));
    f.burn_left = 12;
    f.burn_total = 800;
    let e = BlockEntity::Furnace(Box::new(f));
    assert_eq!(round_trip(&e), e);
  }

  #[test]
  fn unknown_items_in_a_chest_are_reported() {
    let c = content();
    let mut w = BinWriter::new();
    w.u8(CHEST_TAG);
    w.u32(2);
    w.bool(true);
    w.str("no_such_item");
    w.u8(3);
    w.u16(0);
    w.bool(false);
    w.bool(false);
    w.u32(0);
    w.u8(0);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    let e = BlockEntity::decode(&mut r, &mut ctx).expect("decodes");
    assert_eq!(e, BlockEntity::Chest(Container::new(2)));
    assert_eq!(ctx.unknown_items, vec!["no_such_item".to_string()]);
  }

  #[test]
  fn decode_rejects_unknown_tags() {
    // Tag 13 is the glowing sign (R668), so 14 is the first unknown tag.
    let bytes = [14_u8];
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content());
    assert_eq!(
      BlockEntity::decode(&mut r, &mut ctx),
      Err(CodecError::InvalidValue {
        what: TAG_FIELD,
        value: 14,
      })
    );
  }

  #[test]
  fn r652_a_banner_keeps_its_layers_under_a_tag_of_its_own() {
    use haiku_content::{BannerLayer, BannerPattern, DyeColor};
    let c = content();
    let bare = BannerArms::plain(DyeColor::Red);
    let arms = bare.with_layer(BannerLayer {
      pattern: BannerPattern::Chevron,
      dye: DyeColor::White,
    });
    let entity = BlockEntity::Banner(arms);
    let mut w = BinWriter::new();
    entity.encode(&mut w, c);
    assert_eq!(w.into_bytes(), [12, 14, 1, 15, 0]);
    assert_eq!(round_trip(&entity), entity);
    // It is no container, and only its placing makes one.
    assert!(entity.container().is_none());
    assert_eq!(entity.fullness(c), 0);
    let banner = BlockKind::Banner(DyeColor::Red);
    assert_eq!(BlockEntity::empty_for(banner), None);
    // A record without a layer is never written, and none is read.
    let mut r = BinReader::new(&[12, 14, 0]);
    let mut ctx = DecodeContext::new(c);
    assert!(BlockEntity::decode(&mut r, &mut ctx).is_err());
  }

  #[test]
  fn r307_dispenser_dropper_and_crafter_round_trip() {
    let c = content();
    let mut grid = Container::new(DISPENSER_SLOTS);
    *grid.slot_mut(4) = Some(ItemStack::of(ItemKind::Arrow, 7, c));
    for e in [
      BlockEntity::Dispenser(grid.clone()),
      BlockEntity::Dropper(grid.clone()),
      BlockEntity::Crafter(grid.clone()),
    ] {
      assert_eq!(round_trip(&e), e, "{e:?}");
    }
  }

  #[test]
  fn r307_the_new_tags_follow_the_chest_and_furnace_tags() {
    let c = content();
    let bytes_of = |e: &BlockEntity| {
      let mut w = BinWriter::new();
      e.encode(&mut w, c);
      w.into_bytes()
    };
    let grid = Container::new(DISPENSER_SLOTS);
    assert_eq!(bytes_of(&BlockEntity::Dispenser(grid.clone()))[0], 2);
    assert_eq!(bytes_of(&BlockEntity::Dropper(grid.clone()))[0], 3);
    assert_eq!(bytes_of(&BlockEntity::Crafter(grid))[0], 4);
  }

  #[test]
  fn r307_empty_for_gives_the_grid_stores_and_the_chest_stores() {
    let dispenser = BlockEntity::empty_for(BlockKind::Dispenser);
    let dropper = BlockEntity::empty_for(BlockKind::Dropper);
    let crafter = BlockEntity::empty_for(BlockKind::Crafter);
    let barrel = BlockEntity::empty_for(BlockKind::Barrel);
    let shulker = BlockEntity::empty_for(BlockKind::ShulkerBox);
    let chest = BlockEntity::empty_for(BlockKind::Chest);
    assert_eq!(dispenser, Some(BlockEntity::Dispenser(Container::new(9))));
    assert_eq!(dropper, Some(BlockEntity::Dropper(Container::new(9))));
    assert_eq!(crafter, Some(BlockEntity::Crafter(Container::new(9))));
    assert_eq!(barrel, Some(BlockEntity::Chest(Container::new(27))));
    assert_eq!(shulker, Some(BlockEntity::Chest(Container::new(27))));
    assert_eq!(chest, Some(BlockEntity::Chest(Container::new(27))));
    assert_eq!(BlockEntity::empty_for(BlockKind::Furnace), None);
    assert_eq!(BlockEntity::empty_for(BlockKind::Air), None);
  }

  #[test]
  fn r307_a_furnace_has_no_container_and_a_grid_store_has_nine_slots() {
    let station = CookingStation::Furnace;
    let mut furnace =
      BlockEntity::Furnace(Box::new(Furnace::new(station)));
    assert!(furnace.container().is_none());
    assert!(furnace.container_mut().is_none());
    let mut crafter = BlockEntity::Crafter(Container::new(CRAFTER_SLOTS));
    assert_eq!(crafter.container().map(Container::len), Some(9));
    assert!(crafter.container_mut().is_some());
  }

  #[test]
  fn r308_a_hopper_round_trips_with_its_store_and_cooldown() {
    let c = content();
    let mut hopper = Hopper::new();
    *hopper.store_mut().slot_mut(1) =
      Some(ItemStack::of(ItemKind::Stick, 9, c));
    hopper.start_cooldown();
    let e = BlockEntity::Hopper(hopper);
    assert_eq!(round_trip(&e), e);
  }

  #[test]
  fn r308_the_hopper_tag_follows_the_crafter_tag() {
    let c = content();
    let mut w = BinWriter::new();
    BlockEntity::Hopper(Hopper::new()).encode(&mut w, c);
    assert_eq!(w.into_bytes()[0], 5);
  }

  #[test]
  fn r308_empty_for_a_hopper_gives_five_slots_and_no_cooldown() {
    let hopper = BlockEntity::empty_for(BlockKind::Hopper);
    assert_eq!(hopper, Some(BlockEntity::Hopper(Hopper::new())));
    let mut e = BlockEntity::Hopper(Hopper::new());
    assert_eq!(e.container().map(Container::len), Some(5));
    assert!(e.container_mut().is_some(), "a hopper keeps a store");
  }

  /// A full stack of sticks, the largest stack of this test's item.
  fn full_stick(c: &Content) -> ItemStack {
    let max = ItemStack::of(ItemKind::Stick, 1, c).max_stack(c);
    ItemStack::of(ItemKind::Stick, max, c)
  }

  #[test]
  fn r364_an_empty_chest_reads_0() {
    let e = BlockEntity::Chest(Container::new(27));
    assert_eq!(e.fullness(content()), 0, "nothing held reads 0");
  }

  #[test]
  fn r364_a_full_chest_reads_15() {
    let c = content();
    let mut chest = Container::new(27);
    for i in 0..27 {
      *chest.slot_mut(i) = Some(full_stick(c));
    }
    assert_eq!(BlockEntity::Chest(chest).fullness(c), 15, "full is 15");
  }

  #[test]
  fn r364_a_half_full_chest_reads_8() {
    let c = content();
    let mut chest = Container::new(27);
    for i in 0..14 {
      *chest.slot_mut(i) = Some(full_stick(c));
    }
    // Mean fill 14 over 27, scaled to 14 and floored: 7, plus 1 held.
    assert_eq!(BlockEntity::Chest(chest).fullness(c), 8);
  }

  #[test]
  fn r364_any_held_item_reads_at_least_1() {
    let c = content();
    let mut chest = Container::new(27);
    *chest.slot_mut(26) = Some(ItemStack::of(ItemKind::Stick, 1, c));
    assert_eq!(BlockEntity::Chest(chest).fullness(c), 1);
  }

  #[test]
  fn r364_a_furnace_reads_its_input_fuel_and_output_slots() {
    let c = content();
    let mut f = Furnace::new(CookingStation::Furnace);
    f.fuel = Some(full_stick(c));
    // One full slot of three: mean 1 over 3, scaled: 4, plus 1 held.
    assert_eq!(BlockEntity::Furnace(Box::new(f)).fullness(c), 5);
  }

  #[test]
  fn r364_a_hopper_reads_its_store() {
    let c = content();
    let mut hopper = Hopper::new();
    *hopper.store_mut().slot_mut(0) = Some(full_stick(c));
    // One full slot of five: mean 1 over 5, scaled: 2, plus 1 held.
    assert_eq!(BlockEntity::Hopper(hopper).fullness(c), 3);
  }

  #[test]
  fn r364_a_container_with_no_slots_reads_0() {
    assert_eq!(BlockEntity::Chest(Container::new(0)).fullness(content()), 0);
  }

  #[test]
  fn r424_a_sign_round_trips_with_its_lines_on_each_side() {
    let mut text = SignText::default();
    text.set_line(SignSide::Front, 0, "Spawn");
    text.set_line(SignSide::Front, 3, "north");
    text.set_line(SignSide::Back, 1, "back");
    let e = BlockEntity::Sign(Box::new(text));
    assert_eq!(round_trip(&e), e);
  }

  #[test]
  fn r424_a_sign_has_no_container_and_reads_0() {
    let c = content();
    let mut e = BlockEntity::Sign(Box::default());
    assert!(e.container().is_none(), "a sign keeps text, not slots");
    assert!(e.container_mut().is_none());
    assert_eq!(e.fullness(c), 0, "the spec gives no sign reading");
  }

  #[test]
  fn r424_empty_for_each_sign_form_gives_an_empty_sign() {
    let oak = WoodType::Oak;
    let forms = [
      BlockKind::WoodSign(oak),
      BlockKind::WoodWallSign(oak),
      BlockKind::WoodHangingSign(oak),
      BlockKind::WoodWallHangingSign(oak),
    ];
    for kind in forms {
      assert_eq!(
        BlockEntity::empty_for(kind),
        Some(BlockEntity::Sign(Box::default())),
        "{kind:?}"
      );
    }
  }

  #[test]
  fn r424_the_sign_tag_follows_the_brewing_stand_tag() {
    let c = content();
    let mut w = BinWriter::new();
    BlockEntity::Sign(Box::default()).encode(&mut w, c);
    assert_eq!(w.into_bytes()[0], 7);
  }

  #[test]
  fn r668_a_glowing_sign_is_the_old_record_with_a_byte_at_its_end() {
    let c = content();
    let bytes_of = |text: &SignText| {
      let mut w = BinWriter::new();
      BlockEntity::Sign(Box::new(text.clone())).encode(&mut w, c);
      w.into_bytes()
    };
    let mut text = SignText::default();
    text.set_line(SignSide::Front, 0, "Spawn");
    let plain = bytes_of(&text);
    assert_eq!(plain[0], 7, "a sign that does not glow, as before");
    text.set_glow(SignSide::Front, true);
    let glowing = bytes_of(&text);
    assert_eq!(glowing[0], 13);
    assert_eq!(glowing[1..plain.len()], plain[1..]);
    assert_eq!(glowing[plain.len()..], [1], "the front");
    let e = BlockEntity::Sign(Box::new(text));
    assert_eq!(round_trip(&e), e);
  }

  #[test]
  fn r686_a_dyed_or_waxed_sign_keeps_its_finish_and_others_their_record() {
    use haiku_content::DyeColor;
    let c = content();
    let bytes_of = |text: &SignText| {
      let mut w = BinWriter::new();
      BlockEntity::Sign(Box::new(text.clone())).encode(&mut w, c);
      w.into_bytes()
    };
    let mut text = SignText::default();
    text.set_line(SignSide::Front, 0, "Spawn");
    let plain = bytes_of(&text);
    assert!(text.set_dye(SignSide::Front, DyeColor::Cyan));
    assert!(!text.set_dye(SignSide::Front, DyeColor::Cyan), "it is cyan");
    let dyed = bytes_of(&text);
    assert_eq!(dyed[0], 14);
    assert_eq!(dyed[1..plain.len()], plain[1..]);
    assert_eq!(dyed[plain.len()..], [0, 9, 15, 0], "cyan, black, no wax");
    let e = BlockEntity::Sign(Box::new(text.clone()));
    assert_eq!(round_trip(&e), e);
    // Dyed black it is as it was before.
    assert!(text.set_dye(SignSide::Front, DyeColor::Black));
    assert_eq!(bytes_of(&text), plain);
    assert!(text.wax() && !text.wax(), "wax holds once");
    text.set_glow(SignSide::Back, true);
    let e = BlockEntity::Sign(Box::new(text.clone()));
    assert_eq!(round_trip(&e), e);
    assert_eq!(bytes_of(&text)[plain.len()..], [2, 15, 15, 1]);
    for bad in [[4, 15, 15, 0], [0, 16, 15, 0], [0, 15, 15, 2]] {
      assert!(text.clone().with_finish(bad).is_err(), "{bad:?}");
    }
  }

  #[test]
  fn r533_a_pedestal_of_either_kind_keeps_a_pedestal_entity() {
    let c = content();
    for kind in [BlockKind::Pedestal, BlockKind::KeystonePedestal] {
      let e = BlockEntity::empty_for(kind).expect("a pedestal keeps one");
      assert_eq!(e, BlockEntity::Pedestal(Box::default()));
      // A hopper, a dropper or a comparator finds no container in it.
      assert!(e.container().is_none());
      assert_eq!(e.fullness(c), 0);
    }
  }

  #[test]
  fn r533_a_pedestal_item_comes_back_when_the_block_breaks() {
    let c = content();
    let mut p = Pedestal::new();
    p.set(ItemStack::of(ItemKind::EyeOfEnder, 1, c));
    let out = crate::drops_with_contents(
      Vec::new(),
      BlockEntity::Pedestal(Box::new(p)),
      c,
    );
    assert_eq!(out, vec![ItemStack::of(ItemKind::EyeOfEnder, 1, c)]);
  }

  #[test]
  fn r540_a_spawner_round_trips_under_tag_nine() {
    let e = BlockEntity::Spawner(SpawnerEntity::with_range(
      haiku_content::MobKind::Vex,
      17,
    ));
    let mut w = BinWriter::new();
    e.encode(&mut w, content());
    let bytes = w.into_bytes();
    assert_eq!(bytes[0], 9, "the tag follows the pedestal's 8");
    assert_eq!(round_trip(&e), e);
  }

  #[test]
  fn r540_a_spawner_has_no_container_no_reading_and_no_empty_form() {
    let e = BlockEntity::Spawner(SpawnerEntity::new(
      haiku_content::MobKind::Vex,
    ));
    assert!(e.container().is_none());
    assert_eq!(e.fullness(content()), 0);
    // A Spawner block made by a player or the generator has no entity
    // until the session seeds one.
    assert!(BlockEntity::empty_for(BlockKind::Spawner).is_none());
  }

  /// The bytes of `e`.
  fn bytes_of(e: &BlockEntity) -> Vec<u8> {
    let mut w = BinWriter::new();
    e.encode(&mut w, content());
    w.into_bytes()
  }

  #[test]
  fn r601_a_wing_loom_round_trips_under_tag_ten() {
    let c = content();
    let fruit = ItemKind::Food(haiku_content::FoodKind::ChorusFruit);
    let e = BlockEntity::WingLoom(Box::new(WingLoom {
      fruit: Some(ItemStack::of(fruit, 9, c)),
      wings: None,
      work_left: 123,
    }));
    assert_eq!(bytes_of(&e)[0], 10, "the tag follows the spawner's 9");
    assert_eq!(round_trip(&e), e);
  }

  #[test]
  fn r601_a_lectern_round_trips_under_tag_eleven() {
    let e = BlockEntity::Lectern(Lectern {
      book: Some(crate::BookId::WarmWater),
      fixed: true,
    });
    assert_eq!(bytes_of(&e), [11, 2, 1], "the tag follows the loom's 10");
    assert_eq!(round_trip(&e), e);
  }

  #[test]
  fn r601_a_loom_starts_empty_and_a_lectern_has_no_empty_form() {
    let c = content();
    let loom = BlockEntity::empty_for(BlockKind::WingLoom);
    assert_eq!(loom, Some(BlockEntity::WingLoom(Box::default())));
    let bare = BlockEntity::Lectern(Lectern::default());
    for e in [loom.expect("a loom keeps one"), bare] {
      assert!(e.container().is_none(), "its slots are not a chest's");
      assert_eq!(e.fullness(c), 0);
    }
    // One that a player or a villager sets down behaves as before.
    assert!(BlockEntity::empty_for(BlockKind::Lectern).is_none());
  }

  #[test]
  fn r601_the_block_of_a_loom_tells_when_it_loses_its_entity() {
    use haiku_content::StateFlags;
    let c = content();
    let state = c.blocks.default_state(BlockKind::WingLoom);
    let flags = c.blocks.info(state).flags;
    assert!(flags.contains(StateFlags::HAS_BLOCK_ENTITY));
  }

  #[test]
  fn r535_a_provision_chest_keeps_a_chest_container_with_its_kit() {
    let c = content();
    let e = BlockEntity::empty_for(BlockKind::ProvisionChest)
      .expect("a provision chest keeps a container");
    assert_eq!(e, BlockEntity::Chest(Container::new(27)));
    let BlockEntity::Chest(mut chest) = e else {
      panic!("a chest container");
    };
    *chest.slot_mut(2) =
      Some(ItemStack::of(ItemKind::Bow, 1, c).with_vanishing(c));
    *chest.slot_mut(3) = Some(ItemStack::of(ItemKind::Arrow, 32, c));
    let saved = BlockEntity::Chest(chest);
    assert_eq!(round_trip(&saved), saved);
  }
}
