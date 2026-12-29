//! Spec checks for the mobs crate: spec sections 8.3.1, 8.3.3, 8.6.2,
//! 8.10.2 and 8.10.3 as far as the public API reaches.
//!
//! Each test gathers every mismatch and asserts once at the end.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, MobAttack, MobDef, MobKind};
use haiku_core::{Rng, Vec3};
use haiku_mobs::{ExperienceOrb, FallingBlock, Mob, PrimedTnt};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Passive creature names from spec 8.3.1, snake_case. Only the names in
/// `PASSIVE_MUST` are members; the others are absent.
const PASSIVE_NAMES: &[&str] = &[
  "pig",
  "cow",
  "mooshroom",
  "sheep",
  "chicken",
  "rabbit",
  "horse",
  "mule",
  "llama",
  "trader_llama",
  "skeleton_horse",
  "zombie_horse",
  "camel",
  "armadillo",
  "goat",
  "cat",
  "wolf",
  "fox",
  "panda",
  "polar_bear",
  "parrot",
  "bee",
  "turtle",
  "frog",
  "tadpole",
  "sniffer",
  "strider",
  "allay",
  "axolotl",
  "happy_ghast",
  "nautilus",
  "zombie_nautilus",
  "villager",
  "wandering_trader",
  "copper_golem",
  "iron_golem",
  "snow_golem",
];

/// The passive creatures v1 holds: the MUST row of 8.3.1 (coverage.md),
/// the Villager of the 8.3 row (R430), the Wolf, Cat, and Horse of the
/// 8.3.1 table (R433), the Rabbit of the same table (R440), the Fox of
/// the same table (R441), the Armadillo of the same table (R442), the
/// Llama of the same table (R444), the Camel of the same table (R445), the
/// Iron Golem of the same table (R576), and the Mooshroom of the same table
/// (R596). The DEFER rows stay absent (R76, R79).
const PASSIVE_MUST: &[&str] = &[
  "pig", "cow", "sheep", "chicken", "villager", "wolf", "cat", "horse",
  "rabbit", "fox", "armadillo", "llama", "camel", "iron_golem",
  "mooshroom",
];

/// Hostile Overworld creature names from spec 8.3.3, snake_case. Only the
/// names in `HOSTILE_MUST` are members; the others are absent.
const HOSTILE_NAMES: &[&str] = &[
  "zombie",
  "husk",
  "drowned",
  "zombie_villager",
  "skeleton",
  "stray",
  "bogged",
  "parched",
  "creeper",
  "wither_skeleton",
  "spider",
  "cave_spider",
  "enderman",
  "endermite",
  "silverfish",
  "witch",
  "slime",
  "magma_cube",
  "creaking",
  "phantom",
  "guardian",
  "elder_guardian",
  "breeze",
  "shulker",
  "vex",
  "giant",
];

/// The hostile creatures v1 holds: the MUST row of 8.3.3 (coverage.md),
/// less the Spider, which the owner had removed (Cleanroom spec four
/// hostile creatures, section 1), and the Wither Skeleton of the same
/// spec (section 8), the Vex of R540 (game description 8.3.3), and the
/// Zombie Villager and the Witch of R576. The SHOULD rows (slime, cave
/// spider) and the DEFER rows stay absent (R76, R79).
const HOSTILE_MUST: &[&str] = &[
  "zombie",
  "skeleton",
  "creeper",
  "wither_skeleton",
  "vex",
  "zombie_villager",
  "witch",
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Returns the content definition of a mob kind.
fn content_def(kind: MobKind) -> &'static MobDef {
  Content::get().mob(kind)
}

/// Returns true when a mob kind with this snake_case name exists.
fn has_kind(name: &str) -> bool {
  MobKind::ALL.iter().any(|k| k.name() == name)
}

/// Records a mismatch when `name` is a member other than `want` says.
fn check_member(bad: &mut Vec<String>, name: &str, want: bool) {
  let got = has_kind(name);
  if got != want {
    bad.push(format!("{name} member want {want} got {got}"));
  }
}

