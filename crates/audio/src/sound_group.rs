//! SoundGroup: the groups of sounds that have a volume slider (architecture
//! R609).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MobKind;

use crate::sound::Sound;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// For each group, in the order of the variants, its key in the options file
/// and its label on the Sounds screen (L5750; "Ambient" is short for the
/// "Ambient/Environment" of the document, which fills its slider; R609).
const ROWS: [(&str, &str); SoundGroup::COUNT] = [
  ("master", "Master Volume"),
  ("music", "Music"),
  ("hostile", "Hostile Mobs"),
  ("friendly", "Friendly Mobs"),
  ("blocks", "Blocks"),
  ("players", "Players"),
  ("ambient", "Ambient"),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A group of sounds with a volume slider of its own (13.7.1, L6247 to
/// L6258; R609).
///
/// These are the groups that the game has a sound of. It has no jukebox, no
/// weather to be heard, no voices and no clicks of the screens, so none of
/// these has a slider.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SoundGroup {
  /// Every sound: the master volume.
  Master,
  /// The music (`MusicTrack`; R647).
  Music,
  /// The hostile creatures.
  Hostile,
  /// The friendly creatures, which the document calls neutral and passive.
  Friendly,
  /// The blocks, and what is done to them.
  Blocks,
  /// What a player does and what happens to him.
  Players,
  /// The surroundings.
  Ambient,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SoundGroup {
  /// Number of groups, the length of `SoundGroup::ALL`.
  pub const COUNT: usize = 7;

  /// Every group, in declaration order, which is that of the sliders.
  pub const ALL: [SoundGroup; SoundGroup::COUNT] = [
    SoundGroup::Master,
    SoundGroup::Music,
    SoundGroup::Hostile,
    SoundGroup::Friendly,
    SoundGroup::Blocks,
    SoundGroup::Players,
    SoundGroup::Ambient,
  ];

  /// Position of this group in `ALL`.
  pub fn index(self) -> usize {
    self as usize
  }

  /// The name of the group in the options file, after `sound_`.
  pub fn key(self) -> &'static str {
    ROWS[self.index()].0
  }

  /// The name of the group on its slider.
  pub fn label(self) -> &'static str {
    ROWS[self.index()].1
  }

  /// The group whose file key is `key`, or `None` for an unknown key.
  pub fn from_key(key: &str) -> Option<SoundGroup> {
    SoundGroup::ALL.into_iter().find(|group| group.key() == key)
  }

  /// The group of the sounds of a creature, `Hostile` or `Friendly`, by the
  /// category of its voice in the owner's sound table: HOSTILE or NEUTRAL.
  /// The rabbit is in both there, since one form of it is hostile, which the
  /// game does not have.
  pub fn of_mob(kind: MobKind) -> SoundGroup {
    match kind {
      MobKind::Zombie
      | MobKind::Skeleton
      | MobKind::Creeper
      | MobKind::WitherSkeleton
      | MobKind::Vex
      | MobKind::ZombieVillager
      | MobKind::Witch => SoundGroup::Hostile,
      MobKind::Pig
      | MobKind::Cow
      | MobKind::Sheep
      | MobKind::Chicken
      | MobKind::Villager
      | MobKind::Wolf
      | MobKind::Cat
      | MobKind::Horse
      | MobKind::Rabbit
      | MobKind::Fox
      | MobKind::Armadillo
      | MobKind::Llama
      | MobKind::Camel
      | MobKind::IronGolem
      | MobKind::Mooshroom => SoundGroup::Friendly,
    }
  }

  /// The group of `sound`: a category that the owner's sound table plays its
  /// event in, where "the entity's" is the player, who makes these sounds.
  ///
  /// APPROX: some are in another group than in the table, since they are
  /// not what its category says (R609). The shrine that sinks (`Reveal`)
  /// belongs to the blocks, and not to the hostile creatures. The heart, the
  /// sails, the hum and the horn of an End ship belong to the surroundings,
  /// and not to a warden, a dragon, a beacon and the jukebox. The whole
  /// ritual of the pedestals belongs to the blocks, its chimes, its eyes and
  /// its compass too (R610), and so does the bell of a wing gate, which the
  /// table has among the records (R632). The choosing of a pattern belongs
  /// to the Loom, which is a block; the table has it among the clicks of the
  /// screens, which have no slider here (R652). The table does not say where
  /// eating, drinking, a breaking item and the shield are played, which are
  /// the player's here.
  ///
  /// All sounds of the gates before the challenge rooms belong to the blocks
  /// (R695). APPROX: for eight of them the table has something else, since
  /// they are note blocks, an axe, a trident, a whirlpool and a guardian
  /// there, and for `WaterRises` it has nothing.
  ///
  /// Of the fight with the dragon (R647) her own sounds, the Endermen's, the
  /// dread and the charge are those of hostile creatures, and the glass, the
  /// crystals, their gust (R702) and the stone belong to the blocks. APPROX:
  /// for four of these the table has something else, since they are a mace,
  /// a note block, a warden and the weather there: `CrystalLands`,
  /// `CrystalTick`, `GreatBlast` and `StoneBreaks`.
  pub fn of_sound(sound: Sound) -> SoundGroup {
    match sound {
      Sound::Hiss
      | Sound::DragonGrowl
      | Sound::DragonFlap
      | Sound::DragonHurt
      | Sound::DragonShoot
      | Sound::DragonRush
      | Sound::DragonHeart
      | Sound::DragonEnds
      | Sound::CrystalDread
      | Sound::CrystalCharge
      | Sound::EndermanScreams => SoundGroup::Hostile,
      Sound::PotionBreak
      | Sound::EyeFlies
      | Sound::MooshroomEat
      | Sound::MooshroomMilk
      | Sound::MooshroomStew => SoundGroup::Friendly,
      Sound::Explode
      | Sound::Fuse
      | Sound::Reveal
      | Sound::Bell
      | Sound::LoomTakes
      | Sound::Shuttle
      | Sound::VeinClick
      | Sound::LightReturns
      | Sound::IronDoor
      | Sound::Chime
      | Sound::FireCrackle
      | Sound::BathLight
      | Sound::PageTurn
      | Sound::BookPut
      | Sound::MooringParts
      | Sound::PedestalSet
      | Sound::PedestalTaken
      | Sound::EyeSet
      | Sound::RitualStart
      | Sound::RitualVoice
      | Sound::RitualChime
      | Sound::RitualFlash
      | Sound::EyesSpent
      | Sound::CompassMade
      | Sound::RitualBroken
      | Sound::GateMoves
      | Sound::GateNote
      | Sound::WeavePick
      | Sound::SculkBloom
      | Sound::SculkSpread
      | Sound::PortalOpens
      | Sound::DyeUsed
      | Sound::InkUsed
      | Sound::WaxOn
      | Sound::SignLocked
      | Sound::XylophoneNote
      | Sound::CowbellNote
      | Sound::IronNote
      | Sound::HarpNote
      | Sound::DoorOpens
      | Sound::DoorShuts
      | Sound::TrapdoorOpens
      | Sound::TrapdoorShuts
      | Sound::GateFlies
      | Sound::WoodBreaks
      | Sound::ChainTight
      | Sound::ChainMoves
      | Sound::HeavyLands
      | Sound::DrawbarSlides
      | Sound::IronDoorShuts
      | Sound::SwordDrawn
      | Sound::WheelTurns
      | Sound::SwordFalls
      | Sound::GuardWakes
      | Sound::WaterSinks
      | Sound::WaterRises
      | Sound::GuardGlares
      | Sound::HalvesMeet
      | Sound::FireFlares
      | Sound::BellHums
      | Sound::GlassyRing
      | Sound::CrystalLament
      | Sound::CrystalLands
      | Sound::CrystalTick
      | Sound::GreatBlast
      | Sound::StoneBreaks
      | Sound::WellBursts => SoundGroup::Blocks,
      Sound::Eat
      | Sound::Burp
      | Sound::Drink
      | Sound::Hurt
      | Sound::Sweep
      | Sound::Pop
      | Sound::OrbTaken
      | Sound::Bow
      | Sound::ArrowHit
      | Sound::SmallFall
      | Sound::BigFall
      | Sound::EquipWings
      | Sound::Wind
      | Sound::ItemBreak
      | Sound::Totem
      | Sound::BathSplash
      | Sound::ShieldBlock
      | Sound::ShieldBreak
      | Sound::HeartStruck => SoundGroup::Players,
      Sound::Rocket
      | Sound::Heartbeat
      | Sound::SailFalls
      | Sound::Horn
      | Sound::ShipLeaves
      | Sound::Hum => SoundGroup::Ambient,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::mob_events::mob_events;
  use crate::music_track::MusicTrack;
  use crate::sound_bank::read_table;
  use haiku_content::MobCue;
  use serde_json::Value;
  use std::path::Path;

  /// The events of the owner's sound table.
  fn events() -> Value {
    let folder =
      Path::new(env!("CARGO_MANIFEST_DIR")).join("../../textures/sounds");
    read_table(&folder).expect("the table reads")
  }

  /// The categories that the table plays the event `name` in.
  fn categories(events: &Value, name: &str) -> Vec<String> {
    let plays = events[name]["plays"].as_array().expect("plays");
    plays
      .iter()
      .filter_map(|play| play["category"].as_str())
      .map(str::to_string)
      .collect()
  }

  #[test]
  fn r609_every_group_has_a_place_a_key_and_a_label_of_its_own() {
    for (at, group) in SoundGroup::ALL.into_iter().enumerate() {
      assert_eq!(group.index(), at, "{group:?}");
      assert_eq!(SoundGroup::from_key(group.key()), Some(group));
      let labels = SoundGroup::ALL.iter().map(|other| other.label());
      let same = labels.filter(|label| *label == group.label());
      assert_eq!(same.count(), 1, "{group:?}");
      // The lines of the creatures begin with `sound_mob_`.
      assert!(!group.key().starts_with("mob_"), "{group:?}");
    }
    assert_eq!(SoundGroup::from_key("voice"), None);
  }

  #[test]
  fn r647_the_music_follows_the_master_and_has_the_events_of_music() {
    assert_eq!(SoundGroup::ALL[1], SoundGroup::Music);
    assert_eq!(SoundGroup::from_key("music"), Some(SoundGroup::Music));
    let events = events();
    for track in MusicTrack::ALL {
      // R705: a piece of the game's own has no event.
      if let Some(event) = track.event() {
        let found = categories(&events, event);
        assert_eq!(found, ["MUSIC"], "{track:?}");
      }
    }
  }

  #[test]
  fn r609_a_creature_is_hostile_when_its_voice_is_in_the_table() {
    let events = events();
    for kind in MobKind::ALL {
      // What it says of its own accord, or how it is hurt.
      let name = [MobCue::Ambient, MobCue::Hurt]
        .into_iter()
        .flat_map(|cue| mob_events(kind, false, cue))
        .map(|(name, _)| name)
        .find(|name| events.get(name.as_str()).is_some())
        .expect("the creature has a voice");
      let found = categories(&events, &name);
      assert!(!found.is_empty(), "{kind:?}");
      let hostile = found.iter().all(|category| category == "HOSTILE");
      let want = if hostile {
        SoundGroup::Hostile
      } else {
        SoundGroup::Friendly
      };
      assert_eq!(SoundGroup::of_mob(kind), want, "{kind:?}: {found:?}");
    }
  }

  #[test]
  fn r609_a_sound_is_in_a_group_of_the_table_but_for_22_of_our_own() {
    let events = events();
    let ours = [
      Sound::Reveal,
      Sound::Heartbeat,
      Sound::SailFalls,
      Sound::Hum,
      Sound::Horn,
      Sound::RitualChime,
      Sound::EyesSpent,
      Sound::CompassMade,
      Sound::GateNote,
      Sound::WeavePick,
      // R695: four note blocks, an axe, a trident, a whirlpool, a guardian.
      Sound::XylophoneNote,
      Sound::CowbellNote,
      Sound::IronNote,
      Sound::HarpNote,
      Sound::SwordDrawn,
      Sound::SwordFalls,
      Sound::WaterSinks,
      Sound::GuardGlares,
      // R647: a mace, a note block, a warden and the weather.
      Sound::CrystalLands,
      Sound::CrystalTick,
      Sound::GreatBlast,
      Sound::StoneBreaks,
    ];
    for sound in Sound::ALL {
      let group = SoundGroup::of_sound(sound);
      let names: &[&str] = match group {
        SoundGroup::Master | SoundGroup::Music => {
          panic!("{sound:?} has no group")
        }
        SoundGroup::Hostile => &["HOSTILE"],
        SoundGroup::Friendly => &["NEUTRAL"],
        SoundGroup::Blocks => &["BLOCKS"],
        SoundGroup::Players => &["PLAYERS", "entity"],
        SoundGroup::Ambient => &["AMBIENT"],
      };
      let found = categories(&events, sound.event());
      if found.is_empty() {
        // The table does not say where these are played. All are the
        // player's but the water of a gate (R695).
        let want = if sound == Sound::WaterRises {
          SoundGroup::Blocks
        } else {
          SoundGroup::Players
        };
        assert_eq!(group, want, "{sound:?}");
        continue;
      }
      let listed = found.iter().any(|name| names.contains(&name.as_str()));
      let own = ours.contains(&sound);
      assert_eq!(listed, !own, "{sound:?}: {found:?}");
    }
  }
}
