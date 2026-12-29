# haiku_audio

Status: footsteps done (R385, R452), with the footstep clips of
`textures/sounds`, decoded when the device opens; the default output
device and the silent handle done (R379); stereo output and positioned
sounds done (R381); block sounds and sound effects done from the same
folder (R523); sounds that follow their source and the player while they
play, and the creatures, done (R608); the volume sliders (R609), the ritual
of the pedestals (R610), and what opens, shuts and clicks (R612); the music
and the sounds of the fight with the dragon (R647). Contract:
`docs/architecture.md` rows R379, R381, R385, R452, R461, R523, R524, R608
to R610, R612, and R647.

## Purpose

The sound output of the window. Every sound is an Ogg clip of the sound
folder (`textures/sounds`), played through the default output device in
stereo: the footsteps of a walk, the sounds of blocks that are broken,
placed, or struck, and a set of effects (R523).

No sound is generated in code. The synthesized sound bank, its loops,
its mob voices, and the ambient choice of earlier rounds are removed
(R461), with the game events that played them.

## Playback (R379)

`Audio` is the one type the game holds. It has two variants:

- `Audio::Device`: the default output device, opened once by
  `Audio::open_default(steps)` in two channels (R381). The footstep clips
  of the folder `steps` load first (R452), so a missing folder fails
  before the device is touched. Each sound is a voice of its own in the
  rodio mixer, so sounds overlap (see "Voices").
- `Audio::Silent`: from `Audio::silent`. It accepts every call and plays
  nothing. The window builds it with `--no-audio`.

`Audio::open_with` takes the opener as a parameter, so a test can make
the open fail without a device. Opening never falls back to the silent
handle: without a device and without `--no-audio`, the app returns
`AppError::Audio`, which the binary prints before it exits with
status 1. The message names the `--no-audio` flag.

The crate uses rodio 0.23.0 with `default-features = false` and
`features = ["playback", "vorbis"]`. The vorbis decoder reads the
footstep clips. On Linux the ALSA backend needs the ALSA development
package (`alsa-sys` finds it with pkg-config, for example
`libasound2-dev` on Debian and Ubuntu). The build scripts of this crate
and of `haiku_craft` pass the directory that pkg-config reports for ALSA
to the linker as an rpath, so the binaries find `libasound.so.2` at run
time from that directory, without `LD_LIBRARY_PATH`. Test binaries that
link the device layer need the same library at run time.

## Voices (R608)

A tick asks for a sound with `play_sound_at`, `play_block_at`,
`play_footstep_at`, `play_mob_at` or `play_mob_step_at`, and says where it
comes from with a `VoicePlace`:

| Place | Where it is heard |
|---|---|
| `Own(below)` | at the player himself, so many blocks below his ear: in the middle, and along with him |
| `At(place)` | at a fixed place |
| `Entity(id, last)` | at the entity `id` wherever it is, and at the last place once it is gone |
| `Toward(place, reach)` | from the side of a place, never from farther than `reach` blocks (the voice of an End ship) |

The game calls `Audio::follow` once in each frame, after its ticks, with a
`Hearing`: the ear and the look of that very frame, and two questions that
the game answers, where an entity is and where a place of the docks of an
End ship is for the player. `follow` starts what was asked for, and works
out anew how every voice that plays is heard. So a hiss changes its side
when the player turns and grows louder as the creeper comes.

`Voices` is the list of the game's side. Each `Voice` has a `VoiceLine` of
atomics to its `VoiceSource`, a rodio `Source` of our own, which reads the
clip at its pitch on the audio thread. The samples are shared by `Arc`; the
audio thread takes no lock here and asks for no memory. The source reads
the atomics every 1.5 ms and glides to the new value, 95 percent of the way
in 15 ms, so nothing clicks.

- At most 32 voices play at once (APPROX). The quietest gives way to a
  louder one. The player's own sounds, those of the blocks he works on
  included, never give way, and every other does for them.
- `hold_totem` holds every voice where it is, for a pause; `set_share` sets
  the share of its loudness that each has, also of one that plays;
  `end_clips` ends all when a world is left, and `leave_places` those that
  are not the player's own at a change of dimension. They fade in some
  40 ms.
- Cost, by estimate and not measured: on the audio thread 0.1 to 0.2
  percent of a core for a voice, and about as much again in rodio, so 5 to
  10 percent for 32; on the game's thread less than 10 microseconds in a
  frame for all.

## Music (R647)