/// Records a mismatch when two numbers differ by more than 1e-6.
fn near(bad: &mut Vec<String>, what: &str, got: f64, want: f64) {
  if (got - want).abs() > 1e-6 {
    bad.push(format!("{} want {} got {}", what, want, got));
  }
}

/// Checks walking speed, max health and follow range of one kind.
fn check_stats(
  bad: &mut Vec<String>,
  kind: MobKind,
  health: f64,
  speed: f64,
  follow: f64,
) {
  let d = content_def(kind);
  let name = kind.name();
  near(
    bad,
    &format!("{} health", name),
    f64::from(d.max_health),
    health,
  );
  near(bad, &format!("{} speed", name), d.movement_speed, speed);
  near(bad, &format!("{} follow", name), d.follow_range, follow);
}

/// Records a mismatch when the attack of one kind differs from `want`.
fn check_attack(bad: &mut Vec<String>, kind: MobKind, want: MobAttack) {
  let d = content_def(kind);
  if d.attack != want {
    bad.push(format!(
      "{} attack want {:?} got {:?}",
      kind.name(),
      want,
      d.attack
    ));
  }
}

/// Records a mismatch when a fresh mob's max health differs from `want`.
fn check_spawn_health(bad: &mut Vec<String>, kind: MobKind, want: f64) {
  let mut rng = Rng::new(7);
  let mob = Mob::new(kind, Content::get(), &mut rng);
  let what = format!("{} spawn health", kind.name());
  near(bad, &what, f64::from(mob.max_health()), want);
}

/// Returns (min, max, player_kill_only) of the first loot entry whose
/// item debug name contains `needle` (case-insensitive).
fn loot_range(d: &MobDef, needle: &str) -> Option<(i8, i8, bool)> {
  d.loot
    .iter()
    .find(|e| format!("{:?}", e.item).to_lowercase().contains(needle))
    .map(|e| (e.min, e.max, e.player_kill_only))
}

/// Records a mismatch when the loot count range of one kind differs.
fn check_loot(
  bad: &mut Vec<String>,
  kind: MobKind,
  needle: &str,
  lo: i8,
  hi: i8,
) {
  match loot_range(content_def(kind), needle) {
    None => bad.push(format!("{} {} no loot entry", kind.name(), needle)),
    Some((min, max, _)) => {
      if min != lo || max != hi {
        bad.push(format!(
          "{} {} want {}..{} got {}..{}",
          kind.name(),
          needle,
          lo,
          hi,
          min,
          max
        ));
      }
    }
  }
}

