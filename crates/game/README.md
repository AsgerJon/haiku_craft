# haiku_game

Status: plan (wave W5). Contract: `docs/architecture.md` sections
3.10 and 5.

## Purpose

The game: screens and their UI models, settings and key bindings,
chat and commands, world creation and opening, and `Session`, which
owns one loaded world and runs the tick order of section 5 (chunk
loading on worker threads, event routing, autosave).

## Spec sections owned

| Sections | Label | Notes |
|---|---|---|
| 1.10.1 | MUST | seed and default world |
| 9.13.2 (v1 commands) | MUST | all at level 2 |
| 9.13.2 (setblock, fill, effect) | SHOULD | |
| 11.2.1, 11.2.2, 11.4.1 | MUST | tick, permissions |
| 11.3 (single player), 11.5.4 | SHOULD | |
| 12.1, 12.2.2 to 12.2.4, 12.2.6, 12.3.1, 12.3.2, | MUST | |
| 12.4, 12.7, 12.9 subset, 12.10, 12.11.1 | MUST | |
| 12.4.2, 12.5.12 | SHOULD | |

Integration tests for the whole game live in `tests/` (section 9).

## Public API outline

`Game`, `GameConfig`, `GameError`, `Session`, `CreateWorldOptions`,
`UiFrame`, `UiPrim`, `UiRect`, `InputEvent`, `Key`, `Settings`,
`KeyBindings`, `CommandOutput`, `CommandError`, `PermissionLevel`.
From R534, the fights of the stronghold: `Fight`, `DefenderUnit`,
`FightTable` (the waves of every level, one file, by the owner's table of
R670: one wave in each arena, three to a level), `StrongholdCells`,
`StrongholdSync`, and `Session::fight`. He who dies in a stronghold begins
his level anew (`session/fights.rs`). `VaultTable` is the one reward, behind
the last level (R669), and `session/lore.rs` writes the glowing signs and
brings the signs and vaults of older land to the plan (R668). From R540 the spawners (`session/spawners.rs`): the
ring of vex spawners of the sanctuary is seeded when its chunks load,
and an awake spawner makes its creatures (`run_spawners`).
From R629 `session/halls.rs` brings the rooms of a stronghold that were
written with stairs that ended at a wall to the plan of today, one part a
tick, when its chunks are there, nobody is in it, and it takes neither a
chest of the player nor the ground on which he would wake. From R698
`StrongholdCells::clear_crowns` takes the corbels of such land from over the
gates of the arenas while no fight runs, where the crowns of the gates stand.
From R538, the reveal and the paired portals: `RevealRun` (the sinking
of the shrine, `SINK_TICKS`), `PortalLink` (where a portal of a
stronghold leads), `Session::reveal_run`, `Session::take_facing` (the
yaw a trip turned the player to; the game takes it into its look), and
the End exit service (`session/end_exit.rs`).
From R561 the Creative inventory (`creative_input.rs`,
`creative_list.rs`). From R572 every screen closes through
`Session::close_menu`, and `session/saving.rs` holds what a session does
round its saves. From R576 `Session::watch_trade` ends a visit to a
villager that is gone.
From R580 the pop of a totem: `TotemStage` holds the pop that is running
and whose turn is next, `session/totem.rs` runs it, plays its sounds and
has the command `totem play|stop|info`. The app gives the animations of
the resource packs to `Game::set_totem_library`, which decodes their clips
and takes out those that do not load, and draws what
`Session::totem_views` returns. `totem_next` in the options file keeps the
turn.
From R590 the command `enchant <enchantment> [level]` and `enchant clear`
(`EnchantOp`, `session/enchant_cmd.rs`): it works on the item in the main
hand by the rules of the Enchanting Table and the Anvil, takes the names of
`Enchantment::command_name` with or without `minecraft:`, and the chat
completes them. A tooltip lists the enchantments of an item under its name.
From R592 the chat: `ChatPlace` lays the open and the closed chat out as the
same `ChatRow`s, at `Game::chat_scale`; the crate jiff tells the time of day
of a line in the time zone of the computer; `ChatFile` keeps what the player
sends in `chat_history.txt`, where it adds each sent line to what the file
holds by then. The last two begin with `Game::start_chat`, which only the
window calls, so a headless run and a test touch no file and tell the time in
UTC. `UiFrame::take_panorama` takes the turning sky out of the frame of a
menu, so that the window draws it under the overlay and paints the menu once.
From R597 the list of the status effects beside the inventory
(`screen_layout/effect_list.rs`), and `lingering_effects` in the options
file, which the Video Settings switch as "Lingering effect indicator".
`Game::effects_listed` has the HUD leave its icons out while the list is
open.
From R600 the great End ships: `fixed_stock.rs` holds the contents of their
chests, and `session/ship_cmd.rs` has the command `ship`. In the End,
`ship board` sets the player on the deck of the nearest one, `ship status`
says where she lies, and `ship rebuild` writes the plan into her loaded
chunks anew, takes away what only an older plan had there (R630) and fills
the chests that have no contents. Aboard a ship all
three mean that ship. The words `wake`,
`sail <ticks>` and `home` set the voyage (R605), and `house` takes him to the
house where a voyage ends (R604), from anywhere, as `dream` does (R618).
From R601 the Wing Loom and the books of an End ship. `session/looms.rs`
runs the looms after the brewing stands, lights them, plays their sounds,
and calls `loom_started` once for each start. `session/books.rs` fills the
lecterns that generation placed and holds the open book
(`Session::reading`), which `Screen::Book` shows page by page. The app gives
the texts to `Game::set_book_texts` before the player can open a book.
From R604 the harbour, the house and the sleep. `session/harbour.rs` writes
the harbour once into each `Full` chunk of land that was saved before
(`EndRecord::harbour` lists the chunks that are done), wards the house and
the piers, and runs the fire and the bath, which leaves the End by
`Session::leave_end`, as the exit portal does. `drowsiness.rs` is the table
of the sleep, by its ticks. `session/sleep.rs` runs it for a player whose
ship sails (`voyage_ticks`) and makes the picture black (`Session::veil`).
Since R618 he wakes in the house of the dream and no longer in this one.
From R605 the End ships lie at their piers: `Fleet` and `NearShip` hold the
ships in range and the arithmetic between the land and their docks,
`session/voyage.rs` says which land stays loaded for them and who goes over
into the other space, `session/moorings.rs` looks through a new site and
keeps wards, piers and first stones, `session/sailing.rs` runs the voyage
(the loom watch, the clock with the pace that the land allows, the road,
docking and going home), and `session/ship_view.rs` answers the rest of the
game. `Session::place` is where the player is seen in the land; his own
place may lie in the docks. Whoever plays a sound, prints a place or takes
one from a command goes by it (`Fleet::between`, `Session::own_space`).
From R606 the list of worlds: `ScreenLayout::select_world` lays a ground of
half black behind all places of the list and gives each world a
`UiPrim::ListRow` of its own, with a gap to the next, the place of its
picture and the folder that the window finds the picture by. The picture is
`thumbnail.png` in the folder of the world (`Game::world_picture`). This
crate says when one is to be taken (`world_in_view`, `open_world_picture`,
`take_last_picture`) and writes the bytes it is given
(`write_world_picture`); the window takes, reads and paints it, so a
headless run writes none. A search puts the list back at its top, and the
wheel stops at the last world that the search finds.
From R608 the sounds follow. `Session::play_sound` takes a `VoicePlace`: the
player himself, a fixed place in the coordinates of its space, an entity, or
the way to a place. `Game::frame_at` calls `Session::hear`
(`session/hearing.rs`) after its ticks, also while the world is paused, with
the look that the frame shows; it starts the sounds of those ticks and lets
those that play follow the eye, the look, the entities between two ticks and
the ships (`Fleet::between`). A tick alone, as in a headless run, starts
none. `Session::ready_block_sounds` has the clips of the blocks at hand
decoded ahead. `Session::play_cries` plays what the creatures of the tick
were heard with, once at the end of what may hurt one, each sound bound to
its creature and a step with the block under it, and has the clips of a kind
decoded when the first of it comes near. A villager haggles when its trades
open, says yes to a trade and no to one that it refuses
(`Session::answer_trade`), and no when it has none. The creatures have a
count of their own to pick the clips by, beside `Session::sound_count`.
From R609 the volume options: `Screen::Sounds` has a slider for each
`SoundGroup` of haiku_audio, and `Screen::MobSounds` one for each creature,
the hostile ones first, with its spawn egg, on the ground of R606
(`screen_layout/sounds.rs`). It scrolls by rows and has two columns from a
canvas of 468 units on. A slider goes in steps of 5 percent, that of a
creature up to 200 (APPROX). `sound_input.rs` moves these sliders while the
mouse button stays down, also beside them (`Game::sliding`), gives each
change to `Audio::set_volumes` at once, and plays a trial when the button
comes up (`Audio::try_mob`, `Audio::try_group`). The middle of the handle
follows the cursor (`UiFrame::slider_along`; a handle of 8 units, APPROX), so
a press on it changes nothing, and only the slider that is held is lit
(`UiFrame::show_held`). From R656 every other slider is held in the same way:
the screens keep their size while that of the GUI scale moves, and the open
world takes the distances when the button comes up (`use_distances`). The
options file has seven lines `sound_<key>`, that of the music since R647,
and one `sound_mob_<name>` for each creature that is not at 1, so 29 at most
with 22 creatures. A line that is not there means 1, and a value out of the
range of its slider is held to it.
From R652 the Loom has a window (`screen_layout/weave.rs`): three slots, a
grid of 4 by 4 patterns that the wheel and the scroll bar move, the banner
that would come of them, and the result. Choosing a pattern is heard as
`WeavePick`, taking a banner as `Shuttle`. A banner that falls without a
player keeps its layers (`session/banners.rs`).

