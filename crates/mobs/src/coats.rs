//! Coats: the coat a creature takes where it comes into being, the colour
//! of a mooshroom (R596), and the coats in the tail of a chunk's entity
//! blob (L3594; R571).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Coat, MobKind};
use haiku_core::{
  BinReader, BinWriter, BlockPos, CodecError, DimensionType, Rng,
};
use haiku_world::World;

use crate::entity::{decode_index, encode_index, Entity};
use crate::entity_kind::EntityKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chance that a new mooshroom is brown and not red. APPROX: the
/// description names both colours (L3603) and gives no odds, so 1 in 4 is
/// our own figure: a herd of 4 has a brown one more often than not, and
/// only a brown one makes stews of flowers (stew document, 6.2; R596).
const BROWN_CHANCE: f64 = 0.25;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The coat of a new creature of `kind` at `at` in `world`: the colour that
/// a mooshroom draws from `rng` (L3603; R596), and for every other kind,
/// which draws nothing, the coat of the place (`coat_at`).
///
/// A calf draws its colour too, whatever its parents wear (APPROX: the stew
/// document leaves breeding out, section 1, and the description names no
/// rule of descent).
///
/// # Panics
///
/// As `coat_at`.
pub(crate) fn first_coat(
  kind: MobKind,
  world: &World,
  at: BlockPos,
  rng: &mut Rng,
) -> Coat {
  if kind != MobKind::Mooshroom {
    return coat_at(kind, world, at);
  }
  if rng.chance(BROWN_CHANCE) {
    Coat::Brown
  } else {
    Coat::Temperate
  }
}

/// The coat of a creature of `kind` that comes into being at `at` in
/// `world` (L3594): the one of the biome there, or of the End, for a pig,
/// a cow or a chicken, and the temperate one for every other kind.
///
/// The description gives the coat by the place alone, so a child and a
/// hatched chick take the coat of the place where they appear, whatever
/// their parents wear (APPROX: it names no rule of descent).
///
/// # Panics
///
/// When the chunk of `at` is not loaded, which a summon rules out before
/// it asks.
fn coat_at(kind: MobKind, world: &World, at: BlockPos) -> Coat {
  if !Coat::worn_by(kind) {
    return Coat::Temperate;
  }
  if world.dimension == DimensionType::END {
    return Coat::of_the_end();
  }
  let biome = world
    .biome(at)
    .expect("a creature comes into being in a loaded chunk");
  Coat::of_biome(biome)
}

/// The coat of the creature of `entity`, when it is another than the
/// temperate one.
fn worn(entity: &Entity) -> Option<Coat> {
  match &entity.kind {
    EntityKind::Mob(mob) if mob.coat() != Coat::Temperate => {
      Some(mob.coat())
    }
    _ => None,
  }
}

/// Writes the coats of `records`, the entities of a chunk blob in the
/// order of their records, after the last record (R571).
///
/// The tail is a count, then for each creature that wears another coat
/// than the temperate one the index of its record and the index of its
/// coat in `Coat::ALL`. When no creature wears one, nothing is written,
/// so such a blob is the blob of an older build.
///
/// A mob record is followed by the next record, so nothing can stand
/// behind a single record without a new tag. The end of the blob can be
/// told from its length, so the coats stand there.
///
/// # Panics
///
/// When the blob holds more than `u32::MAX` records.
pub(crate) fn encode_coats(records: &[&Entity], w: &mut BinWriter) {
  let coats: Vec<(u32, Coat)> = records
    .iter()
    .enumerate()
    .filter_map(|(record, entity)| {
      let record = u32::try_from(record).expect("record count fits u32");
      worn(entity).map(|coat| (record, coat))
    })
    .collect();
  if coats.is_empty() {
    return;
  }
  w.u32(u32::try_from(coats.len()).expect("coat count fits u32"));
  for (record, coat) in coats {
    w.u32(record);
    w.u8(encode_index(&Coat::ALL, &coat));
  }
}