/// Panics with every collected mismatch, if there are any.
fn settle(bad: Vec<String>) {
  assert!(bad.is_empty(), "{}", bad.join("; "));
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn spec_8_3_1_passive_roster_members() {
  let mut bad = Vec::new();
  for name in PASSIVE_NAMES {
    check_member(&mut bad, name, PASSIVE_MUST.contains(name));
  }
  settle(bad);
}

#[test]
fn spec_8_3_1_passive_stats() {
  let mut bad = Vec::new();
  // Pig, Cow, Sheep, Chicken: health, speed, follow 16, attack none.
  check_stats(&mut bad, MobKind::Pig, 10.0, 0.25, 16.0);
  check_stats(&mut bad, MobKind::Cow, 10.0, 0.2, 16.0);
  check_stats(&mut bad, MobKind::Sheep, 8.0, 0.23, 16.0);
  check_stats(&mut bad, MobKind::Chicken, 4.0, 0.25, 16.0);
  for kind in [MobKind::Pig, MobKind::Cow, MobKind::Sheep, MobKind::Chicken]
  {
    check_attack(&mut bad, kind, MobAttack::None);
  }
  settle(bad);
}

#[test]
fn spec_8_3_1_passive_spawn_health() {
  let mut bad = Vec::new();
  check_spawn_health(&mut bad, MobKind::Pig, 10.0);
  check_spawn_health(&mut bad, MobKind::Cow, 10.0);
  check_spawn_health(&mut bad, MobKind::Sheep, 8.0);
  check_spawn_health(&mut bad, MobKind::Chicken, 4.0);
  settle(bad);
}

#[test]
fn r430_villager_is_a_passive_member_with_no_attack() {
  let mut bad = Vec::new();
  check_member(&mut bad, "villager", true);
  check_stats(&mut bad, MobKind::Villager, 20.0, 0.5, 16.0);
  check_attack(&mut bad, MobKind::Villager, MobAttack::None);
  check_spawn_health(&mut bad, MobKind::Villager, 20.0);
  settle(bad);
}

#[test]
fn r433_wolf_cat_and_horse_are_passive_members() {
  // [L3489][L3491][L3482] Health, speed, and follow of the three rows. No
  // attack is checked: the spec gives attacks the v1 mob does not use.
  let mut bad = Vec::new();
  check_member(&mut bad, "wolf", true);
  check_member(&mut bad, "cat", true);
  check_member(&mut bad, "horse", true);
  check_stats(&mut bad, MobKind::Wolf, 8.0, 0.3, 16.0);
  check_stats(&mut bad, MobKind::Cat, 10.0, 0.3, 16.0);
  check_stats(&mut bad, MobKind::Horse, 53.0, 0.225, 16.0);
  settle(bad);
}

#[test]
fn r440_rabbit_is_a_passive_member_with_three_health() {
  // [L3481] Health 3, speed 0.3, follow 16. No attack is checked, since
  // the v1 rabbit is passive (R440, APPROX in the roster row).
  let mut bad = Vec::new();
  check_member(&mut bad, "rabbit", true);
  check_stats(&mut bad, MobKind::Rabbit, 3.0, 0.3, 16.0);
  check_spawn_health(&mut bad, MobKind::Rabbit, 3.0);
  settle(bad);
}

#[test]
fn r441_fox_is_a_passive_member_with_ten_health() {
  // [L3492] Health 10, speed 0.3, follow 32. The attack 2 is inert in v1
  // (R441), so it is not checked here.
  let mut bad = Vec::new();
  check_member(&mut bad, "fox", true);
  check_stats(&mut bad, MobKind::Fox, 10.0, 0.3, 32.0);
  check_spawn_health(&mut bad, MobKind::Fox, 10.0);
  settle(bad);
}

#[test]
fn r442_armadillo_is_a_passive_member_with_twelve_health() {
  // [L3487] Health 12, speed 0.14, follow 16. The attack is none (L3487),
  // so it is not checked here beyond the stats.
  let mut bad = Vec::new();
  check_member(&mut bad, "armadillo", true);
  check_stats(&mut bad, MobKind::Armadillo, 12.0, 0.14, 16.0);
  check_spawn_health(&mut bad, MobKind::Armadillo, 12.0);
  settle(bad);
}

#[test]
fn r596_mooshroom_is_a_passive_member_with_the_figures_of_the_cow() {
  // [L3478] Health 10, speed 0.2, follow 16, and no attack.
  let mut bad = Vec::new();
  check_member(&mut bad, "mooshroom", true);
  check_stats(&mut bad, MobKind::Mooshroom, 10.0, 0.2, 16.0);
  check_attack(&mut bad, MobKind::Mooshroom, MobAttack::None);
  check_spawn_health(&mut bad, MobKind::Mooshroom, 10.0);
  settle(bad);
}

#[test]
fn r444_llama_is_a_passive_member() {
  // [L3484] Speed about 0.175 and follow 16. The health is variable, so
  // the spec gives no value to check, and the spit attack is a gap.
  let mut bad = Vec::new();
  check_member(&mut bad, "llama", true);
  let d = content_def(MobKind::Llama);
  near(&mut bad, "llama speed", d.movement_speed, 0.175);
  near(&mut bad, "llama follow", d.follow_range, 16.0);
  settle(bad);
}

#[test]
fn r445_camel_is_a_passive_member() {
  // [L3486] Health 32, speed 0.09, follow 16, and no attack. The spec
  // gives no loot for the camel (L3730).
  let mut bad = Vec::new();
  check_member(&mut bad, "camel", true);
  check_stats(&mut bad, MobKind::Camel, 32.0, 0.09, 16.0);
  check_attack(&mut bad, MobKind::Camel, MobAttack::None);
  if !content_def(MobKind::Camel).loot.is_empty() {
    bad.push("camel loot want none".to_string());
  }
  settle(bad);
}

#[test]
fn spec_8_3_3_hostile_roster_members() {
  let mut bad = Vec::new();
  for name in HOSTILE_NAMES {
    check_member(&mut bad, name, HOSTILE_MUST.contains(name));
  }
  settle(bad);
}

#[test]
fn spec_8_3_3_hostile_stats() {
  let mut bad = Vec::new();
  // Zombie: 20 health, 0.23 speed, follow 35, melee 3.
  check_stats(&mut bad, MobKind::Zombie, 20.0, 0.23, 35.0);
  check_attack(&mut bad, MobKind::Zombie, MobAttack::Melee { damage: 3.0 });
  // Skeleton: 20 health, 0.25 speed, follow 16, bow.
  check_stats(&mut bad, MobKind::Skeleton, 20.0, 0.25, 16.0);
  check_attack(&mut bad, MobKind::Skeleton, MobAttack::Bow);
  // Creeper: 20 health, 0.25 speed, follow 16, fuse 30, power 3.
  check_stats(&mut bad, MobKind::Creeper, 20.0, 0.25, 16.0);
  check_attack(
    &mut bad,
    MobKind::Creeper,
    MobAttack::Explode {
      power: 3.0,
      fuse: 30,
    },
  );
  // Wither skeleton (four-creatures spec 8.1, 8.3): 20 health, speed 0.25
  // at rest, follow 16, a melee of 8 on Normal.
  check_stats(&mut bad, MobKind::WitherSkeleton, 20.0, 0.25, 16.0);
  check_attack(
    &mut bad,
    MobKind::WitherSkeleton,
    MobAttack::Melee { damage: 8.0 },
  );
  settle(bad);
}

#[test]
fn r540_vex_stats() {
  // [L3550] Health 14, flying, attack 4, follow 16. The speed of a
  // flier is no number in the description (APPROX 0.3), so it is not
  // pinned here.
  let mut bad = Vec::new();
  let d = content_def(MobKind::Vex);
  near(&mut bad, "vex health", f64::from(d.max_health), 14.0);
  near(&mut bad, "vex follow", d.follow_range, 16.0);
  check_attack(&mut bad, MobKind::Vex, MobAttack::Melee { damage: 4.0 });
  check_spawn_health(&mut bad, MobKind::Vex, 14.0);
  if d.undead {
    bad.push("vex undead want false".to_string());
  }
  if !d.loot.is_empty() {
    bad.push("vex loot want none (L3730)".to_string());
  }
  settle(bad);
}

#[test]
fn spec_8_3_3_hostile_spawn_health() {
  let mut bad = Vec::new();
  check_spawn_health(&mut bad, MobKind::Zombie, 20.0);
  check_spawn_health(&mut bad, MobKind::Skeleton, 20.0);
  check_spawn_health(&mut bad, MobKind::Creeper, 20.0);
  check_spawn_health(&mut bad, MobKind::WitherSkeleton, 20.0);
  settle(bad);
}

#[test]
fn spec_8_3_3_zombie_armor_and_burning() {
  let mut bad = Vec::new();
  let d = content_def(MobKind::Zombie);
  near(&mut bad, "Zombie armor", f64::from(d.armor), 2.0);
  if !d.burns_in_daylight {
    bad.push("Zombie burns_in_daylight want true got false".to_string());
  }
  settle(bad);
}

#[test]
fn spec_8_6_2_loot_zombie_and_skeleton() {
  let mut bad = Vec::new();
  check_loot(&mut bad, MobKind::Zombie, "rotten", 0, 2);
  check_loot(&mut bad, MobKind::Skeleton, "arrow", 0, 2);
  check_loot(&mut bad, MobKind::Skeleton, "bone", 0, 2);
  settle(bad);
}

#[test]
fn spec_8_6_2_loot_creeper() {
  let mut bad = Vec::new();
  check_loot(&mut bad, MobKind::Creeper, "gunpowder", 0, 2);
  settle(bad);
}

#[test]
fn four_creatures_loot_wither_skeleton() {
  // Coal 0 or 1 on average 1 time in 3 (one coal with chance 1/3), and
  // bone 0 to 2 (four-creatures spec 8.5).
  let mut bad = Vec::new();
  check_loot(&mut bad, MobKind::WitherSkeleton, "coal", 1, 1);
  check_loot(&mut bad, MobKind::WitherSkeleton, "bone", 0, 2);
  settle(bad);
}

#[test]
fn spec_8_6_2_loot_passive_animals() {
  let mut bad = Vec::new();
  check_loot(&mut bad, MobKind::Pig, "pork", 1, 3);
  check_loot(&mut bad, MobKind::Cow, "leather", 0, 2);
  check_loot(&mut bad, MobKind::Cow, "beef", 1, 3);
  check_loot(&mut bad, MobKind::Sheep, "mutton", 1, 2);
  check_loot(&mut bad, MobKind::Chicken, "feather", 0, 2);
  check_loot(&mut bad, MobKind::Llama, "leather", 0, 2);
  if loot_range(content_def(MobKind::Sheep), "wool").is_none() {
    bad.push("Sheep wool entry missing (OwnWoolColor)".to_string());
  }
  settle(bad);
}

#[test]
fn spec_8_10_2_orb_gravity() {
  let mut bad = Vec::new();
  let body = ExperienceOrb::body_params();
  near(&mut bad, "orb gravity", body.gravity, 0.03);
  settle(bad);
}

#[test]
fn spec_8_10_2_orb_split_greedy() {
  let mut bad = Vec::new();
  let cases: [(u32, &[u32]); 5] = [
    (1, &[1]),
    (10, &[7, 3]),
    (2477, &[2477]),
    (2478, &[2477, 1]),
    (4000, &[2477, 1237, 149, 73, 37, 17, 7, 3]),
  ];
  for (points, want) in cases {
    let mut got = ExperienceOrb::split(points);
    got.sort_unstable_by(|a, b| b.cmp(a));
    let mut want = want.to_vec();
    want.sort_unstable_by(|a, b| b.cmp(a));
    if got != want {
      bad.push(format!("split({}) want {:?} got {:?}", points, want, got));
    }
  }
  settle(bad);
}

#[test]
fn spec_8_10_2_orb_icon_tiers_grow() {
  let mut bad = Vec::new();
  let values: [u32; 11] = [1, 3, 7, 17, 37, 73, 149, 307, 617, 1237, 2477];
  let mut prev: Option<(u32, usize)> = None;
  for value in values {
    let tier = ExperienceOrb::new(value).icon_tier();
    if let Some((pv, pt)) = prev {
      if tier <= pt {
        bad.push(format!(
          "icon_tier({}) = {} not above icon_tier({}) = {}",
          value, tier, pv, pt
        ));
      }
    }
    prev = Some((value, tier));
  }
  settle(bad);
}

#[test]
fn spec_8_10_3_tnt_fuse_and_power() {
  let mut bad = Vec::new();
  let mut rng = Rng::new(3);
  let tnt = PrimedTnt::primed(false, &mut rng);
  if tnt.fuse != 80 {
    bad.push(format!("TNT fuse want 80 got {}", tnt.fuse));
  }
  near(&mut bad, "TNT power", f64::from(tnt.power), 4.0);
  settle(bad);
}

#[test]
fn spec_8_10_3_tnt_launch_up() {
  let mut bad = Vec::new();
  let mut rng = Rng::new(11);
  for i in 0..20 {
    let v: Vec3 = PrimedTnt::launch_velocity(&mut rng);
    if v.y <= 0.0 {
      bad.push(format!("sample {} launch y want > 0 got {}", i, v.y));
    }
  }
  settle(bad);
}

#[test]
fn spec_8_10_3_falling_gravity() {
  let mut bad = Vec::new();
  let body = FallingBlock::body_params();
  near(&mut bad, "falling block gravity", body.gravity, 0.04);
  settle(bad);
}

#[test]
fn spec_8_10_3_falling_max_damage() {
  let mut bad = Vec::new();
  let capped = FallingBlock::impact_damage(1.0e6);
  near(
    &mut bad,
    "falling block max fall damage",
    f64::from(capped),
    40.0,
  );
  settle(bad);
}
