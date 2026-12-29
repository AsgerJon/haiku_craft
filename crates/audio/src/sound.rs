//! Sound: the sound effects that are not tied to a block's material
//! (architecture R523).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A sound effect that is not tied to a block's material (Spec 13.7.3,
/// the generic creature and player sounds and the entity sounds).
///
/// Each one names its sound event. The owner's sound table
/// (`textures/sounds/sound_volumes.json`) lists the clip files of every
/// event, and the sound volume spec beside it gives the volume each is
/// played at (R524).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
  /// A bite of food, while the player eats.
  Eat,
  /// The end of a meal.
  Burp,
  /// A gulp, while the player drinks.
  Drink,
  /// The player is hurt.
  Hurt,
  /// An item is picked up.
  Pop,
  /// An explosion.
  Explode,
  /// A primed TNT starts its fuse.
  Fuse,
  /// An arrow leaves the bow.
  Bow,
  /// A creeper's fuse starts and it hisses (four-creatures spec 7.2;
  /// R530).
  Hiss,
  /// The shrine of a stronghold's deep hall sinks and shows its portal
  /// (stronghold design 13.2; R538). The table's event for an End portal
  /// coming to life, the only one that fits.
  Reveal,
  /// A light fall or crash hurts the player (the elytra spec, "Wear and
  /// collision damage"; R558).
  SmallFall,
  /// A hard fall or crash hurts the player (R558).
  BigFall,
  /// A firework rocket is lit (R558).
  Rocket,
  /// Wings are put on (the elytra spec, "Item"; R558).
  EquipWings,
  /// The wind of a glide. It plays as a loop, through `Audio::set_wind`
  /// (R558).
  Wind,
  /// An item breaks: a worn armour piece reaches its durability (Spec
  /// 13.7.3 (L6272); R560). APPROX: a tool and a bow that break play
  /// nothing yet, though L6272 names the sound for items in general; the
  /// issue that R560 answers speaks of armour only. A shield has
  /// `ShieldBreak`.
  ItemBreak,
  /// The bottle of a thrown splash or lingering potion breaks (R548).
  PotionBreak,
  /// A bell rings (Spec 13.7.3 (L6276); R576).
  Bell,
  /// A totem saves its holder (R580). It is heard through
  /// `Audio::start_totem`, since it can be faded and stopped.
  Totem,
  /// A mooshroom eats a flower (Spec L6270; stew document, 6.2; R596).
  MooshroomEat,
  /// A mooshroom fills a bowl with mushroom stew (L6270; R596).
  MooshroomMilk,
  /// A mooshroom fills a bowl with the stew of a flower (L6270; R596). Its
  /// clips are those of `MooshroomMilk`.
  MooshroomStew,
  // The End ship: her loom, her awakening, her journey, the house at the
  // end of it and the books (docs/end_ship_design.md, 7.9; R603).
  /// The Wing Loom takes its fruit (R603).
  LoomTakes,
  /// The Wing Loom at work (R603), and a banner that is taken out of a Loom
  /// (R652).
  Shuttle,
  /// The light runs along the vein of the ship, lamp by lamp (R603).
  VeinClick,
  /// The Heart of the ship beats (R603).
  Heartbeat,
  /// The light comes back to the ship (R603).
  LightReturns,
  /// The iron doors of the castle open, in an End ship of the plan before
  /// R632 (R603).
  IronDoor,
  /// A sail falls from its yard (R603).
  SailFalls,
  /// The course on the map in the floor has reached its end, or a stand
  /// has got its book (R603).
  Chime,
  /// The horn of the ship (R603).
  Horn,
  /// The ship leaves her pier (R603).
  ShipLeaves,
  /// The hum of the ship under way. It plays as a loop, through
  /// `Audio::set_hum` (R603).
  Hum,
  /// The fire in the house at the harbour (R603).
  FireCrackle,
  /// The player steps into the bath of the house (R603).
  BathSplash,
  /// The bath takes the player home (R603).
  BathLight,
  /// A page of a book is turned (R603).
  PageTurn,
  /// A book is laid on a stand (R603).
  BookPut,
  /// A mooring of the ship parts (R603).
  MooringParts,
  // The pedestals and the ritual of the twelve eyes (the design of the
  // better stronghold, 6.1 to 6.4; R610).
  /// An item is set on a pedestal (R610).
  PedestalSet,
  /// An item is taken off a pedestal (R610).
  PedestalTaken,
  /// An Eye of Ender is set on a pedestal, in place of `PedestalSet`. The
  /// game plays a note of `RitualChime` with it (R610).
  EyeSet,
  /// The twelve eyes start the ritual (R610).
  RitualStart,
  /// The low voice under the ritual, which swells by itself (R610). The
  /// table lets it carry 7 blocks only.
  RitualVoice,
  /// A chime of the ritual, one for each eye round the ring, and the note of
  /// an eye that is set (R610).
  ///
  /// APPROX: the chime of the note block, which has one clip. The four
  /// clips of the resonating amethyst are tuned up to 1.8 to 1 apart, so a
  /// line that rises could not be heard on them.
  RitualChime,
  /// The flash at the end of the ritual (R610).
  RitualFlash,
  /// The twelve eyes are used up (R610).
  EyesSpent,
  /// The Ender Compass lies on the keystone (R610).
  CompassMade,
  /// The ritual is broken off (R610).
  RitualBroken,
  // The wing gates of an End ship (R632).
  /// The leaves of a wing gate slide, stone on stone (R632). The game plays
  /// it low.
  GateMoves,
  /// The note of a wing gate that opens or shuts, with `GateMoves` (R632).
  GateNote,
  // The shield of the player (Spec 6.4; R650).
  /// A raised shield stops a hit (L2547; R650). The game plays it at a pitch
  /// from 0.8 to 1.2.
  ShieldBlock,
  /// A shield breaks, or an axe puts it out of use (L2546, L2548; R650). Its
  /// clip is that of `ItemBreak`.
  ShieldBreak,
  /// A pattern is chosen in the Loom (R652). What is taken out of it is
  /// heard as `Shuttle`.
  WeavePick,
  /// The sweep of a sword (R671).
  Sweep,
  /// A sculk catalyst blooms, because something died near it (R679).
  SculkBloom,
  /// Sculk spreads by a step (R679).
  SculkSpread,
  /// The twelfth eye opens an End Portal (R692). An eye that goes into its
  /// frame is heard as `EyeSet`.
  PortalOpens,
  /// A dye colours a sign (R692).
  DyeUsed,
  /// Ink makes a sign glow, or takes the glow away (R692).
  InkUsed,
  /// Honeycomb locks a sign (R692).
  WaxOn,
  /// A sign that is locked refuses a use (R692).
  SignLocked,
  /// The arrow of a creature strikes a block or a body (bow document, 11;
  /// R691). The game plays it at a pitch from 1.09 to 1.33.
  ArrowHit,
  // The gates before the challenge rooms of a stronghold
  // (docs/challenge_gates_design.md, 6; R695). They are decoded when he
  // first comes to a stronghold, and not at the start
  // (`Sound::is_of_tally`). The game gives each play a pitch and a volume of
  // its own (`Audio::play_sound_level_at`).
  /// A note of gate 1: dry wood (R695).
  XylophoneNote,
  /// A note of gate 2 (R695).
  CowbellNote,
  /// A note of gate 3 (R695).
  IronNote,
  /// A note of gate 5, under that of its bell (`GateNote`; R695). Gate 4 has
  /// the chime of the ritual (`RitualChime`).
  HarpNote,
  /// The door of gate 1 and the leaves of gate 2 begin to swing (R695).
  DoorOpens,
  /// The door of gate 1 and the leaves of gate 2 fall shut (R695).
  DoorShuts,
  /// The door of gate 1 sticks, and its plank goes up (R695).
  TrapdoorOpens,
  /// The plank of gate 1 falls across (R695).
  TrapdoorShuts,
  /// The door of gate 1 gives way (R695).
  GateFlies,
  /// Wood takes a blow, at gate 1 (R695).
  WoodBreaks,
  /// The chain of gate 1 catches the door (R695).
  ChainTight,
  /// The leaves of gate 2 come loose (R695).
  ChainMoves,
  /// Something heavy comes to rest, at gates 2, 3 and 4 (R695).
  HeavyLands,
  /// The drawbar of gate 2 goes in or out (R695).
  DrawbarSlides,
  /// The leaves of gate 3 meet (R695).
  IronDoorShuts,
  /// The sword of gate 3 is drawn up (R695).
  SwordDrawn,
  /// A tooth of the wheels of gate 3 (R695). The table lets it carry 5
  /// blocks only.
  WheelTurns,
  /// The sword of gate 3 falls into its place (R695).
  SwordFalls,
  /// The guard of gate 4 lets somebody through (R695).
  GuardWakes,
  /// The panels of gate 4 sink (R695).
  WaterSinks,
  /// The panels of gate 4 rush up (R695).
  WaterRises,
  /// The voice of the guard of gate 4 as a fight begins (R695).
  GuardGlares,
  /// The two halves of gate 5 meet (R695).
  HalvesMeet,
  /// The fire of gate 5 flares up as a fight begins (R695).
  FireFlares,
  /// The hum of a bell under the chord of a win (R695).
  BellHums,
  // The dragon of the End, her crystals and her towers
  // (docs/dragon_design.md, 10.3; R647). They are decoded when he comes to
  // the End while she lives, and not at the start (`Sound::is_of_fight`).
  /// The voice of the dragon; played lower it is her cry (R647).
  DragonGrowl,
  /// A beat of her wings (R647). Its clips are those of `SailFalls`.
  DragonFlap,
  /// An arrow strikes her heart (R647).
  DragonHurt,
  /// She spits a ball of fire (R647).
  DragonShoot,
  /// She comes down on him in a pass (R647).
  DragonRush,
  /// Her heart beats (R647). Its clips are those of `Heartbeat`.
  DragonHeart,
  /// The roar of her end, 12 seconds long (R647).
  DragonEnds,
  /// What strikes her or a crystal does no harm (R647).
  GlassyRing,
  /// The one blow by hand hits her heart (R647).
  HeartStruck,
  /// A crystal loses its glass and falls: a tone that sinks (R647).
  CrystalLament,
  /// A crystal strikes the floor of its tower (R647).
  CrystalLands,
  /// The dread under the clock of a crystal, which swells (R647).
  CrystalDread,
  /// A tick of that clock (R647).
  CrystalTick,
  /// The last breath before a crystal, or she, blows up (R647).
  CrystalCharge,
  /// A crystal, or she, blows up (R647).
  GreatBlast,
  /// The stones of a tower or of the island break (R647).
  StoneBreaks,
  /// An Enderman runs from her and screams (R647).
  EndermanScreams,
  /// The wave of a crystal comes out of the well of its tower, and later the
  /// ring of its blast passes by: a gust (R702).
  WellBursts,
  /// An experience orb goes into the player (R732).
  OrbTaken,
  /// An Eye of Ender leaves his hand (R732).
  EyeFlies,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Sound {
  /// Number of sounds, the length of `Sound::ALL`.
  pub const COUNT: usize = 108;

  /// Every sound, in declaration order.
  pub const ALL: [Sound; Sound::COUNT] = [
    Sound::Eat,
    Sound::Burp,
    Sound::Drink,
    Sound::Hurt,
    Sound::Pop,
    Sound::Explode,
    Sound::Fuse,
    Sound::Bow,
    Sound::Hiss,
    Sound::Reveal,
    Sound::SmallFall,
    Sound::BigFall,
    Sound::Rocket,
    Sound::EquipWings,
    Sound::Wind,
    Sound::ItemBreak,
    Sound::PotionBreak,
    Sound::Bell,
    Sound::Totem,
    Sound::MooshroomEat,
    Sound::MooshroomMilk,
    Sound::MooshroomStew,
    Sound::LoomTakes,
    Sound::Shuttle,
    Sound::VeinClick,
    Sound::Heartbeat,
    Sound::LightReturns,
    Sound::IronDoor,
    Sound::SailFalls,
    Sound::Chime,
    Sound::Horn,
    Sound::ShipLeaves,
    Sound::Hum,
    Sound::FireCrackle,
    Sound::BathSplash,
    Sound::BathLight,
    Sound::PageTurn,
    Sound::BookPut,
    Sound::MooringParts,
    Sound::PedestalSet,
    Sound::PedestalTaken,
    Sound::EyeSet,
    Sound::RitualStart,
    Sound::RitualVoice,
    Sound::RitualChime,
    Sound::RitualFlash,
    Sound::EyesSpent,
    Sound::CompassMade,
    Sound::RitualBroken,
    Sound::GateMoves,
    Sound::GateNote,
    Sound::ShieldBlock,
    Sound::ShieldBreak,
    Sound::WeavePick,
    Sound::Sweep,
    Sound::SculkBloom,
    Sound::SculkSpread,
    Sound::PortalOpens,
    Sound::DyeUsed,
    Sound::InkUsed,
    Sound::WaxOn,
    Sound::SignLocked,
    Sound::ArrowHit,
    Sound::XylophoneNote,
    Sound::CowbellNote,
    Sound::IronNote,
    Sound::HarpNote,
    Sound::DoorOpens,
    Sound::DoorShuts,
    Sound::TrapdoorOpens,
    Sound::TrapdoorShuts,
    Sound::GateFlies,
    Sound::WoodBreaks,
    Sound::ChainTight,
    Sound::ChainMoves,
    Sound::HeavyLands,
    Sound::DrawbarSlides,
    Sound::IronDoorShuts,
    Sound::SwordDrawn,
    Sound::WheelTurns,
    Sound::SwordFalls,
    Sound::GuardWakes,
    Sound::WaterSinks,
    Sound::WaterRises,
    Sound::GuardGlares,
    Sound::HalvesMeet,
    Sound::FireFlares,
    Sound::BellHums,
    Sound::DragonGrowl,
    Sound::DragonFlap,
    Sound::DragonHurt,
    Sound::DragonShoot,
    Sound::DragonRush,
    Sound::DragonHeart,
    Sound::DragonEnds,
    Sound::GlassyRing,
    Sound::HeartStruck,
    Sound::CrystalLament,
    Sound::CrystalLands,
    Sound::CrystalDread,
    Sound::CrystalTick,
    Sound::CrystalCharge,
    Sound::GreatBlast,
    Sound::StoneBreaks,
    Sound::EndermanScreams,
    Sound::WellBursts,
    Sound::OrbTaken,
    Sound::EyeFlies,
  ];

  /// Position of this sound in `ALL`.
  pub fn index(self) -> usize {
    self as usize
  }

  /// The name of this sound's event in the owner's sound table.
  pub fn event(self) -> &'static str {
    match self {
      Sound::Eat => "entity.generic.eat",
      Sound::Burp => "entity.player.burp",
      Sound::Drink => "entity.generic.drink",
      Sound::Hurt => "entity.player.hurt",
      Sound::Pop => "entity.item.pickup",
      Sound::Explode => "entity.generic.explode",
      Sound::Fuse => "entity.tnt.primed",
      Sound::Bow => "entity.arrow.shoot",
      Sound::Hiss => "entity.creeper.primed",
      Sound::Reveal => "block.end_portal.spawn",
      Sound::SmallFall => "entity.player.small_fall",
      Sound::BigFall => "entity.player.big_fall",
      Sound::Rocket => "entity.firework_rocket.launch",
      Sound::EquipWings => "item.armor.equip_elytra",
      Sound::Wind => "item.elytra.flying",
      Sound::ItemBreak => "entity.item.break",
      Sound::PotionBreak => "entity.splash_potion.break",
      Sound::Bell => "block.bell.use",
      Sound::Totem => "item.totem.use",
      Sound::MooshroomEat => "entity.mooshroom.eat",
      Sound::MooshroomMilk => "entity.mooshroom.milk",
      Sound::MooshroomStew => "entity.mooshroom.suspicious_milk",
      Sound::LoomTakes => "block.respawn_anchor.charge",
      Sound::Shuttle => "ui.loom.take_result",
      Sound::VeinClick => "block.copper_bulb.turn_on",
      Sound::Heartbeat => "entity.warden.heartbeat",
      Sound::LightReturns => "block.beacon.activate",
      Sound::IronDoor => "block.iron_door.open",
      Sound::SailFalls => "entity.ender_dragon.flap",
      Sound::Chime => "block.amethyst_block.chime",
      Sound::Horn => "item.goat_horn.sound.4",
      Sound::ShipLeaves => "block.portal.travel",
      Sound::Hum => "block.beacon.ambient",
      Sound::FireCrackle => "block.campfire.crackle",
      Sound::BathSplash => "entity.generic.splash",
      Sound::BathLight => "block.beacon.power_select",
      Sound::PageTurn => "item.book.page_turn",
      Sound::BookPut => "item.book.put",
      Sound::MooringParts => "block.chain.break",
      Sound::PedestalSet => "block.shelf.place_item",
      Sound::PedestalTaken => "block.shelf.take_item",
      Sound::EyeSet => "block.end_portal_frame.fill",
      Sound::RitualStart => "block.beacon.activate",
      Sound::RitualVoice => "block.beacon.ambient",
      Sound::RitualChime => "block.note_block.chime",
      Sound::RitualFlash => "block.beacon.power_select",
      Sound::EyesSpent => "entity.ender_eye.death",
      Sound::CompassMade => "item.lodestone_compass.lock",
      Sound::RitualBroken => "block.beacon.deactivate",
      Sound::GateMoves => "block.grindstone.use",
      Sound::GateNote => "block.note_block.bell",
      Sound::ShieldBlock => "item.shield.block",
      Sound::ShieldBreak => "item.shield.break",
      Sound::WeavePick => "ui.loom.select_pattern",
      Sound::Sweep => "entity.player.attack.sweep",
      Sound::SculkBloom => "block.sculk_catalyst.bloom",
      Sound::SculkSpread => "block.sculk.spread",
      Sound::PortalOpens => "block.end_portal.spawn",
      Sound::DyeUsed => "item.dye.use",
      Sound::InkUsed => "item.ink_sac.use",
      Sound::WaxOn => "item.honeycomb.wax_on",
      Sound::SignLocked => "block.sign.waxed_interact_fail",
      Sound::ArrowHit => "entity.arrow.hit",
      Sound::XylophoneNote => "block.note_block.xylophone",
      Sound::CowbellNote => "block.note_block.cow_bell",
      Sound::IronNote => "block.note_block.iron_xylophone",
      Sound::HarpNote => "block.note_block.harp",
      Sound::DoorOpens => "block.wooden_door.open",
      Sound::DoorShuts => "block.wooden_door.close",
      Sound::TrapdoorOpens => "block.wooden_trapdoor.open",
      Sound::TrapdoorShuts => "block.wooden_trapdoor.close",
      Sound::GateFlies => "block.fence_gate.open",
      Sound::WoodBreaks => "block.wood.break",
      Sound::ChainTight => "block.chain.hit",
      Sound::ChainMoves => "block.chain.place",
      Sound::HeavyLands => "block.heavy_core.place",
      Sound::DrawbarSlides => "block.iron_trapdoor.close",
      Sound::IronDoorShuts => "block.iron_door.close",
      Sound::SwordDrawn => "item.axe.scrape",
      Sound::WheelTurns => "block.crafter.craft",
      Sound::SwordFalls => "item.trident.hit_ground",
      Sound::GuardWakes => "block.conduit.activate",
      Sound::WaterSinks => "block.bubble_column.whirlpool_inside",
      Sound::WaterRises => "item.trident.riptide_1",
      Sound::GuardGlares => "entity.elder_guardian.ambient",
      Sound::HalvesMeet => "block.anvil.land",
      Sound::FireFlares => "item.firecharge.use",
      Sound::BellHums => "block.bell.resonate",
      Sound::DragonGrowl => "entity.ender_dragon.growl",
      Sound::DragonFlap => "entity.ender_dragon.flap",
      Sound::DragonHurt => "entity.ender_dragon.hurt",
      Sound::DragonShoot => "entity.ender_dragon.shoot",
      Sound::DragonRush => "entity.phantom.swoop",
      Sound::DragonHeart => "entity.warden.heartbeat",
      Sound::DragonEnds => "entity.ender_dragon.death",
      Sound::GlassyRing => "block.amethyst_cluster.break",
      Sound::HeartStruck => "entity.player.attack.crit",
      Sound::CrystalLament => "block.conduit.deactivate",
      Sound::CrystalLands => "item.mace.smash_ground_heavy",
      Sound::CrystalDread => "entity.enderman.stare",
      Sound::CrystalTick => "block.note_block.bell",
      Sound::CrystalCharge => "entity.warden.sonic_charge",
      Sound::GreatBlast => "entity.warden.sonic_boom",
      Sound::StoneBreaks => "entity.lightning_bolt.thunder",
      Sound::EndermanScreams => "entity.enderman.scream",
      Sound::WellBursts => "entity.breeze.wind_burst",
      Sound::OrbTaken => "entity.experience_orb.pickup",
      Sound::EyeFlies => "entity.ender_eye.launch",
    }
  }

  /// Whether this is one of the sounds of the fight with the dragon, whose
  /// clips are not decoded when the game starts but when he comes to the End
  /// while she lives (`Audio::ready_fight`; R647). They take 25.6 MB, which
  /// nobody has to bear who does not go there. Three have the clips of an
  /// End ship and of a wing gate, which are there from the start.
  pub fn is_of_fight(self) -> bool {
    matches!(
      self,
      Sound::DragonGrowl
        | Sound::DragonFlap
        | Sound::DragonHurt
        | Sound::DragonShoot
        | Sound::DragonRush
        | Sound::DragonHeart
        | Sound::DragonEnds
        | Sound::GlassyRing
        | Sound::HeartStruck
        | Sound::CrystalLament
        | Sound::CrystalLands
        | Sound::CrystalDread
        | Sound::CrystalTick
        | Sound::CrystalCharge
        | Sound::GreatBlast
        | Sound::StoneBreaks
        | Sound::EndermanScreams
        | Sound::WellBursts
    )
  }

  /// Whether this is one of the sounds that only the gates before the
  /// challenge rooms have, whose clips are not decoded when the game starts
  /// but when he first comes to a stronghold (`Audio::ready_tallies`; R695).
  /// They take 6.8 MB. Those of the doors, the trapdoors, the fence gate and
  /// `ChainMoves` are there from the start, for others need them too.
  pub fn is_of_tally(self) -> bool {
    matches!(
      self,
      Sound::XylophoneNote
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
    )
  }

  /// The volume this sound is played at (the sound volume spec): an
  /// item pickup 0.2, an explosion 4.0, which is no louder than 1 and
  /// carries 64 blocks, a lit rocket 3.0, a bell 2.0, whose clips carry it
  /// 384 blocks (R576), the bite of a mooshroom 2.0 (R596), the burp 0.5,
  /// and the others 1.0. The table has no play site for eating, drinking,
  /// a breaking item and the two sounds of a shield, and the spec gives 1.0
  /// as the working value for such events ("Gaps"; APPROX for the breaking
  /// item, R560, and the shield, R650).
  ///
  /// APPROX: the sounds of the End ship are played at 1.0 but for three
  /// (R603). The table has its heartbeat at 5 and its horn at 16, which
  /// would be no louder, and would carry them over 80 and 256 blocks; they
  /// are played 6 blocks from the ear. It has no number for the leaving,
  /// and a range, 0.5 to 1.5, for the fire.
  ///
  /// The three carry farther than 1.0 would have them, since they run away
  /// from the player or are heard from the room he is in. The light along
  /// the vein, whose clip the table lets carry 6 blocks, is played at 4.0
  /// and carries 24. The iron doors at 3.0 carry 43 blocks and the sails,
  /// which the table has at 5, at 3.0 carry 48.
  ///
  /// The sounds of the pedestals and the ritual have the volumes of the
  /// table (R610): 1.0, and 3.0 for the chime, which is no louder than 1 and
  /// carries 48 blocks.
  ///
  /// The stone of a wing gate has the volume of the table, 1.0, and a clip
  /// that is half as loud. Its bell is played at 0.5, where the table has it
  /// at 3.0 for a note block: it goes with every step through the gate, and
  /// is to be no louder than the stone (APPROX, R632). Both carry 16 blocks.
  ///
  /// The choosing of a pattern has the volume of the table, 0.25 (R652).
  /// So have the bloom of a sculk catalyst, 2.0, whose clips are a quarter
  /// as loud and carry 12 blocks, and the sculk that spreads, 1.0 (R679).
  ///
  /// Those of the gates before the challenge rooms are the volumes of the
  /// table too, 1.0 for the one that it has none for (`WaterRises`, APPROX).
  /// They say how far such a sound carries: a note 48 blocks, all others 16,
  /// and `WheelTurns` 5. How loud it is the game says for each play (R695;
  /// `Audio::play_sound_level_at`).
  ///
  /// APPROX: those of the dragon are our own (R647). The stage is 200 blocks
  /// wide and 120 high, so what tells him where she is and what a crystal
  /// does has to carry over it: 16 blocks for each 1.0, times the volume of
  /// the file. Her voice carries 256 blocks, the clock of a crystal 192, a
  /// scream of an Enderman 64, and the blow by hand the usual 16. None is
  /// louder than 1 for it.
  pub fn volume(self) -> f32 {
    match self {
      Sound::Pop => 0.2,
      Sound::HalvesMeet => 0.3,
      Sound::WeavePick | Sound::ChainTight => 0.25,
      Sound::Burp | Sound::GateNote => 0.5,
      Sound::DragonGrowl => 16.0,
      Sound::DragonRush
      | Sound::CrystalLament
      | Sound::CrystalDread
      | Sound::CrystalTick
      | Sound::GreatBlast => 12.0,
      Sound::DragonShoot | Sound::GlassyRing | Sound::CrystalLands => 10.0,
      Sound::DragonFlap
      | Sound::DragonHurt
      | Sound::DragonHeart
      | Sound::CrystalCharge
      | Sound::WellBursts => 8.0,
      Sound::DragonEnds => 7.0,
      Sound::StoneBreaks => 6.0,
      Sound::Explode | Sound::VeinClick | Sound::EndermanScreams => 4.0,
      Sound::Rocket
      | Sound::IronDoor
      | Sound::SailFalls
      | Sound::RitualVoice
      | Sound::RitualChime
      | Sound::XylophoneNote
      | Sound::CowbellNote
      | Sound::IronNote
      | Sound::HarpNote => 3.0,
      Sound::Bell | Sound::MooshroomEat | Sound::SculkBloom => 2.0,
      Sound::Eat
      | Sound::Drink
      | Sound::Hurt
      | Sound::Fuse
      | Sound::Bow
      | Sound::Hiss
      | Sound::Reveal
      | Sound::SmallFall
      | Sound::BigFall
      | Sound::EquipWings
      | Sound::Wind
      | Sound::ItemBreak
      | Sound::PotionBreak
      | Sound::Totem
      | Sound::MooshroomMilk
      | Sound::MooshroomStew
      | Sound::LoomTakes
      | Sound::Shuttle
      | Sound::Sweep
      | Sound::SculkSpread
      | Sound::PortalOpens
      | Sound::DyeUsed
      | Sound::InkUsed
      | Sound::WaxOn
      | Sound::SignLocked
      | Sound::ArrowHit
      | Sound::DoorOpens
      | Sound::DoorShuts
      | Sound::TrapdoorOpens
      | Sound::TrapdoorShuts
      | Sound::GateFlies
      | Sound::WoodBreaks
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
      | Sound::FireFlares
      | Sound::BellHums
      | Sound::Heartbeat
      | Sound::LightReturns
      | Sound::Chime
      | Sound::Horn
      | Sound::ShipLeaves
      | Sound::Hum
      | Sound::FireCrackle
      | Sound::BathSplash
      | Sound::BathLight
      | Sound::PageTurn
      | Sound::BookPut
      | Sound::MooringParts
      | Sound::PedestalSet
      | Sound::PedestalTaken
      | Sound::EyeSet
      | Sound::RitualStart
      | Sound::RitualFlash
      | Sound::EyesSpent
      | Sound::CompassMade
      | Sound::RitualBroken
      | Sound::GateMoves
      | Sound::ShieldBlock
      | Sound::ShieldBreak
      | Sound::HeartStruck
      | Sound::EyeFlies => 1.0,
      // Orbs come by the dozen (the owner's table; R732).
      Sound::OrbTaken => 0.1,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_index_follows_the_all_order() {
    assert_eq!(Sound::ALL.len(), Sound::COUNT);
    for (position, sound) in Sound::ALL.iter().enumerate() {
      assert_eq!(sound.index(), position);
    }
  }

  #[test]
  fn every_sound_names_an_event_and_a_volume() {
    for sound in Sound::ALL {
      // R538: the reveal is a block event of the table. R558: the wings
      // have item events. R603: the shuttle of the loom is an event of the
      // screens.
      let known = ["entity.", "block.", "item.", "ui."];
      let event = sound.event();
      assert!(known.iter().any(|k| event.starts_with(k)), "{sound:?}");
      assert!(sound.volume() > 0.0, "{sound:?}");
    }
    assert_eq!(Sound::Pop.volume(), 0.2);
    assert_eq!(Sound::Explode.volume(), 4.0);
  }

  #[test]
  fn r538_the_reveal_is_the_end_portal_spawn_event_at_volume_1() {
    assert_eq!(Sound::Reveal.event(), "block.end_portal.spawn");
    assert_eq!(Sound::Reveal.volume(), 1.0);
  }

  #[test]
  fn r530_the_hiss_is_the_creeper_primed_event_at_volume_1() {
    assert_eq!(Sound::Hiss.event(), "entity.creeper.primed");
    assert_eq!(Sound::Hiss.volume(), 1.0);
  }

  #[test]
  fn r560_a_breaking_item_is_the_item_break_event_at_volume_1() {
    assert_eq!(Sound::ItemBreak.event(), "entity.item.break");
    assert_eq!(Sound::ItemBreak.volume(), 1.0);
  }

  #[test]
  fn r548_the_breaking_bottle_keeps_its_place_at_volume_1() {
    // The table plays `entity.splash_potion.break` at 1.0, and the sound
    // is appended, so that the older indexes keep their places. R576
    // appends the bell after it, so it is no longer the last one.
    assert_eq!(Sound::ALL[16], Sound::PotionBreak);
    assert_eq!(Sound::PotionBreak.index(), 16);
    assert_eq!(Sound::PotionBreak.event(), "entity.splash_potion.break");
    assert_eq!(Sound::PotionBreak.volume(), 1.0);
    assert_eq!(Sound::ItemBreak.index(), 15);
    assert_eq!(Sound::Wind.index(), 14);
  }

  #[test]
  fn r576_the_bell_keeps_its_place_at_volume_2() {
    // R580 appends the totem after it, so it is no longer the last one.
    assert_eq!(Sound::ALL[17], Sound::Bell);
    assert_eq!(Sound::Bell.event(), "block.bell.use");
    assert_eq!(Sound::Bell.volume(), 2.0);
  }

  #[test]
  fn r580_the_totem_keeps_its_place_at_volume_1() {
    // R596 appends the mooshroom after it, and R603 the End ship.
    assert_eq!(Sound::ALL[18], Sound::Totem);
    assert_eq!(Sound::Totem.event(), "item.totem.use");
    assert_eq!(Sound::Totem.volume(), 1.0);
  }

  #[test]
  fn r596_the_three_sounds_of_the_mooshroom_follow_the_totem() {
    // The table plays the bite at 2.0 and the two others at 1.0.
    let want = [
      (Sound::MooshroomEat, "entity.mooshroom.eat", 2.0),
      (Sound::MooshroomMilk, "entity.mooshroom.milk", 1.0),
      (
        Sound::MooshroomStew,
        "entity.mooshroom.suspicious_milk",
        1.0,
      ),
    ];
    for (at, (sound, event, volume)) in want.into_iter().enumerate() {
      assert_eq!(Sound::ALL[19 + at], sound);
      assert_eq!(sound.event(), event);
      assert_eq!(sound.volume(), volume);
    }
  }

  #[test]
  fn r603_the_17_sounds_of_the_end_ship_keep_their_places() {
    // Three of them carry far. R610 appends the ritual after them.
    let ship = &Sound::ALL[22..39];
    assert_eq!(ship.len(), 17);
    assert_eq!(ship[0], Sound::LoomTakes);
    assert_eq!(ship[16], Sound::MooringParts);
    for &sound in ship {
      let wanted: f32 = match sound {
        Sound::VeinClick => 4.0,
        Sound::IronDoor | Sound::SailFalls => 3.0,
        _ => 1.0,
      };
      assert_eq!(sound.volume(), wanted, "{sound:?}");
    }
    // Each is an event of its own, so no two are the same sound.
    let mut events: Vec<&str> = ship.iter().map(|s| s.event()).collect();
    events.sort_unstable();
    events.dedup();
    assert_eq!(events.len(), 17);
    assert_eq!(Sound::Shuttle.event(), "ui.loom.take_result");
    assert_eq!(Sound::Hum.event(), "block.beacon.ambient");
  }

  #[test]
  fn r610_the_ten_sounds_of_the_ritual_follow_the_end_ship() {
    let want = [
      (Sound::PedestalSet, "block.shelf.place_item"),
      (Sound::PedestalTaken, "block.shelf.take_item"),
      (Sound::EyeSet, "block.end_portal_frame.fill"),
      (Sound::RitualStart, "block.beacon.activate"),
      (Sound::RitualVoice, "block.beacon.ambient"),
      (Sound::RitualChime, "block.note_block.chime"),
      (Sound::RitualFlash, "block.beacon.power_select"),
      (Sound::EyesSpent, "entity.ender_eye.death"),
      (Sound::CompassMade, "item.lodestone_compass.lock"),
      (Sound::RitualBroken, "block.beacon.deactivate"),
    ];
    for (at, (sound, event)) in want.into_iter().enumerate() {
      assert_eq!(Sound::ALL[39 + at], sound);
      assert_eq!(sound.event(), event);
      let far = [Sound::RitualVoice, Sound::RitualChime];
      let wanted: f32 = if far.contains(&sound) { 3.0 } else { 1.0 };
      assert_eq!(sound.volume(), wanted, "{sound:?}");
    }
  }

  #[test]
  fn r632_the_stone_and_the_bell_of_a_gate_keep_their_places() {
    // R650 appends the shield after them.
    assert_eq!(Sound::ALL[49..51], [Sound::GateMoves, Sound::GateNote]);
    assert_eq!(Sound::GateMoves.event(), "block.grindstone.use");
    assert_eq!(Sound::GateMoves.volume(), 1.0);
    assert_eq!(Sound::GateNote.event(), "block.note_block.bell");
    assert_eq!(Sound::GateNote.volume(), 0.5);
  }

  #[test]
  fn r650_the_two_sounds_of_a_shield_keep_their_places_at_volume_1() {
    // R652 appends the Loom after them.
    let shield = [Sound::ShieldBlock, Sound::ShieldBreak];
    assert_eq!(Sound::ALL[51..53], shield);
    assert_eq!(shield.map(|s| s.volume()), [1.0, 1.0]);
    let events = shield.map(|s| s.event());
    assert_eq!(events, ["item.shield.block", "item.shield.break"]);
  }

  #[test]
  fn r671_the_sweep_of_a_sword_stands_before_the_fight() {
    assert_eq!(Sound::ALL[54], Sound::Sweep);
    assert_eq!(Sound::Sweep.event(), "entity.player.attack.sweep");
    assert_eq!(Sound::Sweep.volume(), 1.0);
  }

  #[test]
  fn r679_the_two_sounds_of_sculk_have_the_volumes_of_the_table() {
    let sculk = [Sound::SculkBloom, Sound::SculkSpread];
    assert_eq!(Sound::ALL[55..57], sculk);
    assert_eq!(sculk.map(|s| s.volume()), [2.0, 1.0]);
    let events = sculk.map(|s| s.event());
    assert_eq!(events, ["block.sculk_catalyst.bloom", "block.sculk.spread"]);
  }

  #[test]
  fn r692_the_portal_and_the_signs_have_the_volumes_of_the_table() {
    let want = [
      (Sound::PortalOpens, "block.end_portal.spawn"),
      (Sound::DyeUsed, "item.dye.use"),
      (Sound::InkUsed, "item.ink_sac.use"),
      (Sound::WaxOn, "item.honeycomb.wax_on"),
      (Sound::SignLocked, "block.sign.waxed_interact_fail"),
    ];
    for (at, (sound, event)) in want.into_iter().enumerate() {
      assert_eq!(Sound::ALL[57 + at], sound);
      assert_eq!((sound.event(), sound.volume()), (event, 1.0));
    }
  }

  #[test]
  fn r691_the_knock_of_an_arrow_follows_the_sculk() {
    assert_eq!(Sound::ALL[62], Sound::ArrowHit);
    assert_eq!(Sound::ArrowHit.event(), "entity.arrow.hit");
    assert_eq!(Sound::ArrowHit.volume(), 1.0);
  }

  #[test]
  fn r695_the_25_sounds_of_the_tally_gates_stand_before_the_fight() {
    let want = [
      (Sound::XylophoneNote, "block.note_block.xylophone", 3.0),
      (Sound::CowbellNote, "block.note_block.cow_bell", 3.0),
      (Sound::IronNote, "block.note_block.iron_xylophone", 3.0),
      (Sound::HarpNote, "block.note_block.harp", 3.0),
      (Sound::DoorOpens, "block.wooden_door.open", 1.0),
      (Sound::DoorShuts, "block.wooden_door.close", 1.0),
      (Sound::TrapdoorOpens, "block.wooden_trapdoor.open", 1.0),
      (Sound::TrapdoorShuts, "block.wooden_trapdoor.close", 1.0),
      (Sound::GateFlies, "block.fence_gate.open", 1.0),
      (Sound::WoodBreaks, "block.wood.break", 1.0),
      (Sound::ChainTight, "block.chain.hit", 0.25),
      (Sound::ChainMoves, "block.chain.place", 1.0),
      (Sound::HeavyLands, "block.heavy_core.place", 1.0),
      (Sound::DrawbarSlides, "block.iron_trapdoor.close", 1.0),
      (Sound::IronDoorShuts, "block.iron_door.close", 1.0),
      (Sound::SwordDrawn, "item.axe.scrape", 1.0),
      (Sound::WheelTurns, "block.crafter.craft", 1.0),
      (Sound::SwordFalls, "item.trident.hit_ground", 1.0),
      (Sound::GuardWakes, "block.conduit.activate", 1.0),
      (Sound::WaterSinks, "block.bubble_column.whirlpool_inside", 1.0),
      (Sound::WaterRises, "item.trident.riptide_1", 1.0),
      (Sound::GuardGlares, "entity.elder_guardian.ambient", 1.0),
      (Sound::HalvesMeet, "block.anvil.land", 0.3),
      (Sound::FireFlares, "item.firecharge.use", 1.0),
      (Sound::BellHums, "block.bell.resonate", 1.0),
    ];
    assert_eq!(want.len(), 25);
    for (at, (sound, event, volume)) in want.into_iter().enumerate() {
      assert_eq!(Sound::ALL[63 + at], sound);
      assert_eq!((sound.event(), sound.volume()), (event, volume));
    }
    assert_eq!(Sound::ALL[63 + 25], Sound::DragonGrowl);
    for sound in Sound::ALL {
      let row = want.iter().any(|(tally, ..)| *tally == sound);
      assert_eq!(sound.is_of_tally(), row, "{sound:?}");
      assert!(!(sound.is_of_tally() && sound.is_of_fight()), "{sound:?}");
    }
  }

  #[test]
  fn r652_the_choosing_of_a_pattern_has_the_volume_of_the_table() {
    assert_eq!(Sound::ALL[53], Sound::WeavePick);
    assert_eq!(Sound::WeavePick.event(), "ui.loom.select_pattern");
    assert_eq!(Sound::WeavePick.volume(), 0.25);
  }

  #[test]
  fn r647_the_18_sounds_of_the_fight_keep_together_and_carry_far() {
    let want = [
      (Sound::DragonGrowl, "entity.ender_dragon.growl", 16.0),
      (Sound::DragonFlap, "entity.ender_dragon.flap", 8.0),
      (Sound::DragonHurt, "entity.ender_dragon.hurt", 8.0),
      (Sound::DragonShoot, "entity.ender_dragon.shoot", 10.0),
      (Sound::DragonRush, "entity.phantom.swoop", 12.0),
      (Sound::DragonHeart, "entity.warden.heartbeat", 8.0),
      (Sound::DragonEnds, "entity.ender_dragon.death", 7.0),
      (Sound::GlassyRing, "block.amethyst_cluster.break", 10.0),
      (Sound::HeartStruck, "entity.player.attack.crit", 1.0),
      (Sound::CrystalLament, "block.conduit.deactivate", 12.0),
      (Sound::CrystalLands, "item.mace.smash_ground_heavy", 10.0),
      (Sound::CrystalDread, "entity.enderman.stare", 12.0),
      (Sound::CrystalTick, "block.note_block.bell", 12.0),
      (Sound::CrystalCharge, "entity.warden.sonic_charge", 8.0),
      (Sound::GreatBlast, "entity.warden.sonic_boom", 12.0),
      (Sound::StoneBreaks, "entity.lightning_bolt.thunder", 6.0),
      (Sound::EndermanScreams, "entity.enderman.scream", 4.0),
      // R702: the gust of a crystal.
      (Sound::WellBursts, "entity.breeze.wind_burst", 8.0),
    ];
    assert_eq!(want.len(), 18);
    // They stand behind one another.
    let first = Sound::DragonGrowl.index();
    for (at, (sound, event, volume)) in want.into_iter().enumerate() {
      assert_eq!(Sound::ALL[first + at], sound);
      assert_eq!(sound.event(), event, "{sound:?}");
      assert_eq!(sound.volume(), volume, "{sound:?}");
    }
    for sound in Sound::ALL {
      let row = want.iter().any(|(fight, ..)| *fight == sound);
      assert_eq!(sound.is_of_fight(), row, "{sound:?}");
    }
  }

  #[test]
  fn r732_an_orb_is_soft_and_an_eye_is_not() {
    let want = [
      (Sound::OrbTaken, "entity.experience_orb.pickup", 0.1),
      (Sound::EyeFlies, "entity.ender_eye.launch", 1.0),
    ];
    for (sound, event, volume) in want {
      assert_eq!((sound.event(), sound.volume()), (event, volume));
      assert!(!sound.is_of_fight() && !sound.is_of_tally(), "{sound:?}");
    }
  }
}
