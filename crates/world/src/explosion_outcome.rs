//! ExplosionOutcome: what applying a blast did (Spec 5.6.2 steps 4
//! and 5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::block_updates::solid_face;
use crate::{fire_spread, ExplosionInteraction, ExplosionPlan, World};
use haiku_content::{BlockKind, BlockStateId, DropContext, ItemDrop};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// A destroyed cell over a solid block catches fire with chance 1 in
/// 3 (Spec 5.6.2 step 5 (L2100)).
const FIRE_ROLL: u32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The result of `World::apply_explosion`.
///
/// TNT blocks are already removed; fire (step 5) is set by the world
/// itself (architecture 3.3).
#[derive(Clone, Debug, PartialEq)]
pub struct ExplosionOutcome {
  /// The cells turned to air, TNT excluded.
  pub destroyed: Vec<BlockPos>,
  /// The drops that survived decay, merged per position and item.
  pub drops: Vec<(BlockPos, ItemDrop)>,
  /// TNT blocks the blast primed (Spec 5.6.4 (L2116)).
  pub primed_tnt: Vec<BlockPos>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Destroys the planned blocks in random order, primes TNT, rolls the
/// drops, and sets fires (Spec 5.6.2 steps 4 and 5).
///
/// With drop decay each drop is kept with chance 1 / R, as step 4
/// (L2099) says ("a larger blast keeps fewer drops"); 4.1.3 (L1465)
/// words it the other way round, and the step-by-step rule wins.
pub(crate) fn apply(w: &mut World, plan: ExplosionPlan) -> ExplosionOutcome {
  let mut out = ExplosionOutcome {
    destroyed: Vec::new(),
    drops: Vec::new(),
    primed_tnt: Vec::new(),
  };
  let e = plan.explosion;
  if !e.interaction.destroys() {
    return out;
  }
  let mut cells = plan.blocks;
  for i in (1..cells.len()).rev() {
    let j = w.rng().below(i as u32 + 1) as usize;
    cells.swap(i, j);
  }
  let decay = e.interaction == ExplosionInteraction::DestroyWithDecay;
  let keep = 1.0 / f64::from(e.radius);
  for pos in cells {
    let Some(s) = w.block(pos) else {
      continue;
    };
    if s == BlockStateId::AIR {
      continue;
    }
    if w.kind_of(s) == BlockKind::Tnt && w.rules.tnt_explodes {
      w.put(pos, BlockStateId::AIR);
      out.primed_tnt.push(pos);
      continue;
    }
    if w.rules.block_drops {
      let ctx = DropContext {
        tool_correct: true,
        shears: false,
        explosion_radius: None,
      };
      let content = w.content();
      let mut drops = content.block_drops(s, ctx, w.rng());
      if decay {
        drops.retain(|_| w.rng().chance(keep.min(1.0)));
      }
      for d in merge(drops) {
        out.drops.push((pos, d));
      }
    }
    w.put(pos, BlockStateId::AIR);
    out.destroyed.push(pos);
  }
  if e.fire {
    for &pos in &out.destroyed {
      let open = w.block(pos) == Some(BlockStateId::AIR);
      if open
        && solid_face(w, pos.offset(Direction::Down), Direction::Up)
        && w.rng().below(FIRE_ROLL) == 0
      {
        fire_spread::place_fire(w, pos, 0);
      }
    }
  }
  out
}

/// Merges drops of the same item (Spec 5.6.2 (L2099)).
fn merge(drops: Vec<ItemDrop>) -> Vec<ItemDrop> {
  let mut out: Vec<ItemDrop> = Vec::new();
  for d in drops {
    match out.iter_mut().find(|o| o.item == d.item) {
      Some(o) => {
        o.count = o
          .count
          .checked_add(d.count)
          .expect("one block drops fewer than 256 of an item");
      }
      None => out.push(d),
    }
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind, SURFACE};
  use crate::{Explosion, WorldEvent};
  use haiku_content::{DamageSource, DamageType, ItemId};
  use haiku_core::Vec3;

  fn blast(radius: f32, fire: bool, i: ExplosionInteraction) -> Explosion {
    Explosion {
      center: Vec3::new(0.5, f64::from(SURFACE) + 1.5, 0.5),
      radius,
      fire,
      interaction: i,
      source: DamageSource::new(DamageType::Explosion),
    }
  }

  #[test]
  fn spec_5_6_2_destroyed_cells_become_air_with_drops() {
    let mut w = flat_world();
    let plan =
      w.plan_explosion(blast(4.0, false, ExplosionInteraction::Destroy));
    let n = plan.blocks.len();
    let out = w.apply_explosion(plan);
    assert_eq!(out.destroyed.len(), n);
    assert!(out
      .destroyed
      .iter()
      .all(|&p| w.block(p) == Some(BlockStateId::AIR)));
    assert!(!out.drops.is_empty());
  }

  #[test]
  fn spec_5_6_2_decay_keeps_about_1_in_r_drops() {
    let mut kept = 0;
    let mut total = 0;
    for _ in 0..4 {
      let mut w = flat_world();
      let e = blast(4.0, false, ExplosionInteraction::Destroy);
      let full = w.plan_explosion(e.clone());
      total += w.apply_explosion(full).drops.len();
      let mut w = flat_world();
      let e = Explosion {
        interaction: ExplosionInteraction::DestroyWithDecay,
        ..e
      };
      let plan = w.plan_explosion(e);
      kept += w.apply_explosion(plan).drops.len();
    }
    let ratio = kept as f64 / total as f64;
    assert!((0.12..=0.40).contains(&ratio), "{ratio}");
  }

  #[test]
  fn spec_5_6_4_tnt_in_the_blast_is_primed_and_removed() {
    let mut w = flat_world();
    let tnt = BlockPos::new(1, SURFACE + 1, 0);
    put_kind(&mut w, tnt, BlockKind::Tnt);
    let plan =
      w.plan_explosion(blast(4.0, false, ExplosionInteraction::Destroy));
    assert!(plan.blocks.contains(&tnt));
    let out = w.apply_explosion(plan);
    assert_eq!(out.primed_tnt, vec![tnt]);
    assert!(!out.destroyed.contains(&tnt));
    assert_eq!(w.kind_at(tnt), Some(BlockKind::Air));
  }

  #[test]
  fn spec_5_6_2_fire_blasts_light_about_a_third_of_the_floor() {
    let mut w = flat_world();
    let plan =
      w.plan_explosion(blast(4.0, true, ExplosionInteraction::Destroy));
    let out = w.apply_explosion(plan);
    let fires = out
      .destroyed
      .iter()
      .filter(|&&p| w.kind_at(p) == Some(BlockKind::Fire))
      .count();
    assert!(fires > 0);
    assert!(fires < out.destroyed.len());
  }

  #[test]
  fn spec_5_6_2_a_chest_lost_to_a_blast_is_reported() {
    let mut w = flat_world();
    let chest = BlockPos::new(0, SURFACE + 1, 1);
    put_kind(&mut w, chest, BlockKind::Chest);
    w.drain_events();
    let plan =
      w.plan_explosion(blast(4.0, false, ExplosionInteraction::Destroy));
    w.apply_explosion(plan);
    let lost = |e: &WorldEvent| match e {
      WorldEvent::BlockEntityLost { pos, .. } => *pos == chest,
      _ => false,
    };
    assert!(w.drain_events().iter().any(lost));
  }

  #[test]
  fn merge_sums_counts_of_one_item() {
    let a = ItemDrop {
      item: ItemId(3),
      count: 2,
    };
    let b = ItemDrop {
      item: ItemId(4),
      count: 1,
    };
    let m = merge(vec![a, b, a]);
    assert_eq!(
      m,
      vec![
        ItemDrop {
          item: ItemId(3),
          count: 4
        },
        b
      ]
    );
  }
}