`Audio::set_music(cue, fade)` says what music is to be heard: a `MusicCue`
with a `MusicTrack`, a level from 0 to 1 and a pitch, or none. The game calls
it in every tick, and it does nothing while the cue is what it was. The same
track goes on and glides to the new level and pitch, another one begins at
once and the one before it fades beside it. 95 percent of every change is
done after `fade` seconds. A track that has come to its end is not begun
again until the cue was another one or none.

| `MusicTrack` | Sound event | Raised by | Pitch | Goes round |
|---|---|---|---|---|
| `Fight` | `music.dragon` | 18.0 | 1.000 | yes |
| `Anger` | `music.dragon` | 22.0 | 1.122 | yes |
| `Fall` | none, our own `clair_de_lune.ogg` | 1.0 | 1.000 | no |

The figures are APPROX and measured: the track of the fight has -45.0 LUFS in
the owner's folder and comes to -20 with them. The anger is 1.7 dB louder than
the fight.

A track is a file of the owner's folder or a piece of the game's own, which
lies in the program itself (`MusicPiece`, R705; crates/audio/music/README.md).
What is heard after the end of the dragon is Debussy's Clair de lune, played
by us from a score in the public domain, at -19.6 LUFS.

- `MusicDesk`, in `DeviceOutput` beside the voices, is the list of the game's
  side. It hands out the sources that begin.
- `MusicFeed` is the thread of a track that plays. It decodes the file
  (`MusicFile`) and keeps the tank full. `MusicReel` mixes the last half
  second of a track that goes round over its beginning.
- `MusicTank` holds 65,536 frames, 1.5 seconds and 0.5 MB. It has one writer
  and one reader, no lock and no unsafe code: its cells are atomics.
- `MusicSource` is the rodio source. It reads between the frames, so the
  rate of the file and the pitch cost nothing, and glides to what its
  `MusicLine` says. When the frames run low it falls silent before the last
  one is gone, waits for 0.4 seconds of new ones, and comes back; that is
  told once on standard error.

The music has no place and is heard in both ears as it was recorded. It goes
on in a pause (L6332), begins at once and replaces what plays (L6321). It
goes by the slider `SoundGroup::Music` and by the share of all sounds, both
of which it has at once. `end_clips` ends it, when a world is left. A track
whose file is not in the folder is told when the device opens, and is
silent. Cost, by estimate and not measured: less than 1 percent of a core for
the thread, and that of a voice for the source.

## Clips and their memory (R608)

No clip is decoded in a tick. A `ClipDecoder` has a thread that decodes
the files it is given in turn. A clip that is not there yet when it is to
play is not played and not waited for.

- The footsteps are decoded when the device opens, before the window (R452).
- The clips of every `Sound` are asked for when the device opens: 85 files
  of 151 seconds, which take 26.7 MB, those of the ritual (R610), the
  four short ones of the wing gates (R632), and the five of a shield that
  stops a hit (R650), 1.4 seconds and 0.2 MB in all.
- Those of the fight with the dragon are not (`Sound::is_of_fight`): 43
  files of 145 seconds, 25.6 MB. `Audio::ready_fight` asks for them, which is
  to be done when the player comes to the End while she lives (R647).
- Nor are those of the gates before the challenge rooms
  (`Sound::is_of_tally`): 36 files of 39 seconds, 6.8 MB, that nothing else
  has. `Audio::ready_tallies` asks for them, which is to be done when the
  player first comes to a stronghold (R695).
- A block group has some 6 seconds, about 1 MB. `Audio::ready_block` asks
  for it, which the game does when the player looks at such a block or holds
  one. All groups together would take 139.8 MB.
- The clips of a creature have 0.5 to 4.8 MB, grown and young ones by
  themselves. `Audio::ready_mob` asks for them, which the game does when the
  first one of a kind comes within 32 blocks. All 22 kinds with their young
  would take 54.2 MB (307 seconds, 409 files). The work of the villagers is
  asked for by its first play, which is silent: 14 MB for all thirteen
  professions, of which the armorer and the butcher take 5 each.
- A file that the table lists and the folder does not have, and one that
  cannot be decoded, is told once on standard error with its name, and the
  game goes on without it. A table without an event that the game plays is
  an error when the device opens.

## Block sounds and effects (R523)

No sound is generated in code (R461). Every sound is an Ogg clip of the
sound folder. `SoundBank` finds the clip files of each sound when the
device opens.

Block sounds, through `Audio::play_block_at`:

| Event | Source | Sound |
|---|---|---|
| The player breaks a block | `PlayerEvent::BlockBroken` | the break of the block's group |
| The player places a block | `PlayerEvent::BlockPlaced` | the place of the block's group |
| A block is struck while mined | every 4th tick of progress | the hit of the block's group |

Which clip files a sound has, and the volume and range of each file,
come from the owner's sound table, `textures/sounds/sound_volumes.json`,
by the name of the sound's event (R524). A block group plays the events
`block.<group>.break`, `.place`, and `.hit`; a group with no event of
that name for an action plays that of the classic material of its
footstep family (stone, wood, grass, gravel, sand, snow, or wool). The
volumes are those of the owner's sound volume spec in the same folder:
`(V + 1) / 2` for a break and a place and `(V + 1) / 8` for a mining
hit, with the group's volume `V`; the gain at the source is the play
volume times the file volume, held to 1; a play volume above 1 carries
farther, 16 blocks times the volume.

Effects, through `Audio::play_sound_at` (`Sound`):

| Event | Sound | Sound event and play volume |
|---|---|---|
| A bite, every 4th tick of a meal | `Eat` | `entity.generic.eat`, 1.0 |
| The end of a meal | `Burp` | `entity.player.burp`, 0.5 |
| A gulp, every 4th tick of a drink | `Drink` | `entity.generic.drink`, 1.0 |
| The player's health dropped | `Hurt` | `entity.player.hurt`, 1.0 |
| An item stack is picked up | `Pop` | `entity.item.pickup`, 0.2 |
| An explosion | `Explode` | `entity.generic.explode`, 4.0 |
| TNT is primed | `Fuse` | `entity.tnt.primed`, 1.0 |
| An arrow is shot | `Bow` | `entity.arrow.shoot`, 1.0 |

Later sounds: `ItemBreak` (R560), `PotionBreak` (R548), `Bell` (R576),
`Totem` (R580), and `MooshroomEat`, `MooshroomMilk` and `MooshroomStew`
(R596), each appended to `Sound::ALL`.

The 17 sounds of the End ship follow (R603), from `LoomTakes` to
`MooringParts`: her loom, her awakening, her journey, the house at the
harbour and the books. They are played at 1.0 (APPROX: the table has the
heartbeat and the horn louder, which would only carry them farther), but
for three that must carry through the ship (APPROX): `VeinClick` at 4.0,
24 blocks, and `IronDoor` and `SailFalls` at 3.0, 43 and 48 blocks.
`Audio::set_hum` plays `Hum` as a second loop beside the wind, and
`Audio::set_share` sets the share of its loudness that every sound has.

The ten sounds of the pedestals and of their ritual come after them
(R610), from `PedestalSet` to `RitualBroken`, at the volumes of the table
but for the voice:

| Event | Sound | Sound event and play volume |
|---|---|---|
| An item is set on a pedestal | `PedestalSet` | `block.shelf.place_item`, 1.0 |
| An item is taken off it | `PedestalTaken` | `block.shelf.take_item`, 1.0 |
| An Eye of Ender is set on it | `EyeSet` | `block.end_portal_frame.fill`, 1.0 |
| The ritual starts | `RitualStart` | `block.beacon.activate`, 1.0 |
| The voice under the ritual | `RitualVoice` | `block.beacon.ambient`, 3.0 |
| The note of an eye that is set, and a chime for each eye in the ritual | `RitualChime` | `block.note_block.chime`, 3.0 |
| The flash | `RitualFlash` | `block.beacon.power_select`, 1.0 |
| The eyes are used up | `EyesSpent` | `entity.ender_eye.death`, 1.0 |
| The compass lies there | `CompassMade` | `item.lodestone_compass.lock`, 1.0 |
| The ritual is broken off | `RitualBroken` | `block.beacon.deactivate`, 1.0 |

Which event stands for what is APPROX. The chime is the one of the note
block, which has one clip: the four clips of `block.amethyst_block.resonate`
lie up to 1.8 to 1 apart in pitch, so no line of notes can be played on them.
The three clips of `EyeSet` lie up to 1.33 to 1 apart, so an eye has its note
from the chime as well. `RitualVoice` would carry 7 blocks at the volume of
the table, 1.0, so it is played at 3.0 and carries 19 (APPROX).

The next two belong to the wing gates of an End ship (R632), and are played
together as one begins to open or to shut: `GateMoves`, the stone
(`block.grindstone.use`, 1.0), and `GateNote`, the bell
(`block.note_block.bell`, 0.5 in place of the 3.0 of the table, since it
goes with every step through a gate; APPROX). The game gives them their
pitches (`crates/game/src/session/gates.rs`).