From R610 the pedestals and their ritual are heard
(`session/pedestals.rs`). An item that is set or taken comes as a
`PlayerEvent`. With an eye the chime of the ritual sounds, a note of `NOTES`
higher for each eye that lies on its figure already; it stays on the lowest
where no ritual can start. The table `CUES` has every tick, sound, pitch and
place of the ritual; the flash plays at twice the speed, so that it is
loudest while it is seen and not over the lock of the compass. The cues go
by the clock of the keystone, which is saved, so a ritual that is loaded in
the middle plays what is left and one that stands still is silent. A ritual
that is broken off is heard once, also when the keystone itself is gone
(`Session::rituals`). All moments, notes and places are APPROX. Every sound
of it goes through `Session::play_at_pitch`, which leaves the pitch out until
the join with R608. Gap: the clips that a ritual has begun play to their end
when it is broken off.
From R612 what opens, shuts and clicks is heard (`session/parts.rs`). The
`WorldEvent::PartMoved` of a tick are gathered, and `Session::hear_parts`
plays the nearest four within reach at the end of the tick.
`Session::hear_lid` plays the lid of a chest, a barrel or a shulker box at
the container when its screen opens, and when it closes, for whatever
reason, since `Session::close_menu` calls it. The pitch goes by the count
of sounds, from 0.9 to 1, and takes no random number of the world.
From R682 a boat in the half block that the lid of a shulker box moves into
keeps it shut (`Session::hold_lid_shut` in `session/lids.rs`, right after the
player's tick). What a block does there is the world's
(`World::container_is_held_shut`). A dispenser sets a shulker box down as a
block, with its lid away from the dispenser (`triggered.rs`, R681).
From R616 the dream (`docs/aether_design.md`). `session/aether.rs` gives the
world the wards of the island before any land of it is asked for
(`Session::guard_aether`, from `create` and `switch_dimension`), and runs the
horn, the bell, the hint at the book and the wind. What sinks under the
clouds comes back: an item and a falling block to the doorstep, a boat with
its chest beside the porch, and the player by `catch_faller`, who has his
turn first. Fire, food and bath are those of `session/harbour.rs`, by the
dimension. No creature appears there. `Session::drawn_distance` holds the
render distance to 12 chunks in the dream, and the simulation distance is
held as well; whoever draws asks `Game::drawn_distance` and not the options,
or the loading screen waits for land that is never made. A trip is asked for
by `Session::dream_trip`, and `session/dreaming.rs` makes it, at the end of
the tick (R618). The command `dream` leads there, `dream wake` home, and
`dream rebuild` writes the plan into the loaded chunks anew (`DreamOp`). All
figures and lines are APPROX.
From R617 a ship passes far out in the dream (`session/far_ship.rs`). She is
only seen: `Session::ship_sights` lists her and `Session::kept_rects` keeps
her chunks, and she has no place in the fleet, no wards and no air. Where she
is follows from the tick of her round, which stands still behind the loading
screen; the bell on the pier ends the pause between two passes. She enters
and leaves the list of what is drawn where the haze hides all of her, seen
from the pier and from the islets. `SAILS` takes her away with all that
belongs to her. All of it is APPROX.
From R618 (docs/aether_design.md, 7 to 9) a sleep can lead into the dream of
the Aether and home again. `session/homes.rs` makes the list of the places in
which he can wake (`WakePoint`, by the key `WakeAt`): his respawn point, his
other homes, the one used last first, and the spawn of the world.
`Session::wake_points` leaves out the beds that share a house with one
before them (16 blocks, APPROX), and `Session::first_home` names the one that
counts when he does not choose. `Session::tick_homes` forgets a home once its
block is gone. `Session::create` opens the dream when the level or the player
says that he dreams, and makes both say the same.
A chunk that the files hold just as it is is not written again when it goes
(`Session::unload_chunk`, `Session::kept`): it must hold nothing but blocks,
have neither the mark nor the number of a change, and no save may be under
way. So a change of dimension writes only what has changed or has something
in it. A save that is under way is finished before the first chunk leaves.
From R720 every trip waits for that, and for whatever else would make the
tick of the change long: `session/leaving.rs` holds him, sheltered, until
`Session::may_leave_for` says yes, and the frames go on. That tick takes all
land out at once (`unload_land`), gives it to the save thread with the level
and the player of that moment (`write_behind`, `WorldSave::write_parting`),
and has a thread take apart what nobody needs (`sweep`). Without a chunk
budget nothing waits, and all is done in the step that asks for it.
`session/sleep.rs` also darkens the picture for one who lies in a bed and
knows the dream, holds him in the bed after a trip, and lets him sleep on in
the dream. Whoever wants a trip writes `Session::dream_trip` and covers the
picture (`begin_dream`, `wake_at`). `session/dreaming.rs` begins it one tick
later (`tick_dream_trip`): his hands are emptied and the disk is asked. When
it has taken the world, some ticks later (R704), the rest comes in one tick
and in one order: the ship, now with level and player, the change of
dimension, the colour. A disk that refuses keeps him where he is.
`Landing::Dream` lays
him into the bed of the house, and `Landing::Wake` wakes him at home, in the
morning. From the trip home on until his eyes are open no harm reaches him,
he picks up nothing, and no creature notices him (`Player::sheltered`), since
the land round his bed is alive before he sees it. A place that is gone leads
on to the next home, and at last to the spawn. The bath of the dream is
quicker from the second one on, and rests after it was refused
(`rest_bath`). `Screen::Loading` has the colour of the sleep in `over`, says
nothing then, and is over once the renderer has built the 12 chunks round
the player (`Game::set_near_built`).
The time of a tick with a change of dimension is left out of the clock of the
game, so no trip is followed by a line about lag.
From R619 the land of the dream. `LandMaps` (`land_maps.rs`) reads the land
round each point where the player can wake out of the saved chunks, on one
thread that begins once the land that he left is written (R704) and ends with
the dream, and `session/lands.rs` starts it, takes in what is finished once a
tick, and answers
`Session::land_map` and `Session::point_state`. What cannot be read is cloud
and is told by nobody: the loader sets it aside when he goes there.
`read_land` reads one such map at once, for a picture without a game.
From R620 the screen of the bath in the dream (docs/aether_design.md, 11).
`tick_bath` begins the choice in the full white (`session/choosing.rs`), and
`Game::sync_wake` shows `Screen::Wake` while `Session::is_choosing` says so,
once no other screen is open, and in its full white until the trip home
begins. The player is held while he chooses, or the pool would carry him off.
`WakeCard` has the words of a place, `WakeView` what is picked and all that
moves, each a function of the seconds of the frame that ends within 1.7 of
them, and `WakeField` the places of the cards in three sizes (`CardSize`),
for the frame (`screen_layout/wake.rs`) and for the clicks (`wake_input.rs`)
alike. The islands are `UiPrim::Island`, the buttons `UiPrim::SoftButton`,
and the white is a `Fill` over the whole canvas, last of all. The window
draws the sky under it (`Game::dream_sky`). All words and figures are APPROX.
From R632 the wing gates. `Session::tick_gates` (`session/gates.rs`) moves
every gate in range before anybody else moves: `gates_in_range` lists each
as a `WingGate`, a place, an axis and a `GateMind`, which is what its place
tells it; `WingGate::is_called_by` says whether the player comes, within 4
blocks on foot and from farther off when he flies up to it, the faster the
farther; and `GateMotion` moves the leaves and the light and knows when the
way is free. So a gate elsewhere is one more line in `gates_in_range`. The
nine blocks say what rests: open from the tick in which a body fits to the
one in which the leaves meet, and awake when the light is there. Nothing
else is saved. The two gates of an End ship follow her look, but gates that
were awake stay so for one who is on her bow when she has gone home, since
he has no other way back. The light runs over them from tick 216 of her
awakening and they part at 240. A ship that was written before has iron
doors there until `ship rebuild`, which `session/ship_scene.rs` opens as
before.
From R697 the gates before the challenge rooms of a stronghold
(docs/challenge_gates_design.md, 7). `StrongholdCells::reconcile` sets their
blocks, and `Session::tick_tallies` (`session/tallies.rs`) moves them, right
after it and before anybody moves. `TallyGate` is a gate as the plan has it:
its cells, the rooms on both sides, the way that leads to it, and who is near
enough to call it. `Session::told` asks the rules in the order of `TallyTold`,
and the first one that holds decides: a fight bars the gate, a body in it
keeps it open, then a win, a loss, a call. `TallyMotion` gets that with a few
facts more as `TallyNews`, moves the leaves, the bar and the light, knows when
a body may pass, and returns what is heard, whose tables are in
`tally_voice.rs`. It runs without a world, and most tests are there. A fight
shuts the 24 cells itself, in the tick in which it starts, and only notes its
end (`TallyWatch::note_end`); the gates open by their own ticks. The cells are
all that is saved. `Session::tally_sights` lists the gates that a frame draws:
those of his level, and the one he sees through the door behind his hall.
From R627 the tower of a stronghold reaches the top of the world. In land that
was saved before, `session/old_towers.rs` raises the old one: a chunk that
comes from the save with a part of it goes on a list (`note_old_tower`), and
one chunk of the list is raised in a tick (`raise_old_towers`), once its
neighbours are in the world and the player does not stand where a wall comes.
The cells of the chunk say whether it was raised, so no save has a mark for
it. The no-spawn zones, `Session::stronghold_place` and the beds that renew
the kits count the whole tower.

From R665 the World tab of Create New World has the world type, Normal or
Superflat, and in a superflat world its preset. `CreateWorldOptions` hands it
to the level, which keeps it (`LevelData::world_type`), and every generator
of a session is made with it. A flat world has no stronghold, so whatever
asks for the nearest site asks `Generator::has_strongholds` first: the
commands refuse, a thrown eye comes down where it was thrown, and a ritual
ends at once with its eyes kept.

From R640 the ground of the story of the dragon (docs/dragon_design.md, 14.7).
Where it stands lies in the level (`LevelData::dragon`). What it does lies in
modules of `session/`, each of which belongs to one unit and holds neutral
hooks until that unit fills it: `story`, `stones` and `skyfall` (the way to
the stage, its stones, the fall), `town` (the harbour), `dragon` (the fight),
`posing` (her body), `bars` and `trial` (the light), and `score` (sounds,
music and light in time). Each has a state of its own in `Session`, runtime
only. `Session::tick_with_input_time` calls them in the order of a tick,
`sight.rs` asks them for the picture (`Session::end_sight`), and
`dragon_cmd.rs` gives each sub-command of `dragon` to its module. `DragonOp`
has one member for each form of that command, and `DragonOp::FORMS` the words
that the chat completes. An End chunk that was saved with 16 sections grows to
20 in `Session::adopt`. No chunk of the yard is saved (`is_in_yard`). The
zones without hostile creatures end at layer 143, and what `guard_ships` hands
to the entity store may be more than what it empties (`Fleet::no_spawn`).
From R647 the score of that story (docs/dragon_design.md, 10). No other part
of it plays a sound or draws a light: `session/score.rs` reads the record,
the news of the fight, the crystals that rang and the ticks to the landing,
and does the rest. The tables are data, one row a line (`score_rows.rs`: a
tick and a `ScoreAct` at a `ScoreSpot`), one table for each `ScoreClock`, and
`ScoreClocks` says which rows are due, so that none is played twice and a
load goes on with the next one. What follows from the record alone is in no
row: `score_music.rs`, `score_mood.rs`, `score_glow.rs`; what begins at a
tick and goes by its age is in `ScoreLights`, which lets no two flashes begin
within 20 ticks. `dragon score` runs a table on a record of its own
(`ScoreTrial`).

From R641 `dragon pose <name>` shows her without a fight (`posing.rs`): the
poses of her flight 20 blocks before him, and `lie`, `cry` and `smile` before
his eyes, where he looked when he typed it. One who flies sees the cry as it
is in the air, 20 blocks before him.

From R642 the town at the harbour. `session/town.rs` writes it into land that
was saved before it existed, one chunk a tick and lot by lot; the pure half,
which looks through a lot and through the ground under it, is `town_lot.rs`.
It finds the places of the two gates, lights the lamps when the dragon is
gone, gives the log its last page, and hands over the gift. All of it is asked
of the record and of the blocks, so nothing hangs on a moment. The gates stand
before the lots do, so `town_lot::stands` does not count them. The harbour has
a ship of its own at the south quay; ships that come in to the east wait in
the air
(`NearShip::waits_for_the_quay`), and one that lies there in an older level
hides her until that voyage ends (`NearShip::takes_the_quay`).

R644 fills `story`: how the story opens and is left, its clocks and what they
bring, the gates, the waking on the stage, and what waits for the cloth at the
harbour. `crystals` watches the glasses and has the crystals ring, fall and
blow up, and `story_cmd` leads by command to every moment. Ten seconds after a
glass broke `surge` lets the wave of the crystal out of the well (R702): it
looks for a way off the crown by flying each in thought, and `thrown.rs` gives
him the velocity of every step until he has come down. The harm of the blast
runs outward with its ring (`run_blasts`, R703). `stone_agree.rs`
is the pure function `agree`, which brings one chunk of the End into agreement
with the record: it raises, strikes and razes, asked again it does nothing,
and what is not of the plan stays where it was there before the stage. Every
chunk passes it as it comes into the world (`agree_loaded`, `agree_new`), and
`settle_land` right after it fills the new containers and drops what lay in
those that went. `Session::stand_at` is the one way in which the story sets
him down. `stage_fixture.rs` holds the helpers of the tests.

The stones of land that is loaded are the work of `stones`. In every tick it
compares the look that the record gives each tower with the one that its
stones have (`tower_fall.rs`), so it does not matter whether a blast, a blow,
900 quiet ticks or a command has brought the tower down. The top is copied
into the yard, drawn there with a drift, and the true one goes when the copy
lets go. What stands below follows, 500 stones a tick. The island goes behind
a ring, for 4 ms a tick, and then its shade. `settle_stones` does all that is
left at once, before the last save and when he leaves the End. `story_rects`
says what land is kept for it. `session/skyfall.rs` leads his fall to the
cloth and holds the net under the edge of the stage; `skyfall.rs` is its
arithmetic. The net is for one whose last floor was the stage, the fall for
one who was over it when she blew up. From the last hit to the landing nothing
hurts him near the stage and on his way down from it; one who has flown off
and stands elsewhere is hurt as everybody is. The fluids of land from which
stones went are looked at once more (`look_at_fluids_anew`).

From R646 `session/bars.rs` works out the bars of the dragon and of a crystal
in each tick from the record of the story alone, and shows none where
`near_stage` says no. `session/trial.rs` has `dragon bar`, `dragon mood` and
`dragon burst`: a bar of a trial is that of a record that nobody plays, so it
goes the same way as a true one. A mood is taken away by the same command
once more.

From R645 the fight with the dragon in the session (`session/dragon.rs`).
`tick_dragon` gives the record, the player (`Foe`), the arrows of the tick and
two questions about the blocks to `DragonFight` of haiku_mobs, and does what
its events say: harm, throws, blows at a ruin, arrows in her heart, the ground
that a fireball breaks (`Session::break_up`). `stage_throw.rs` turns a throw
that would end near the edge or a gate. `before_his_eyes.rs` finds the place
where she lies down before the player, and says when the clock of the smile
may go on. Both are pure. `resume_fight` puts her where the record has her,
after a load, a return and every command. Tests stand on open ground of the
stage with 25 chunks (`session/fight_fixture.rs`).

From R693 one who comes into the End without a Super Ender Pearl gets one
(`session/pearl.rs`). `switch_dimension` and a world that opens there set
`pearl_due`, and the tick answers it once he sees where he is. The rest of
what keeps the pearl with him is in haiku_items and haiku_player; here the
Destroy Item slot leaves it, the catalogue does not list it, and `/give`
refuses a second one. From R694 `UiPrim::PearlPlace` stands before the slot
that is made for it, since no pack has that slot in its picture.

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.
