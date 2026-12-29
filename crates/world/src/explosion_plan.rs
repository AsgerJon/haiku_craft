//! ExplosionPlan: the blocks a blast destroys (Spec 5.6.2 step 2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{Explosion, World};
use haiku_content::BlockStateId;
use haiku_core::{BlockPos, PosSet, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ray directions come from a 16 by 16 by 16 grid (Spec 5.6.2 (L2093)).
const GRID: i32 = 16;

/// Ray strength starts at R times 0.7 plus a random 0 to 0.6 (Spec
/// 5.6.2 (L2093)).
const STRENGTH_MIN: f32 = 0.7;

/// The random part of the starting strength: a draw from 0 up to 1,
/// times this, is added to `STRENGTH_MIN`, and the sum times R is the
/// strength (Spec 5.6.2 (L2093)).
const STRENGTH_SPREAD: f32 = 0.6;

/// Rays advance 0.3 blocks per step (Spec 5.6.2 (L2093)).
const STEP: f64 = 0.3;

/// Strength lost per step just for moving (Spec 5.6.2 (L2093)).
const STEP_LOSS: f32 = 0.225;

/// A cell costs (resistance + 0.3) x 0.3 (Spec 5.6.2 (L2093)).
const RESISTANCE_PAD: f32 = 0.3;

/// A cell costs (resistance + `RESISTANCE_PAD`) times this (Spec 5.6.2
/// (L2093)).
const RESISTANCE_SCALE: f32 = 0.3;

/// Fluids resist 100 (Spec 5.2.1 (L1861), 5.6.3 (L2109)).
const FLUID_RESISTANCE: f32 = 100.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An explosion and the blocks its rays reached, sorted by position;
/// `ExplosionInteraction::Keep` lists none.
#[derive(Clone, Debug, PartialEq)]
pub struct ExplosionPlan {
  /// The blast.
  pub explosion: Explosion,
  /// The cells to destroy.
  pub blocks: Vec<BlockPos>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The 1,352 ray directions: grid points on the faces of the cube,
/// normalized (Spec 5.6.2 (L2093)).
fn ray_directions() -> Vec<Vec3> {
  let edge = GRID - 1;
  let mut out = Vec::new();
  for i in 0..GRID {
    for j in 0..GRID {
      for k in 0..GRID {
        let on_face = [i, j, k].iter().any(|&v| v == 0 || v == edge);
        if !on_face {
          continue;
        }
        let f = |v: i32| f64::from(v) / f64::from(edge) * 2.0 - 1.0;
        out.push(Vec3::new(f(i), f(j), f(k)).normalized());
      }
    }
  }
  out
}

/// Casts the rays of `e` and lists the cells they destroy (Spec 5.6.2
/// step 2); a ray stops at an unloaded chunk.
pub(crate) fn plan(w: &mut World, e: Explosion) -> ExplosionPlan {
  let mut hit = PosSet::default();
  if e.interaction.destroys() {
    for dir in ray_directions() {
      cast(w, &e, dir, &mut hit);
    }
  }
  // R531: a portal framed by Warded Obsidian cannot be put out (design
  // 13.3), though a blast reads the resistance of its blocks, -1, as 0.
  hit.retain(|&cell| !crate::nether_portal::is_warded_portal(w, cell));
  let mut blocks: Vec<BlockPos> = hit.into_iter().collect();
  blocks.sort_by_key(|b| (b.x, b.y, b.z));
  ExplosionPlan {
    explosion: e,
    blocks,
  }
}

/// One ray from the centre of `e` along `dir`.
fn cast(
  w: &mut World,
  e: &Explosion,
  dir: Vec3,
  hit: &mut PosSet<BlockPos>,
) {
  let factor = STRENGTH_MIN + w.rng().next_f32() * STRENGTH_SPREAD;
  let mut strength = e.radius * factor;
  let mut p = e.center;
  while strength > 0.0 {
    let cell = BlockPos::containing(p);
    if w.dimension.heights.contains_y(cell.y) {
      let Some(s) = w.block(cell) else {
        return;
      };
      if s != BlockStateId::AIR {
        let blocks = &w.content().blocks;
        let def = blocks.def(blocks.block_of(s));
        let fluid = if blocks.info(s).fluid.is_some() {
          FLUID_RESISTANCE
        } else {
          0.0
        };
        let resistance = def.resistance.max(fluid);
        strength -= (resistance + RESISTANCE_PAD) * RESISTANCE_SCALE;
        // R602: a warded cell takes from the ray and stays.
        if strength > 0.0 && !w.is_warded(cell) {
          hit.insert(cell);
        }
      }
    }
    p = p + dir * STEP;
    strength -= STEP_LOSS;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, SURFACE};
  use crate::ExplosionInteraction;
  use haiku_content::{DamageSource, DamageType};

  fn blast(radius: f32, interaction: ExplosionInteraction) -> Explosion {
    Explosion {
      center: Vec3::new(0.5, f64::from(SURFACE) + 0.5, 0.5),
      radius,
      fire: false,
      interaction,
      source: DamageSource::new(DamageType::Explosion),
    }
  }

  #[test]
  fn spec_5_6_2_explosion_casts_1352_rays() {
    let dirs = ray_directions();
    assert_eq!(dirs.len(), 1352);
    assert!(dirs.iter().all(|d| (d.length() - 1.0).abs() < 1e-9));
  }

  #[test]
  fn spec_5_6_2_tnt_blast_digs_a_crater_but_not_bedrock() {
    let mut w = flat_world();
    let p = w.plan_explosion(blast(4.0, ExplosionInteraction::Destroy));
    assert!(p.blocks.contains(&BlockPos::new(0, SURFACE, 0)));
    assert!(p.blocks.len() > 20, "{}", p.blocks.len());
    let far = BlockPos::new(8, SURFACE, 0);
    assert!(!p.blocks.contains(&far));
    assert!(p.blocks.iter().all(|b| b.y > -64));
  }

  #[test]
  fn r528_the_unbreakable_stronghold_blocks_survive_a_blast_as_bedrock() {
    use crate::world::tests::put_kind;
    use haiku_content::BlockKind;
    let fixed: Vec<BlockKind> = BlockKind::STRONGHOLD
      .into_iter()
      .filter(|k| k.is_stronghold_unbreakable())
      .collect();
    for block in fixed {
      let mut w = flat_world();
      let beside = BlockPos::new(1, SURFACE + 1, 0);
      put_kind(&mut w, beside, block);
      let stone = BlockKind::Rock(haiku_content::RockKind::Stone);
      let control = BlockPos::new(-1, SURFACE + 1, 0);
      put_kind(&mut w, control, stone);
      let p = w.plan_explosion(blast(4.0, ExplosionInteraction::Destroy));
      assert!(p.blocks.contains(&control), "{block:?}: stone is hit");
      assert!(!p.blocks.contains(&beside), "{block:?} resists the blast");
    }
  }

  #[test]
  fn r531_a_blast_leaves_a_warded_portal_and_clears_an_ordinary_one() {
    use crate::world::tests::put_kind;
    use haiku_content::BlockKind;
    for (frame, stands) in [
      (BlockKind::WardedObsidian, true),
      (BlockKind::Obsidian, false),
    ] {
      let mut w = flat_world();
      let portal = w.state_of(BlockKind::NetherPortal);
      let centre = BlockPos::new(1, SURFACE + 3, 0);
      // The frame first, then the opening, as generation writes it.
      for dx in -2_i32..=2 {
        for dy in -2_i32..=2 {
          if dx.abs() == 2 || dy.abs() == 2 {
            put_kind(&mut w, centre.add(dx, dy, 0), frame);
          }
        }
      }
      for dx in -1..=1 {
        for dy in -1..=1 {
          w.put_quiet(centre.add(dx, dy, 0), portal);
        }
      }
      let aim = centre.add(0, 0, 3);
      let mut e = blast(4.0, ExplosionInteraction::Destroy);
      e.center = Vec3::new(
        f64::from(aim.x) + 0.5,
        f64::from(aim.y) + 0.5,
        f64::from(aim.z) + 0.5,
      );
      let p = w.plan_explosion(e);
      assert_eq!(
        !p.blocks.contains(&centre),
        stands,
        "{frame:?} frame: the middle portal block"
      );
    }
  }

  #[test]
  fn spec_5_6_2_keep_plans_no_blocks() {
    let mut w = flat_world();
    let p = w.plan_explosion(blast(4.0, ExplosionInteraction::Keep));
    assert!(p.blocks.is_empty());
  }

  #[test]
  fn spec_5_6_3_fluids_resist_100() {
    // A ray of full TNT strength (4 x 1.3) loses more than that in one
    // water cell: (100 + 0.3) x 0.3 = 30.09.
    let cost = (FLUID_RESISTANCE + RESISTANCE_PAD) * RESISTANCE_SCALE;
    assert!((cost - 30.09).abs() < 1e-4);
    assert!(4.0 * (STRENGTH_MIN + STRENGTH_SPREAD) < cost);
  }

  #[test]
  fn r602_a_blast_takes_no_warded_cell_and_digs_beside_the_ward() {
    // The ward begins one cell east of the blast.
    let lo = BlockPos::new(1, SURFACE - 8, -8);
    let hi = BlockPos::new(9, SURFACE + 8, 8);
    let first = BlockPos::new(1, SURFACE, 0);
    let mut w = flat_world();
    let free = w.plan_explosion(blast(4.0, ExplosionInteraction::Destroy));
    assert!(free.blocks.contains(&first), "a blast reaches so far");
    w.set_wards(vec![(lo, hi)]);
    let p = w.plan_explosion(blast(4.0, ExplosionInteraction::Destroy));
    assert!(p.blocks.contains(&BlockPos::new(-1, SURFACE, 0)));
    let taken: Vec<&BlockPos> =
      p.blocks.iter().filter(|&&cell| w.is_warded(cell)).collect();
    assert!(taken.is_empty(), "{taken:?}");
  }
}