Two belong to the shield of the player (R650): `ShieldBlock`, a hit
that it stops (`item.shield.block`, five clips), which the game plays at a
pitch from 0.8 to 1.2 (L2547), and `ShieldBreak`, for a shield that breaks
or that an axe puts out of use (`item.shield.break`, L2546, L2548), whose one
clip is that of `ItemBreak`. The table has no volume for either, so both are
played at 1.0 (APPROX).

The next one belongs to the Loom (R652): `WeavePick`, a pattern that is
chosen (`ui.loom.select_pattern`, 0.25, five clips). A banner that is taken
out of the Loom is heard as the `Shuttle` of the Wing Loom, whose event is
that of the table for it (`ui.loom.take_result`, 1.0, two clips).

Two belong to the sculk (R679), at the volumes of the table: `SculkBloom`, a
catalyst that blooms (`block.sculk_catalyst.bloom`, 2.0, thirteen clips, 12
blocks), and `SculkSpread`, a step of the sculk that grows
(`block.sculk.spread`, 1.0, five clips).

Five belong to the End Portal and to signs (R692), all at 1.0: `PortalOpens`
(`block.end_portal.spawn`), `DyeUsed`, `InkUsed`, `WaxOn` and `SignLocked`. An
eye that goes into its frame is heard as `EyeSet`, as on a pedestal.

One belongs to the arrow of a creature (R691): `ArrowHit`, the knock as it
strikes a block or a body (`entity.arrow.hit`, 1.0, four clips),
which the game plays at a pitch from 1.09 to 1.33. The string of its bow is a
sound of the creature (`MobCue::Shoot`), at a pitch from 0.83 to 1.25 that is
drawn for each shot. The player's own arrows strike without a sound, as
before.

The 25 sounds of the gates before the challenge rooms of a stronghold are the
next (R695, docs/challenge_gates_design.md, 6), from `XylophoneNote` to
`BellHums`. Which event stands for what is APPROX. The gates also play
`RitualChime`, `GateNote`, `GateMoves`, `Chime`, `LoomTakes`, `Sweep`,
`LightReturns` and `RitualBroken`, which are there for others. The volume of
each is that of the table, and says only how far it carries: the four notes
at 3.0 carry 48 blocks, all others 16, and `WheelTurns` 5, since the table
gives its clip no more. How loud each play is the game says with
`Audio::play_sound_level_at`, whose `level` stands in place of the volume.
Its pitch is held to 0.5 to 2 as that of any sound, so the 0.45 that the
design gives the stone of gate 5 is heard as 0.5.

| Sound | Sound event | Heard at |
|---|---|---|
| `XylophoneNote` | `block.note_block.xylophone` | gate 1, its notes |
| `CowbellNote` | `block.note_block.cow_bell` | gate 2, its notes |
| `IronNote` | `block.note_block.iron_xylophone` | gate 3, its notes |
| `HarpNote` | `block.note_block.harp` | gate 5, under the bell |
| `DoorOpens`, `DoorShuts` | `block.wooden_door.open`, `.close` | gates 1 and 2 |
| `TrapdoorOpens`, `TrapdoorShuts` | `block.wooden_trapdoor.open`, `.close` | gate 1, sticking, and its plank |
| `GateFlies` | `block.fence_gate.open` | gate 1, as it gives way |
| `WoodBreaks` | `block.wood.break` | gate 1, a bang |
| `ChainTight` | `block.chain.hit` | gate 1, its chain |
| `ChainMoves` | `block.chain.place` | gate 2, as it begins |
| `HeavyLands` | `block.heavy_core.place` | gates 2, 3 and 4, at rest |
| `DrawbarSlides` | `block.iron_trapdoor.close` | gate 2, its bar |
| `IronDoorShuts` | `block.iron_door.close` | gate 3, its leaves |
| `SwordDrawn`, `SwordFalls` | `item.axe.scrape`, `item.trident.hit_ground` | gate 3, its bolt |
| `WheelTurns` | `block.crafter.craft` | gate 3, its wheels |
| `GuardWakes` | `block.conduit.activate` | gate 4, as it opens |
| `WaterSinks`, `WaterRises` | `block.bubble_column.whirlpool_inside`, `item.trident.riptide_1` | gate 4, its panels |
| `GuardGlares` | `entity.elder_guardian.ambient` | gate 4, in a fight |
| `HalvesMeet` | `block.anvil.land` | gate 5, shut |
| `FireFlares` | `item.firecharge.use` | gate 5, in a fight |
| `BellHums` | `block.bell.resonate` | all, a win |

