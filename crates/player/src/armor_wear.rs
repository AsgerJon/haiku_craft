//! Armour wear: a hit that armour reduces costs each worn piece
//! durability, and a piece that runs out breaks (Spec 10.2.3 step A
//! (L4672); R560).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::ArmorPiece;
use haiku_core::Rng;
use haiku_items::ArmorStats;

use crate::player::Player;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Player {
  /// The worn armour pieces that broke since the last call (R560). The
  /// game plays the sound of a breaking item from it.
  pub fn take_broken(&mut self) -> u32 {
    std::mem::take(&mut self.broken)
  }

  /// Wears each worn armour piece after a hit of `struck` points: a
  /// quarter of the points, rounded down, at least 1 (Spec 10.2.3
  /// step A (L4672); R560). A piece counts only in its own slot
  /// (L2553), as in `ArmorStats::of`. A head and wings sit in armour
  /// slots and are no armour, so a hit does not wear them (R530; the
  /// elytra spec, "Item"). Unbreaking spares points through
  /// `ItemStack::wear` (L4877). A piece that breaks leaves its slot
  /// and is counted for `take_broken`.
  ///
  /// APPROX: the armour of a player with infinite materials does not
  /// wear, as his tools (R512) and his wings (R558) do not. The spec
  /// names no rule for it.
  ///
  /// # Panics
  ///
  /// When `struck` is not above 0.
  pub(crate) fn wear_armor(&mut self, struck: f32, rng: &mut Rng) {
    if self.abilities.infinite_materials {
      return;
    }
    let c = self.content();
    let wear = ArmorStats::wear(struck);
    for piece in ArmorPiece::ALL {
      let slot = self.inventory.worn_mut(piece);
      let Some(stack) = slot.as_mut() else {
        continue;
      };
      let Some((worn, _)) = stack.def(c).armor else {
        continue;
      };
      if worn != piece {
        continue;
      }
      if stack.wear(wear, c, rng) {
        *slot = None;
        self.broken += 1;
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::effect_instance::EffectInstance;
  use crate::game_mode::GameMode;
  use crate::item_use_state::ItemUseState;
  use crate::player_input::PlayerInput;
  use crate::player_tick_context::PlayerTickContext;
  use haiku_content::{
    ArmorMaterial, BlockKind, BlockStateId, Content, DamageSource,
    DamageType, Enchantment, HeadKind, ItemKind, ItemUse, PropertyKey,
    RockKind, StatusEffect,
  };
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Vec3};
  use haiku_items::{BlockEntities, Hand, ItemStack, PlayerInventory};
  use haiku_world::{Chunk, SetBlockFlags, World};

  /// A new player of `mode` at the origin.
  fn player(mode: GameMode) -> Player {
    Player::new(Vec3::ZERO, mode, Content::get())
  }

  /// A world with one empty loaded chunk, as `r363_world` of player.rs.
  fn world() -> World {
    let mut w = World::new(0, Rng::new(0), Content::get());
    w.insert_chunk(Chunk::new(
      ChunkPos::new(0, 0),
      DimensionHeights::OVERWORLD,
    ));
    w
  }

  /// Puts one armour piece of `material` in its slot, with `enchants`.
  fn dress(
    p: &mut Player,
    piece: ArmorPiece,
    material: ArmorMaterial,
    enchants: Vec<(Enchantment, u8)>,
  ) {
    let c = Content::get();
    let kind = ItemKind::Armor(piece, material);
    let stack = ItemStack::of(kind, 1, c).with_enchants(enchants, c);
    *p.inventory.worn_mut(piece) = Some(stack);
  }

  /// A survival player in a full set of `material`.
  fn in_full(material: ArmorMaterial) -> Player {
    let mut p = player(GameMode::Survival);
    for piece in ArmorPiece::ALL {
      dress(&mut p, piece, material, Vec::new());
    }
    p
  }

  /// The wear of what is worn as `piece`, or None for an empty slot.
  fn damage(p: &Player, piece: ArmorPiece) -> Option<u16> {
    let slot = PlayerInventory::ARMOR.start + piece.index();
    p.inventory.slot(slot).map(|s| s.damage)
  }

  /// Hits `p` with `amount` points of `kind`, outside any window, and
  /// returns the health it took.
  fn hit(
    p: &mut Player,
    w: &mut World,
    kind: DamageType,
    amount: f32,
  ) -> f32 {
    p.damage_window.invul_ticks = 0;
    let src = DamageSource::new(kind);
    p.hurt(&src, amount, w, &mut Rng::new(0)).dealt
  }

  /// Sets the cell at `pos` to `s`.
  fn put(w: &mut World, pos: BlockPos, s: BlockStateId) {
    w.set_block(pos, s, SetBlockFlags::RAW)
      .expect("the column lies in a loaded chunk");
  }

  /// A stone floor over the chunk and a lava pool two cells deep over x
  /// and z 6 to 10, as `issue_lava_world` of player.rs. Natural
  /// regeneration is off, so every hit shows in the health.
  fn lava_world() -> World {
    let blocks = &Content::get().blocks;
    let mut w = world();
    w.rules.natural_regeneration = false;
    let stone = blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for x in 0..16 {
      for z in 0..16 {
        put(&mut w, BlockPos::new(x, 0, z), stone);
      }
    }
    let still = blocks.default_state(BlockKind::Lava);
    let lava = blocks.with_value(still, PropertyKey::Level, 0);
    for x in 6..=10 {
      for z in 6..=10 {
        for y in 1..=2 {
          put(&mut w, BlockPos::new(x, y, z), lava);
        }
      }
    }
    w
  }

  /// Runs one player tick without input in `w`.
  fn idle_tick(p: &mut Player, w: &mut World) {
    let mut blocks = BlockEntities::new();
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    p.tick(&PlayerInput::default(), &mut ctx);
  }

  #[test]
  fn r560_a_hit_wears_each_worn_piece_by_a_quarter_at_least_one() {
    // [L4672]: 4 points wear each piece by 1, and 10 points by 2.
    let mut w = world();
    let mut p = in_full(ArmorMaterial::Iron);
    hit(&mut p, &mut w, DamageType::PlayerAttack, 4.0);
    for piece in ArmorPiece::ALL {
      assert_eq!(damage(&p, piece), Some(1), "{piece:?}");
    }
    hit(&mut p, &mut w, DamageType::PlayerAttack, 10.0);
    for piece in ArmorPiece::ALL {
      assert_eq!(damage(&p, piece), Some(3), "{piece:?}");
    }
    assert!(!p.dead, "both hits leave him alive");
    assert_eq!(p.take_broken(), 0, "no piece broke");
  }

  #[test]
  fn r560_a_hit_below_four_points_wears_each_piece_by_one() {
    // [L4672]: "at least 1". A cactus hit is 1 point.
    let mut w = world();
    let mut p = in_full(ArmorMaterial::Leather);
    hit(&mut p, &mut w, DamageType::Cactus, 1.0);
    for piece in ArmorPiece::ALL {
      assert_eq!(damage(&p, piece), Some(1), "{piece:?}");
    }
  }

  #[test]
  fn r560_a_type_that_ignores_armour_wears_nothing() {
    // [L4575]: armour is skipped, and the pieces do not wear.
    let mut w = world();
    let mut p = in_full(ArmorMaterial::Iron);
    let kinds = [
      DamageType::Fall,
      DamageType::Magic,
      DamageType::OnFire,
      DamageType::FlyIntoWall,
    ];
    for kind in kinds {
      assert!(kind.ignores_armor(), "{kind:?}");
      hit(&mut p, &mut w, kind, 2.0);
    }
    assert!((p.health - 12.0).abs() < 1e-4, "all four hits land");
    for piece in ArmorPiece::ALL {
      assert_eq!(damage(&p, piece), Some(0), "{piece:?}");
    }
  }

  #[test]
  fn r703_against_the_blast_of_a_crystal_only_resistance_helps() {
    // The owner: magic, against which armour does nothing, "Only the
    // resistance status effect will". Protection takes its part of any
    // other magic (L4682), and none of this one.
    let mut w = world();
    let warded = || {
      let mut p = player(GameMode::Survival);
      for piece in ArmorPiece::ALL {
        let ward = vec![(Enchantment::Protection, 4)];
        dress(&mut p, piece, ArmorMaterial::Netherite, ward);
      }
      p
    };
    let magic = DamageSource::new(DamageType::Magic);
    let mut rng = Rng::new(0);
    let mut p = warded();
    let dealt = p.hurt(&magic, 10.0, &mut w, &mut rng).dealt;
    assert!((dealt - 3.6).abs() < 1e-4, "16 of 25 points: {dealt}");
    let blast = magic.past_enchantments();
    let mut p = warded();
    let dealt = p.hurt(&blast, 10.0, &mut w, &mut rng).dealt;
    assert!((dealt - 10.0).abs() < 1e-4, "{dealt}");
    for piece in ArmorPiece::ALL {
      assert_eq!(damage(&p, piece), Some(0), "{piece:?} does not wear");
    }
    let mut p = warded();
    let two = EffectInstance::timed(StatusEffect::Resistance, 1, 200);
    p.effects.add(two);
    let dealt = p.hurt(&blast, 10.0, &mut w, &mut rng).dealt;
    assert!((dealt - 6.0).abs() < 1e-4, "Resistance II: {dealt}");
  }

  #[test]
  fn r560_a_piece_on_its_last_point_breaks_and_leaves_its_slot() {
    // [L2575]: a leather helmet has 55 points; the 55th breaks it.
    let mut w = world();
    let mut p = player(GameMode::Survival);
    let (leather, iron) = (ArmorMaterial::Leather, ArmorMaterial::Iron);
    dress(&mut p, ArmorPiece::Helmet, leather, Vec::new());
    dress(&mut p, ArmorPiece::Chestplate, iron, Vec::new());
    let helmet = p.inventory.worn_mut(ArmorPiece::Helmet);
    helmet.as_mut().expect("worn").damage = 54;
    hit(&mut p, &mut w, DamageType::PlayerAttack, 4.0);
    assert_eq!(damage(&p, ArmorPiece::Helmet), None, "it broke");
    assert_eq!(damage(&p, ArmorPiece::Chestplate), Some(1));
    assert_eq!(p.take_broken(), 1, "one piece broke");
    assert_eq!(p.take_broken(), 0, "and it is told once");
  }

  #[test]
  fn r560_a_piece_that_breaks_does_not_soften_its_last_hit() {
    // APPROX (R560): the pieces wear before the armour reduces
    // (L4672), so the broken chestplate has left its slot by then.
    let mut w = world();
    let mut p = player(GameMode::Survival);
    let iron = ArmorMaterial::Iron;
    dress(&mut p, ArmorPiece::Chestplate, iron, Vec::new());
    let plate = p.inventory.worn_mut(ArmorPiece::Chestplate);
    plate.as_mut().expect("worn").damage = 239;
    let dealt = hit(&mut p, &mut w, DamageType::PlayerAttack, 4.0);
    assert_eq!(damage(&p, ArmorPiece::Chestplate), None);
    assert!((dealt - 4.0).abs() < 1e-6, "no armour is left: {dealt}");
  }

  #[test]
  fn r560_a_head_and_wings_take_no_wear_from_a_hit() {
    // A head has no durability (R530), and wings wear in flight only
    // (the elytra spec, "Item"). Both sit in armour slots.
    let c = Content::get();
    let mut w = world();
    let mut p = player(GameMode::Survival);
    let head = ItemKind::Head(HeadKind::Skeleton);
    *p.inventory.worn_mut(ArmorPiece::Helmet) =
      Some(ItemStack::of(head, 1, c));
    *p.inventory.worn_mut(ArmorPiece::Chestplate) =
      Some(ItemStack::of(ItemKind::Elytra, 1, c));
    let iron = ArmorMaterial::Iron;
    dress(&mut p, ArmorPiece::Boots, iron, Vec::new());
    hit(&mut p, &mut w, DamageType::PlayerAttack, 8.0);
    assert_eq!(damage(&p, ArmorPiece::Helmet), Some(0), "a head");
    assert_eq!(damage(&p, ArmorPiece::Chestplate), Some(0));
    assert_eq!(damage(&p, ArmorPiece::Boots), Some(2));
  }

  #[test]
  fn r560_a_hit_inside_the_window_wears_by_its_excess_only() {
    // [L4660], [L4672]: inside the window only the points above the
    // last hit are dealt, and the pieces wear by those.
    let mut w = world();
    let mut p = player(GameMode::Survival);
    let diamond = ArmorMaterial::Diamond;
    dress(&mut p, ArmorPiece::Chestplate, diamond, Vec::new());
    let src = DamageSource::new(DamageType::PlayerAttack);
    let mut rng = Rng::new(0);
    p.hurt(&src, 4.0, &mut w, &mut rng);
    assert_eq!(damage(&p, ArmorPiece::Chestplate), Some(1));
    p.hurt(&src, 12.0, &mut w, &mut rng);
    assert_eq!(damage(&p, ArmorPiece::Chestplate), Some(3));
    p.hurt(&src, 12.0, &mut w, &mut rng);
    assert_eq!(damage(&p, ArmorPiece::Chestplate), Some(3));
  }

  #[test]
  fn r560_unbreaking_spares_a_share_of_the_wear() {
    // [L4877]: armour at level 3 ignores 30 percent of each point, so
    // about 70 of 100 points land.
    let mut w = world();
    let mut p = player(GameMode::Survival);
    let lasting = vec![(Enchantment::Unbreaking, 3)];
    let diamond = ArmorMaterial::Diamond;
    dress(&mut p, ArmorPiece::Chestplate, diamond, lasting);
    let src = DamageSource::new(DamageType::PlayerAttack);
    let mut rng = Rng::new(5);
    for _ in 0..100 {
      p.damage_window.invul_ticks = 0;
      p.health = 20.0;
      p.hurt(&src, 4.0, &mut w, &mut rng);
    }
    let landed = damage(&p, ArmorPiece::Chestplate).expect("worn");
    assert!((45..100).contains(&landed), "about 70, got {landed}");
  }

  #[test]
  fn r560_infinite_materials_keep_the_armour_from_wearing() {
    // APPROX (R560). A creative player is immune to every type that
    // armour reduces, so the test lifts the immunity to reach the rule.
    let mut w = world();
    let mut p = player(GameMode::Creative);
    p.abilities.invulnerable = false;
    let iron = ArmorMaterial::Iron;
    dress(&mut p, ArmorPiece::Chestplate, iron, Vec::new());
    hit(&mut p, &mut w, DamageType::PlayerAttack, 8.0);
    assert!(p.health < 20.0, "the hit lands");
    assert_eq!(damage(&p, ArmorPiece::Chestplate), Some(0));
  }

  #[test]
  fn r560_the_armour_of_a_kit_wears_like_any_other() {
    let c = Content::get();
    let mut w = world();
    let mut p = player(GameMode::Survival);
    let helmet = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron);
    *p.inventory.worn_mut(ArmorPiece::Helmet) =
      Some(ItemStack::of(helmet, 1, c).with_vanishing(c));
    hit(&mut p, &mut w, DamageType::PlayerAttack, 4.0);
    let head = PlayerInventory::ARMOR.start;
    let worn = p.inventory.slot(head).expect("still worn");
    assert_eq!(worn.damage, 1);
    assert!(worn.vanishes_on_death(), "the curse stays (R666)");
  }

  #[test]
  fn r560_a_blocked_hit_wears_the_shield_and_not_the_armour() {
    // [L4658]: the shield stops the hit before the armour step.
    let c = Content::get();
    let mut w = world();
    let mut p = player(GameMode::Survival);
    let iron = ArmorMaterial::Iron;
    dress(&mut p, ArmorPiece::Chestplate, iron, Vec::new());
    *p.inventory.hand_mut(Hand::Off) =
      Some(ItemStack::of(ItemKind::Shield, 1, c));
    p.using = Some(ItemUseState {
      hand: Hand::Off,
      item: c.items.id(ItemKind::Shield),
      ticks: 5,
      kind: ItemUse::Block,
    });
    let front = p.body.pos + Vec3::from_angles(p.body.yaw, 0.0);
    let src = DamageSource::new(DamageType::MobAttack).at(front);
    let out = p.hurt(&src, 4.0, &mut w, &mut Rng::new(0));
    assert!(out.blocked, "the raised shield stops the hit");
    let held = p.inventory.hand(Hand::Off).expect("the shield is held");
    assert_eq!(held.damage, 5, "1 plus the 4 points blocked (L4747)");
    assert_eq!(damage(&p, ArmorPiece::Chestplate), Some(0));
  }

  #[test]
  fn r560_a_lava_hit_wears_the_armour_and_a_burn_hit_does_not() {
    // The lava and fire spec, section 6: armour that reduces a hit
    // loses durability by it, and burning is not reduced by armour.
    // The run is that of `heat_h10` of player.rs: one tick on the floor
    // of the pool, then 300 ticks on the dry floor.
    let mut w = lava_world();
    let pool = Vec3::new(8.5, 1.0, 8.5);
    let mut p = Player::new(pool, GameMode::Survival, Content::get());
    for piece in ArmorPiece::ALL {
      dress(&mut p, piece, ArmorMaterial::Diamond, Vec::new());
    }
    idle_tick(&mut p, &mut w);
    assert!(p.health < 20.0, "the lava hit lands");
    for piece in ArmorPiece::ALL {
      assert_eq!(damage(&p, piece), Some(1), "{piece:?} in lava");
    }
    p.body.pos = Vec3::new(2.5, 1.0, 2.5);
    let mut burns = 0;
    let mut last = p.health;
    for _ in 0..300 {
      idle_tick(&mut p, &mut w);
      if p.health < last {
        burns += 1;
      }
      last = p.health;
    }
    assert_eq!(burns, 14, "fourteen burn hits");
    for piece in ArmorPiece::ALL {
      assert_eq!(damage(&p, piece), Some(1), "{piece:?} burning");
    }
  }
}