/// Reads the tail that `encode_coats` wrote onto `loaded`, the entities
/// read from the records `records` of the blob, one record index for each
/// entity (R571). A blob that ends after its last record is an older one,
/// and its creatures keep the temperate coat.
///
/// # Errors
///
/// `CodecError` for truncated data, a coat index past `Coat::ALL`, and a
/// coat that is the temperate one, or is given to a record that was not
/// kept, is no creature, or is a creature of a kind that cannot wear it.
pub(crate) fn decode_coats(
  r: &mut BinReader<'_>,
  loaded: &mut [Entity],
  records: &[u32],
) -> Result<(), CodecError> {
  if r.remaining() == 0 {
    return Ok(());
  }
  let count = r.u32()?;
  for _ in 0..count {
    let record = r.u32()?;
    let coat = decode_index(&Coat::ALL, r.u8()?)?;
    let refused = CodecError::InvalidValue {
      what: "coat of a record",
      value: u64::from(record),
    };
    let Some(place) = records.iter().position(|&kept| kept == record) else {
      return Err(refused);
    };
    let EntityKind::Mob(mob) = &mut loaded[place].kind else {
      return Err(refused);
    };
    if coat == Coat::Temperate || !coat.fits(mob.kind) {
      return Err(refused);
    }
    mob.set_coat(coat);
  }
  Ok(())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::EntityStore;
  use crate::spawn_reason::SpawnReason;
  use haiku_content::{Biome, Content, DecodeContext};
  use haiku_core::{ChunkPos, DimensionHeights, EntityId, Rng, Vec3};
  use haiku_world::Chunk;

  /// The chunk every test creature stands in.
  const HOME: ChunkPos = ChunkPos { x: 0, z: 0 };

  /// A world of one empty chunk, `HOME`, whose biome is `biome`.
  fn world_of(biome: Biome) -> World {
    let mut world = World::new(1, Rng::new(1), Content::get());
    let mut chunk = Chunk::new(HOME, DimensionHeights::OVERWORLD);
    for x in 0..4 {
      for z in 0..4 {
        chunk.set_biome(x, z, biome);
      }
    }
    world.insert_chunk(chunk);
    world
  }

  /// Summons one creature of each of `kinds` into `store`, in `world`.
  fn summon_all(store: &mut EntityStore, world: &World, kinds: &[MobKind]) {
    let mut rng = Rng::new(571);
    for (i, &kind) in kinds.iter().enumerate() {
      let feet = Vec3::new(2.5 + 3.0 * i as f64, 70.0, 8.5);
      store
        .summon(kind, feet, SpawnReason::Command, world, &mut rng)
        .expect("the air has room for the creature");
    }
  }

  /// The kind and the coat of every creature of `store`, in id order.
  fn coats_of(store: &EntityStore) -> Vec<(MobKind, Coat)> {
    let coat = |id: EntityId| {
      let entity = store.get(id).expect("a listed id is live");
      match &entity.kind {
        EntityKind::Mob(mob) => (mob.kind, mob.coat()),
        other => panic!("no creature: {other:?}"),
      }
    };
    store.ids().into_iter().map(coat).collect()
  }

  /// A store that holds what the chunk blob `blob` gives.
  fn loaded(blob: &[u8]) -> Result<EntityStore, CodecError> {
    let content = Content::get();
    let mut store = EntityStore::new(content);
    let mut ctx = DecodeContext::new(content);
    store.load_chunk(blob, &mut ctx)?;
    Ok(store)
  }

  #[test]
  fn r571_a_creature_takes_the_coat_of_the_place_it_is_made_in() {
    let farm = [MobKind::Cow, MobKind::Pig, MobKind::Chicken];
    for (biome, coat) in [
      (Biome::Plains, Coat::Temperate),
      (Biome::SnowyTaiga, Coat::Cold),
      (Biome::Desert, Coat::Warm),
    ] {
      let world = world_of(biome);
      let mut store = EntityStore::new(Content::get());
      summon_all(&mut store, &world, &farm);
      let want: Vec<(MobKind, Coat)> =
        farm.iter().map(|&kind| (kind, coat)).collect();
      assert_eq!(coats_of(&store), want, "{biome:?}");
    }
  }

  #[test]
  fn r571_a_kind_without_coats_stays_temperate_in_any_climate() {
    let world = world_of(Biome::Desert);
    let mut store = EntityStore::new(Content::get());
    summon_all(&mut store, &world, &[MobKind::Sheep, MobKind::Rabbit]);
    let want = [
      (MobKind::Sheep, Coat::Temperate),
      (MobKind::Rabbit, Coat::Temperate),
    ];
    assert_eq!(coats_of(&store), want);
  }

  #[test]
  fn r571_the_end_is_cold_whatever_its_chunks_say() {
    let end = World::new_in(
      DimensionType::END,
      1,
      Rng::new(1),
      Content::get(),
    );
    let at = BlockPos::new(0, 70, 0);
    assert_eq!(coat_at(MobKind::Cow, &end, at), Coat::Cold);
    assert_eq!(coat_at(MobKind::Sheep, &end, at), Coat::Temperate);
  }

  #[test]
  fn r571_a_coat_survives_a_save_and_a_reload() {
    let kinds = [MobKind::Sheep, MobKind::Cow, MobKind::Pig];
    for biome in [Biome::Desert, Biome::Taiga, Biome::Forest] {
      let world = world_of(biome);
      let mut store = EntityStore::new(Content::get());
      summon_all(&mut store, &world, &kinds);
      let blob = store.encode_chunk(HOME);
      let back = loaded(&blob).expect("the blob of this build loads");
      assert_eq!(coats_of(&back), coats_of(&store), "{biome:?}");
    }
  }

  #[test]
  fn r571_a_blob_without_the_tail_loads_as_temperate() {
    let world = world_of(Biome::Desert);
    let mut store = EntityStore::new(Content::get());
    summon_all(&mut store, &world, &[MobKind::Sheep, MobKind::Cow]);
    let blob = store.encode_chunk(HOME);
    // One coat: the count, then record 1, the cow, in the warm coat.
    let tail: [u8; 9] = [0, 0, 0, 1, 0, 0, 0, 1, 2];
    let (records, written) = blob.split_at(blob.len() - tail.len());
    assert_eq!(written, tail);
    // The records alone are what a build from before R571 wrote.
    let old = loaded(records).expect("an older blob loads");
    let want = [
      (MobKind::Sheep, Coat::Temperate),
      (MobKind::Cow, Coat::Temperate),
    ];
    assert_eq!(coats_of(&old), want);
  }

  #[test]
  fn r571_a_chunk_of_temperate_creatures_writes_no_tail() {
    let world = world_of(Biome::Plains);
    let mut store = EntityStore::new(Content::get());
    summon_all(&mut store, &world, &[MobKind::Cow, MobKind::Sheep]);
    let ids = store.ids();
    let records: Vec<&Entity> = ids
      .iter()
      .map(|&id| store.get(id).expect("a listed id is live"))
      .collect();
    let mut w = BinWriter::new();
    encode_coats(&records, &mut w);
    assert!(w.is_empty(), "no coat, no tail");
  }

  #[test]
  fn r571_a_tail_that_names_no_coated_creature_is_refused() {
    let world = world_of(Biome::Plains);
    let mut store = EntityStore::new(Content::get());
    summon_all(&mut store, &world, &[MobKind::Sheep, MobKind::Cow]);
    let blob = store.encode_chunk(HOME);
    // A sheep has no coat, record 2 does not exist, a temperate coat is
    // never written, no cow wears coat 3, the brown one of R596, and coat 4
    // is none.
    for tail in [
      [0_u8, 0, 0, 1, 0, 0, 0, 0, 2],
      [0, 0, 0, 1, 0, 0, 0, 2, 2],
      [0, 0, 0, 1, 0, 0, 0, 1, 0],
      [0, 0, 0, 1, 0, 0, 0, 1, 3],
      [0, 0, 0, 1, 0, 0, 0, 1, 4],
    ] {
      let mut bad = blob.clone();
      bad.extend_from_slice(&tail);
      assert!(loaded(&bad).is_err(), "{tail:?}");
    }
    // The cow may wear the cold coat.
    let mut good = blob.clone();
    good.extend_from_slice(&[0, 0, 0, 1, 0, 0, 0, 1, 1]);
    let back = loaded(&good).expect("a coat on the cow loads");
    assert_eq!(coats_of(&back)[1], (MobKind::Cow, Coat::Cold));
  }

  #[test]
  fn r596_one_mooshroom_in_four_is_brown_in_any_climate() {
    // APPROX: the odds are ours. 4,000 draws give 1,000 with a deviation
    // of about 27, so the bounds are over five deviations away.
    let mut rng = Rng::new(596);
    for biome in [Biome::MushroomFields, Biome::Taiga] {
      let world = world_of(biome);
      let at = BlockPos::new(2, 70, 8);
      let mut brown = 0;
      for _ in 0..4_000 {
        let coat = first_coat(MobKind::Mooshroom, &world, at, &mut rng);
        match coat {
          Coat::Brown => brown += 1,
          other => assert_eq!(other, Coat::Temperate, "{biome:?}"),
        }
      }
      assert!((850..=1_150).contains(&brown), "{brown} in {biome:?}");
    }
    // The others draw nothing and take the coat of the place.
    let taiga = world_of(Biome::Taiga);
    let at = BlockPos::new(2, 70, 8);
    let mut same = Rng::new(596);
    let mut rng = Rng::new(596);
    let cow = first_coat(MobKind::Cow, &taiga, at, &mut rng);
    assert_eq!(cow, Coat::Cold);
    assert_eq!(rng.next_f64(), same.next_f64());
  }

  #[test]
  fn r596_the_colour_of_a_mooshroom_survives_a_save_and_a_reload() {
    let world = world_of(Biome::MushroomFields);
    let mut store = EntityStore::new(Content::get());
    summon_all(&mut store, &world, &[MobKind::Mooshroom; 2]);
    let ids = store.ids();
    for (id, coat) in ids.into_iter().zip([Coat::Brown, Coat::Temperate]) {
      let entity = store.get_mut(id).expect("a listed id is live");
      let EntityKind::Mob(mob) = &mut entity.kind else {
        panic!("a mooshroom is a creature");
      };
      mob.set_coat(coat);
    }
    let back = loaded(&store.encode_chunk(HOME)).expect("the blob loads");
    let want = [
      (MobKind::Mooshroom, Coat::Brown),
      (MobKind::Mooshroom, Coat::Temperate),
    ];
    assert_eq!(coats_of(&back), want);
  }
}