The 18 sounds of the fight with the dragon come last (R647), from
`DragonGrowl` to `WellBursts`, the gust of a crystal (R702). Which event
stands for what, and the
volumes, which let them carry over a stage of 200 blocks, are APPROX:

| Sound | Sound event | Play volume, reach in blocks |
|---|---|---|
| `DragonGrowl` | `entity.ender_dragon.growl` | 16.0, 256 |
| `DragonFlap` | `entity.ender_dragon.flap` | 8.0, 128 |
| `DragonHurt` | `entity.ender_dragon.hurt` | 8.0, 128 |
| `DragonShoot` | `entity.ender_dragon.shoot` | 10.0, 160 |
| `DragonRush` | `entity.phantom.swoop` | 12.0, 134 |
| `DragonHeart` | `entity.warden.heartbeat` | 8.0, 128 |
| `DragonEnds` | `entity.ender_dragon.death` | 7.0, 112 |
| `GlassyRing` | `block.amethyst_cluster.break` | 10.0, 128 |
| `HeartStruck` | `entity.player.attack.crit` | 1.0, 16 |
| `CrystalLament` | `block.conduit.deactivate` | 12.0, 134 |
| `CrystalLands` | `item.mace.smash_ground_heavy` | 10.0, 160 |
| `CrystalDread` | `entity.enderman.stare` | 12.0, 192 |
| `CrystalTick` | `block.note_block.bell` | 12.0, 192 |
| `CrystalCharge` | `entity.warden.sonic_charge` | 8.0, 128 |
| `GreatBlast` | `entity.warden.sonic_boom` | 12.0, 192 |
| `StoneBreaks` | `entity.lightning_bolt.thunder` | 6.0, 96 |
| `EndermanScreams` | `entity.enderman.scream` | 4.0, 64 |
| `WellBursts` | `entity.breeze.wind_burst` | 8.0, 128 |

The two sounds of a totem's pop (R580) are heard in both ears at the
level of a sound at the player, and can be faded, held and stopped while
they play: `Audio::start_totem` starts the game's own (`TotemVoice::Own`,
the event `item.totem.use`), `Audio::start_track` a clip file of a
resource pack (`TotemVoice::Track`), `Audio::set_totem_level` fades one or
ends it at 0, and `Audio::hold_totem` holds both for a pause.
`Audio::ready_track` decodes a clip of a pack ahead, which the game does
when it takes the packs, so that no pop waits for one. A clip of a pack
that does not load is `AudioError::Clip`, which the game reports and goes
on from. One clip lasts at most 10 minutes, and those of the packs at most
20 together, which take about 202 MiB (APPROX, our own bounds).

What opens, shuts and clicks, through `Audio::play_part_at` (R612).
`MovingPart` is the family of a block with its sounds, 35 of them, and
`MovingPart::of_kind` finds that of a block kind. Each has two events of
the table, and the flag beside it says which: opened or on, shut or off.

| Family | Sound events `block.<name>...` | Play volume |
|---|---|---|
| Doors: wood, nether wood, bamboo, cherry, copper, iron | `wooden_door.open`, `.close`, and so on | 1.0 |
| Trapdoors, of the same six materials | `wooden_trapdoor.open`, `.close`, and so on | 1.0 |
| Fence gates: wood, nether wood, bamboo, cherry | `fence_gate.open`, `.close`, and so on | 1.0 |
| Chest, copper chest (plain, weathered, oxidized), barrel, shulker box | `chest.open`, `.close`, and so on | 0.5 |
| Lever | `lever.click` both ways | 0.3 |
| Buttons: wood, nether wood, bamboo, cherry, stone | `wooden_button.click_on`, `.click_off`, and so on | 1.0 |
| Pressure plates, of the same five materials, and metal | `wooden_pressure_plate.click_on`, `.click_off`, and so on | 1.0 |
| Tripwire hook | `tripwire.click_on`, `.click_off` | 0.4 |

The volumes are those that the table lists, which has none for the plain
copper chest (APPROX: that of the others). An exposed copper chest sounds
as a plain one, and a Provision Chest as a chest (APPROX). None is heard
from 16 blocks on (`MovingPart::REACH`), and the chests from 12 on. The
caller gives the pitch. They belong to the volume group of the blocks.
The ender chest of the table has no family, since the game has none.

Not built yet: the sounds of the block entities but for their lids,
the fall sounds, experience orbs and the level up, water, fire, the
interface clicks, ambient sounds, and any music but that of the dragon
(R647).

## Creatures (R608)

`Audio::play_mob_at(sound, place)` takes a `MobSound` of `haiku_content`:
the kind, whether it is young, what it does (`MobCue`), its own pitch and
the number that picks the clip. The event follows from the kind and the cue,
`entity.<name>.<cue>` (`mob_events.rs`), and is looked up when the folder
opens:

- `OTHER_EVENTS` is the list of those that the table names otherwise
  (APPROX): the mooshroom has the voice and the step of the cow, and the hop
  of a rabbit is its step.
- A young one takes `entity.baby_<name>.<cue>`, which the table has for the
  pig, the wolf, the cat, the chicken and the horse, and else the clips of
  the grown one at 1.4 of their pitch (APPROX).
- The volume is the lowest number that the table lists for the event
  (APPROX), and the lower end of a range where it lists nothing else. The
  steps of a horse have a formula there and no number, and are
  played at 0.15, as L6299 has a step.
- A cue without an event is silent. That is no error, since the table does
  not have every cue for every creature.
- No file is played twice in a row, also where the table lists one twice or
  gives it a weight, unless the sound has no other. This holds for every
  sound of the bank.

`Audio::play_mob_step_at(sound, under, place)` plays a step: the creature's
own event, of the camel that for sand on sand (L6305) and of the horse that
for wood on wood, and for a creature without one the step of the block, at
0.15 of its volume. How often a creature is heard is not decided here but in
`haiku_mobs` (`choir.rs`), by the numbers of `VOICE_PLAN` in `haiku_content`.

## Volumes (R609)

`SoundVolumes` holds the place of each volume slider, all at 1 by default:
one for each `SoundGroup` (`Master`, `Music`, `Hostile`, `Friendly`,
`Blocks`, `Players`, `Ambient`), from 0 to 1, and one for each `MobKind`, from 0 to 2,
which is the owner's wish and in no document (APPROX). Its functions give
the levels: `group` is the slider of the group times the master, `mob` that
of the creature times its group times the master, and `sound` the level of a
`Sound`, which is that of the creature that makes it, if one does.
`SoundGroup::of_mob` says which creatures are hostile and
`SoundGroup::of_sound` names the group of a sound, both by the categories of
the owner's sound table. 22 sounds have another group than there (APPROX):
the shrine that sinks and the chimes, the eyes and the compass of the ritual
are of the blocks, and so are the bell of a wing gate (R632), the pattern
that is chosen at a Loom (R652), eight sounds of the gates before the
challenge rooms (R695: their four notes, the sword of gate 3 as it is drawn
and as it falls, and the water that sinks and the guard of gate 4), the
landing, the clock and the blast of a crystal and the stone that breaks
(R647); the heart, the sails, the hum and the horn of an End ship are of the
surroundings. There is no slider for the jukebox, weather, voices and the
interface, since the game has no such sound.

`Audio::set_volumes` keeps the sliders, in the silent handle too, and
`Audio::volumes` gives them back. Each voice knows its slider
(`VolumeSlider`) and asks for its level in every frame, so a slider that is
moved is heard at once, also in the wind, the hum and the sounds of a totem.
The steps of a creature go by its own slider and those of the player by
`Players`; the clip of a totem animation goes by the source that its pack
names. At a level of 0 nothing begins (L6259). A
level above 1 raises a sound, and what is heard is held to 1 at the end,
after the distance (`Gains::held`), so a creature that is at its loudest
beside the player is raised far from him and carries no farther (APPROX).

`Audio::try_mob` and `Audio::try_group` play one sound at the level of a
slider, so that it can be set by ear: in both ears, at half of the loudness
at the source, as from the middle of the range, since most voices could not
be raised there (APPROX). A trial ends the one before it, and it is heard in
a pause and with no world. The voice of a creature is its event
`entity.<name>.ambient`, or `.hurt` for the creeper and the iron golem, which
have no other; the mooshroom has the voice of the cow (APPROX). The groups
have a bell, a zombie, a pig, a stone that is put down, a bite of food and a
rocket. The music has four seconds of the track of the fight, at the level
that it has when it plays, and no trial while music plays (R647).

## Footsteps (R382, R385, R452)

`footsteps_for_walk` plans the steps of a walk: one step for each
stride of walked distance (APPROX, one block), with the group's gain and
pitch (L6299). `BlockSound` is the group of a block kind, and
`block_sound_map.rs` maps every kind to its group (APPROX, R385). The
family of a group (`StepSet`) names the one folder of its clips (R664), so
the steps of a walk never change between two materials.

`StepPack` holds a walk pool and a run pool for each family. A step
picks its clip by the splitmix64 mix of its step number, modulo the pool
size, and never repeats the clip it played last in that pool (APPROX).
A sprint plays a run clip where the family has any, and a walk clip
otherwise (APPROX: the spec gives no sprint sound). A clip is mono at
`SAMPLE_RATE_HZ`, 44,100 Hz (APPROX), and the pitch is read at the
group's pitch, clamped to 0.5 to 2.0 (L6259).

`Audio::play_footstep_at(step, place)` places a step. The game plans the
steps of a walk in `crates/game/src/footsteps.rs`, and
`Session::play_footsteps` plays them at the player's feet, with which they
go along (R608).

## Spatial playback (R381)

`Listener::new(position, yaw)` takes the player's eye and yaw, with the
camera's convention: yaw 0 faces +Z, and the listener's right is its
forward direction crossed with up. `Session::hear` builds the listener of
each frame from the eye and the look that the frame shows, the mouse motion
that no tick has taken yet included (R608). In third person the ear stays
at the eye, and with the camera in front it turns with the camera, so that
a sound comes from the side at which the picture has its source (APPROX).

- Pan: the way from the listener to the source is projected on the
  listener's right, giving a pan from -1 (left) to +1 (right). The
  channels take the equal-power law: the angle `(pan + 1) * pi / 4`
  gives a left level of its cosine and a right level of its sine
  (APPROX; the spec gives no pan law, L6263). A source ahead or behind
  pans centre at about 0.707 in each channel. A source above or below is
  centred, and one that flies over the head passes from ear to ear by
  degrees, since the whole way counts and not only its level part (R608).
- The far ear (R608, APPROX): it keeps a quarter of the level of the near
  one (`FAR_EAR_SHARE`), and hears a sound from straight one side 0.6 ms
  later (`EAR_DELAY_SECONDS`), so that headphones do not feel one-sided.
- Behind (R608, APPROX): a low pass that grows toward the back makes a
  sound duller, with a corner of some 3 kHz straight behind (`BACK_CLEAR`).
- Attenuation: the level is `1 - d / 16` for a distance `d` in blocks
  (APPROX), linear to zero at 16 blocks (L6263 names a linear fall-off
  and an audible range, and L6358 says the range was not confirmed). A
  source at or beyond 16 blocks plays nothing.
- The distance is the full three-dimensional distance.

Gaps (R381, R608): the directional audio setting that is on, which uses
head-related transfer function audio (L5753, L6259), is not built, and no
cue tells above from below. Walls do not dull a sound, and nothing changes
its pitch by its speed. The wind, the hum and the sounds of a totem are the
same in both ears.

## APPROX values

Every duration, gain, and rate that the spec does not give is APPROX
(L5960). The clip rate is 44,100 Hz. The downmix to mono is the mean of
the channels, and the resampling is linear. The step stride is one
block (L6298, L6358). The footstep gain is 0.15 times the group's volume
(L6299), and the pitch is the group's (L6295).

## Not built (gaps)

- Block break, block place, and item pickup sounds: silent (R461). They
  wait for clips of their own. The spec gives the break and place a
  sound type each (L6281, L6295), but the sound folder holds no clip for
  them.
- Every other sound event of the spec: hurt, death, attacks, machines,
  weather, and the rest of L6269 to L6285. None is made (R461).
- Looping sounds and music (L91, L6339 to L6354), but for the wind of a
  glide (R558), the hum of an End ship (R603) and the three tracks of the
  dragon (R647).
- Of the creatures (L6269 to L6271) what no creature of this game does: a
  zombie at a door, a witch that drinks and throws, a horse that jumps, a
  fox that bites, an armadillo that rolls up, and so on. The falls of a
  creature and its splashes are silent too.
- Volume: sliders for jukeboxes, weather, voices and the interface
  (L6247 to L6258), since the game has no such sound (R609; see Volumes).
- Output device: only the default device opens, once at start. The
  device picker (L5751, L6259) and the reaction when the device
  disappears or the default changes (L6259) are not built; a lost
  device is not reopened.
- The footstep families: the muffled, combination, and inside-block
  steps (L6300 to L6302), the crystal chime (L6303), the swimming sounds
  and splash (L6304), the camel sand steps (L6305), the climbing interval
  (L6306), and the sculk vibrations of the steps (L6298). The group's
  pitch is applied to the footstep clip (R452).
- Captions (L5752) are not built.

## Tests

All in `src/`, named `r379_...`, `r380_...`, `r381_...`, `r382_...`,
`r385_...`, `r452_...`, `r603_...`, `r608_...`, `r609_...`, `r610_...`,
`r612_...`, `r632_...`, `r647_...`, or `r650_...`.

- R379: the error text (`audio_error.rs`); the missing-device reason, the
  channel count, and the sample rate (`device_output.rs`); the silent
  handle, the injected open failure, and the opener that runs once
  (`audio.rs`).
- R380: the handle's `Debug` names its variant (`audio.rs`).
- R381: the pan, the fall-off, and the range in `listener.rs`, and the
  silent handle's positions in `audio.rs`.
- R382: the step sets and groups (`step_set.rs`, `block_sound.rs`), and
  the walk plan in `footstep.rs`.
- R385: the block kind map, which names every kind (no wildcard over the
  kind itself), in `block_sound_map.rs`; the footstep gain in `gains.rs`;
  the silent handle's footstep in `audio.rs`; and the walk plan and its
  tests in `crates/game/src/footsteps.rs`.
- R603: the 17 sounds of the End ship (`sound.rs`); how far the light, the
  doors and the sails carry (`sound_bank.rs`); the volume of a loop
  (`device_output.rs`); the voice of the ship (`hearing.rs`); and the
  silent handle (`audio.rs`).
- R608: all four sides, the turn of the listener and a source overhead
  (`listener.rs`); the places of a sound (`hearing.rs`); a playing voice
  that changes its side without a click, that is held, ended, delayed and
  dulled (`voice_source.rs`); a hiss whose player turns and whose creeper
  runs and vanishes, the limit of 32, the change of dimension and the
  leaving of a world (`voices.rs`); and the decoding beside the game
  (`clip_decoder.rs`, `sound_bank.rs`). They read what the device would
  play straight from the `VoiceSource`.
- R608, the creatures: the names of the events, the list of the others, the
  volume and the steps (`mob_events.rs`); which creature is heard with what,
  how loud, the young ones, the decoding of a kind and the pick of a clip
  (`sound_bank.rs`), all with the real table and folder.
- R609: the groups against the owner's table (`sound_group.rs`), the levels
  and their ranges (`sound_volumes.rs`), a slider that is moved while a
  sound plays (`voices.rs`), the voice of every creature for the trial of
  its slider (`sound_bank.rs`), the hold at 1 (`gains.rs`), the loudness of
  a trial (`device_output.rs`), and the silent handle (`audio.rs`).
- R610: the ten sounds of the pedestals, with their events and volumes
  (`sound.rs`). When and how high they play, and how loud they are
  together, is tested in `crates/game/src/session/pedestals.rs`.
- R650: the two sounds of a shield, their events and volumes (`sound.rs`),
  and their clips (`sound_bank.rs`).
- R632: the two sounds of a wing gate, their events and volumes
  (`sound.rs`), and that both are equally loud (`sound_bank.rs`).
- R695: the 25 sounds of the gates before the challenge rooms, their events
  and volumes (`sound.rs`); how far they carry, that a play is as loud as it
  is asked for, and that nobody decodes them who comes to no stronghold
  (`sound_bank.rs`); their groups (`sound_group.rs`), the group of the block
  (`block_sound_map.rs`), and the silent handle (`audio.rs`).
- R612: the families, their events and their blocks (`moving_part.rs`),
  their clips, volumes and reach against the table (`sound_bank.rs`), and
  the silent handle (`audio.rs`).
- R452: the footstep clips in `step_pack.rs` (the real folder found from
  the crate's manifest, a scratch folder for the errors, the clip names
  by kind and number, the no-repeat rule, the pitch and its clamp, and the
  resampling), the families and folder table in `step_set.rs`, and the
  gait and step in `footstep.rs`.

- R647: every frame of a track in order, with a slow and with a fast reader
  (`music_tank.rs`); the seam of a track that goes round (`music_reel.rs`);
  the length, the loudness and the seam of the real files (`music_file.rs`,
  which decodes both as a whole); the thread, full, at its end and without a
  listener (`music_feed.rs`); the glides (`music_line.rs`); pitch, rate, end,
  want of frames and trial (`music_source.rs`); what a cue begins and what it
  does not (`music_desk.rs`); the 18 sounds of the fight, their reach, and
  that nobody decodes them who stays out of the End (`sound.rs`,
  `sound_bank.rs`); their groups (`sound_group.rs`).

No test needs a sound device: the device path is covered only through
its error mapping and the injected opener.
