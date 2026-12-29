# haiku_render

Status: plan (wave W5). Contract: `docs/architecture.md` sections 3.9
and 8.

## Purpose

Software rendering into a `u32` framebuffer with a depth buffer:
camera, light map, chunk meshing on worker threads, sky with sun,
moon, stars, clouds, fog, entity box models, HUD, a built-in bitmap
font, GUI painting for haiku_game screens, and PNG screenshots. All
art is procedural.

## Spec sections owned

| Sections | Label | Notes |
|---|---|---|
| 1.8.1 | MUST | Overworld sky |
| 12.5.1 to 12.5.5, 12.5.8, 12.5.9 | MUST | HUD layout |
| 12.8.2, 12.8.3, 12.12 | MUST | font, camera |
| 13.1, 13.2.1 to 13.2.3, 13.4 (v1), 13.6.1 | MUST | own palette (R21) |
| 12.5.7, 12.5.11, 12.8.1, 12.12 smoothing | SHOULD | |
| 13.3, 13.4.4, 13.5 subset, 13.6.2 underwater | SHOULD | |

## Public API outline

`Renderer`, `RenderSettings`, `RenderStats`, `Scene`, `Camera`,
`Framebuffer`, `HudState`, `ChatLineView`, `GuiPainter`,
`ScreenshotError`, `write_png`, `TotemPacks`, `GlintArt`, `BookTexts`,
`WorldShot`, `encode_world_picture`, `decode_world_picture`,
`default_world_picture`.

## The two sizes of a frame

From R706. `FrameSizes` says how many pixels the world has and how many the
GUI. On the GPU the world has those of the window over `render_scale`,
without a limit. The overlay with the HUD and the screens keeps to 2,100,000
(R160), so in a window over Full HD each of its pixels lies over a square of
the world's: `present.wgsl` finds the texel of each by the same whole-number
map from its own size. The painting and the upload cost what they cost in
Full HD.

`Renderer::frame_size` is the size of the world, and `gui_size` that of the
overlay, by which the canvas is laid out and the pointer is placed.

What has a size in pixels goes by `FrameSizes::grain`, the pixels of the
world under one of the GUI, and looks as large as before: the waves of the
portal and of nausea (`ScreenEffects::at_grain`), the lines of the block
outline, the hitboxes and the chunk borders (`FlatBatch::thicken_lines`), and
the stars (`GpuSky::set_star_side`). Whoever adds something of so many pixels
to the world does the same.

The CPU path and `limit_world` (for `--cpu-present`) keep the world to the
pixels of the GUI, since each of its frames goes through the processor.

## The shimmer over enchanted items

From R590. `GuiPainter::item` marks the texels of the icon of a stack that
`ItemStack::shimmers` names, once, when the icon is painted (`GlintMarks`,
held by the overlay). A mark is as strong as its texel covers, since at GUI
scale 1 the texels at the edge of an icon are averages with clear ones.
What is painted later over an icon weakens or removes its marks. The light
that moves is added when the overlay is laid over the frame: by
`Overlay::shimmer_over` on the processor's way, and by `present.wgsl` on the
GPU, value for value the same. So a frame in which only the shimmer moves
paints nothing and uploads nothing but the uniform, and a new paint uploads
the rows of marks that changed. `GlintArt` is the picture as the light it
adds, and `GlintScroll` where it lies at a moment.

In the world the light is added to the colour of the surface in the same
draw, before the fog, so there is no second face over it. What is pushed for
an enchanted item is flagged: `TexturedBatch::shimmer_from` for held,
dropped and floating items, `FlatBatch::shimmer_since` for worn armour,
wings and the shield. The flag is a free bit of a quad or a face, so none is longer for it.
`WorldGlint` adds the light on the processor's way, and `fs_textured` of
`terrain.wgsl` and `skin.wgsl` take the same steps with the pictures of
`GpuGlint`. A shape without a picture (the bar, the cube) does not shimmer.

## A creature that aims with a bow

From R691. `Mob::bow_stage` says whether a creature aims and how far its shot
is. `ArcherPose` then puts the arm with the bow along the line of the shot,
which is the pitch of its body, and the other hand to the string: that arm is
turned about its shoulder, by a stance of its own (`ArcherPose::stance_of`),
since a box of a model knows only a pitch. `mob_held.rs` draws the bow upright
before it (`HELD_BOW`), with the picture of the pack for each stage of the
draw. All angles are fitted to those pictures (APPROX). The models are those
of the player's own bow, and no triangle is added.

From R597 the icons of the status effects: `GuiPainter::effect_icon` draws
an `EffectIcon` in its `EffectLook` (lit, dark in a flash, or ended, which
is red under a white line), with the frame and the picture of the pack
(`gui/sprites/hud/effect_background.png`, `effect_background_ambient.png`
and `mob_effect/<effect>.png`) or with the built-in ones.

## The shield

From R650 the shield is a body of its own and no flat icon
(`shield_model.rs`): a plate and the four bars of its grip, with the texels
of `entity/shield/shield_base_nopattern.png`, or of the built-in picture when
the packs have none or one of another layout (`holds_shield`). It is recorded
as skin faces with the key `SkinKey::Shield`, for the hand in first person
(`EntityModel::push_held_shield`) and for the arm in third person and in the
inventory (`EntityModel::push_arm_shields`). How far it is raised and thrown
back comes from `Player::guard`. In the inventory, on the ground, in frames
and on pedestals it is still the icon that `stand_in.rs` cuts from its front.

From R652 a banner is no part of the land's mesh. The mesh of its section
names its cell, and `banner_draw.rs` draws it as a figure in every frame: a
pole, a bar, and a cloth of four strips that swing one after the other
(`banner_model.rs`). Beyond 48 blocks the cloth is one still box. What is on
the cloth, or on the plate of a shield with arms, is one picture for each
design (`ArmsLooks`, `ArmsSet::compose`). The pictures lie side by side on a
page of the skin sheet (`ArmsPage`, `SkinKey::Arms`). A design is composed
once, when it is first seen, and only its slot goes to the GPU; it stays for
as long as it is seen, and the page has room for 60 before it grows. The
icons of banners and the window of the Loom are painted from the same page
(`gui_painter/banner_art.rs`). Without a pack all pictures are our own
(`own_arms.rs`).
The veil of a cooldown is `GuiPainter::veil`, and `slot_veil` in a window.

## Creatures and items on the GPU

From R648. A skin face and a textured quad are one instance each, and the
vertex shader takes the corner of each of the six vertices from it, in the
`CORNER_ORDER` of `gpu_pipeline.rs`. What the vertices share is written
once.

| Instance | Bytes | Before | Packed by |
|---|---|---|---|
| skin face | 88 | 408 | `face_bytes` in `gpu_skins.rs` |
| textured quad | 108 | 288 | `quad_bytes` in `gpu_textured.rs` |

`TexturedBatch` still holds triangles, and `push_textured` joins the two
halves of a quad where they follow each other. A triangle with no partner
is a quad whose second half is empty. The hand follows the world in the same
buffer, so its draw takes the later instances. `GpuGrowBuffer::fill` keeps
the packed bytes from frame to frame, so a frame allocates none.

## Glass from the inside, and the order of what is blended

From R683 and R684, for the near and the coarse meshes, on both paths.

- A face of a closed see-through block (`MeshBuilder::is_one_sided`: glass,
  panes, ice, the ward, the rest of the translucent layer) has a way in
  `Vertex::looks`, and only an eye on that side of its plane sees it. Water,
  the Nether Portal, leaves and plants have none and keep both sides. In a
  packed vertex the way takes the bits 28 to 30 of the word with the tile
  (`side_code`); bit 31 is the last spare one. `turned_away` in terrain.wgsl
  and `Rasterizer::sees` are the same rule.
- `ClearFaces` knows the cell and the middle of each translucent face, and
  gives the faces from the back to the front for the cell of an eye. It is
  made on the mesh thread (`PackedFaces::of`), or on the CPU path in the
  frame. A layer with all its faces in one plane has none.
- `GpuSections` keeps a `FaceOrder` for each mesh that has them. The list of
  corners lies behind the faces of the mesh in its page, 24 bytes a face, so
  its room comes and goes with the mesh. `write_orders` compares the eye's
  cell for each such section in view and writes the lists that changed, the
  nearest first and `SORTED_FACES` faces a frame. Until a mesh has its first
  list it is drawn by the shared one, in the order of the mesh.

## Glass that joins

From R615. Glass blocks and glass panes of one colour that stand together
show one frame round the whole window and none between them, near and far,
on the GPU and on the processor's way, as both draw the same mesh.

- `GlassPicture` (`glass_picture.rs`) is the one place with the table of the
  47 pictures: which sides of a face still have the frame, and in which
  corners a dot is left. It is asked with eight answers, whether the window
  goes on above, below, left, right and across the four corners, as the
  viewer sees the face.
- The sheet holds 48 tiles for each of the 18 kinds of glass after all
  tiles of blocks and items: the 47 pictures and the edge of the pane, 864
  tiles in all and at most 14 more rows of slots, 448 texels of height. With
  both packs the sheet stays far below the 8,192 texels that a GPU may
  refuse.
  `TextureAtlas::glass` gives the first tile of a block, or None, which is
  all that the mesher asks for a block that is no glass.
- A pack brings the pictures as
  `assets/minecraft/optifine/ctm/glass/<block>/0.png` to `46.png` with
  `<block>.properties` (`matchBlocks=<block>`, `method=ctm`, `tiles=0-46`)
  and, for the pane, `<pane>.properties` (the same with `faces=sides`).
  `glass_files.rs` reads them. Rules that say anything else, a missing
  picture, or a pack above it that has the glass block of its own, leave the
  glass to the made pictures: `joined_pictures` (`glass_art.rs`) measures the
  frame of the picture of a lone block, each side for itself, and lays what is
  inside over it at the open sides. When nine in ten texels of the inside are
  one colour, that colour is laid there, so that a mark in a corner does not
  grow into a blot; a pattern goes on from its rim (APPROX). A picture that
  does not decode stops the load, as any other.
- `mesh_builder/glass.rs` draws both. A window of blocks ends, with a frame,
  where a full opaque block stands before the next face, and goes round an
  inner corner of glass without one (APPROX). A pane is drawn 2 of 16 thick
  in its middle too, so that a wall of panes is flat; a free end shows the
  end of its picture and a strip of the pack's `<pane>_top.png`, or the
  colour of the frame where that file is clear in the strip; edges
  between panes and the ends of arms at the side of a cell are not drawn
  (APPROX). The outline that the player aims at is as it was.
- The outline of the block that the player looks at (`block_outline.rs`,
  R631) has the edges of the shape that the aim meets, and a shape of more
  than one box is drawn as one body.
- Icons, held and dropped blocks show the picture of a lone block.
- The Faithful pack has such pictures for bookshelves and sandstone too.
  They are not used.

## The look of the dream

From R617 (docs/aether_design.md, 4). A dimension whose rules say `dream` has
an evening that stands still. `dream_look.rs` holds all of its values and is
the one place to tune it.

- The sun and the moon go by `dream_clock`, never by the clock of the world,
  and weather is nothing in a dimension without any. `SkyTones` gives both
  ways of drawing the colours of the open sky, those of the Overworld by the
  clock and the rain, and those of the dream. The sky shader is the same.
- The haze has the colour of the sky behind each place and not one for all
  (`Fog::into_sky`, `fog_toward` in the three shaders of the land), or the
  sails of the ship far out would stand pale before a darker sky. Clouds
  behind land that has melted into the sky are drawn as if it were not there
  (`CloudRays::melting`), so nothing hides them that is not seen itself.
- The clouds are those of the Overworld (R587), twice: `CloudSky::dream`
  gives a closed sea with its underside at 192 and at most 20 blocks high, so
  that it ends under the lawn, and heaps at 256, which `CloudRays::raised`
  lifts and moves. Both layers end at one copy of the depth of the land, and
  the one further from the eye is drawn first. The sea has a body with flat
  clouds too, and then there are no heaps. `HAS_HEAPS` is the switch for them.
- `Renderer::draw_dream_sky` draws that evening with the sea alone, turning
  slowly, under the overlay, as `draw_panorama` draws the title sky.
- The bitmap font has the two letters of the name of the place. A font of a
  pack has none for them, and the built-in ones are drawn.
## The wing gate

From R632. The nine blocks of a gate are in no mesh. The middle one is listed
with its section among the mounts, and `push_wing_gate` (`wing_gate.rs`) draws
the whole gate from it into the textured batch: two leaves that slide into the
wall, and a frame that stands out of the wall on both sides. A gate that
`Scene::gates` names is drawn between its last two ticks (`GateSight` of
haiku_core), any other one as its blocks say.

- The picture is in `gate_art.rs` as letters, one for a texel, 48 by 96 for
  the leaf at the right hand; the other leaf is its mirror image. `INKS` gives
  each letter its colour asleep and, where it glows, awake: the place to
  change the colours.
- What glows is in tiles of its own, clear where the metal is, and is drawn
  with full light. It is pushed before the picture and from the same corners:
  of two faces at one depth both ways of drawing keep the first, so nothing
  flickers. Whoever changes the one has to change the other.
- When a gate wakes, the light runs from the heart along the lines
  (`run_of_light`, the shortest way over the picture with the gold as the
  fastest road), a white spark ahead of it, and then up the frame.
- A gate needs one block of plain wall at each side and over it. At the
  coarse levels of detail it is left out, as a door is.
- The outline goes round the whole gate, whichever cell is aimed at.

## The gates before the challenge rooms

From R696 (docs/challenge_gates_design.md; what the session does is R697).
Their twelve blocks are in no mesh and are seen by nobody. The session lists
the gates that a frame shows, `TallySight` of haiku_core, as
`Scene::tallies`, and `push_tally_gates` (`tally_gate.rs`) records each into
the textured batch and the light round its marks into the glow batch. Both
ways of drawing show both batches.

- **The art** is in `art/tally/gate_1.txt` to `gate_5.txt`, letters and inks
  and one block for each part, read by `tally_art.rs`. This is the place to
  change a gate: a colour in the lines after `INKS`, a texel in the rows.
  The first colour of an ink is seen in the light of the place, the other
  three shine by themselves: asleep, awake, and while a fight runs. What
  shines asleep has to shine awake too, and awake the same as in a fight.
  After a change three figures need a look, and tests name them: the
  checksum in `tally_art.rs`, `TALLY_TILES`, and the counts in
  `tally_tiles.rs`.
- **Tiles.** 645 of them are the last of the sheet, at most 11 rows of slots
  or 352 texels of height: a dull one for each piece of a part and one for
  each look in which it shines, and the painted tile (`tally_paint.rs`) with
  the colours of what is no part of the art.
- **Solid.** `TallySolid` gives a part a front, a back and an edge wherever
  its texels end, as `ItemModel` does it for a held item, once for all
  (`tally_models`). A frame moves the faces (`tally_pose`) by the tables of
  haiku_core. A gate far away has no edges (`TallySight::whole`).
- **By numbers** (`tally_numbers.rs`): the chain that catches the door of
  gate 1, the bubbles of gate 4 and the light in the cut of gate 5.
- **What shines** is pushed before the dull picture and from the same
  corners, as in the wing gate. `TallyShine` tells how far a light on its way
  has come: stroke by stroke from the floor up, then outward from the marks.
  Its lit part lies 1/512 of a block before the rest.
- **What is left out**: faces that look away, gates outside of the view, what
  has gone more than 2 texels into the stone or the floor, and the frame on
  the other side of a gate that is shut and has no hole.
- One whole gate is 100 to 700 quads, one without edges 40 to 110. Counted by
  a program that does what the code does, not measured.

## The pictures of the worlds

From R606. `Renderer::keep_world` has the next `draw_world` keep the world as
it is before the hand and the screen effects: on the GPU a copy of the world
target among the passes of that frame (`GpuPicture`), on the processor's way
a copy of the frame. `Renderer::take_world_shot` gives it out as a
`WorldShot` once the GPU has made it, a frame or two later, without a wait
unless one is asked for. `WorldShot::picture` reads it, cuts it to 16 to 9
from the middle and scales it to 256 by 144 by averages; that is the slow
part, and it runs on any thread. No other frame is read back.

`GuiPainter::list_row` draws a row of the list of worlds: a thin line about
it, the picture in a dark frame, scaled to the pixels of the screen by the
same averages, and the lines beside it, cut with dots where they are too
long. A world without a picture has the landscape of `world_landscape.rs`,
which is our own: 64 by 36 texels, one for each canvas unit of its place.

## The islands of the dream

From R619. `Renderer::island` paints the land of a `LandMap` as a small
island that hangs in the air, 129 by 144 texels with holes, one texel to a
block, never smoothed; without a map it is a bank of cloud.
`Renderer::flat_land` paints the same land flat from above, for the choice
of the owner. Both are pictures of their own and touch no frame, and the
caller keeps them. All measures and colours are APPROX.

- `island.rs`: the painter, slice by slice from the south to the north, then
  the earth under the south rim, then the light. Each step has its test, and
  the comment of `r619_no_hole_lies_between_top_and_foot` shows an island as
  text.
- His house stays free of the light. `house_of` in `island.rs` finds it in
  the map: the roof over the point and what is joined to it. The ring leaves
  it out, the beam begins over it, and the dots of a deep point begin south
  of it.
- `map_colours.rs`: the mean colour of each block from above and of its
  side, taken from the texture sheet when a map first shows the block, and
  what plants, water, lava and rock that is cut open look like with it.
- `biome_tint.rs`: the tint of the biomes, which the meshes and the maps
  share.
- To see it over saved land: the ignored test in `app/src/island_shot.rs`,
  whose head has the command.

## The islands of the screen of the bath

From R620 (`docs/aether_design.md`, 11). `GuiPainter::island` draws an
`IslandLook`: a picture of 129 by 144 texels with holes, where it goes, how
much of it is there, and what of the canvas is shown. A texel is a square of
whole pixels of the screen, the largest with which the picture has room in
its place and one pixel at least, and the picture lies in the middle of the
place. At GUI scale 2 that is 4, 3 and 2 pixels on a large, a middle and a
small card. Nothing is smoothed. Every row of texels has its own alpha, so
that an island fades out over the 24 units before an end that cuts it. The
white light behind the picked island is an ellipse on the same squares, which
is gone 6 units beyond the picture. An island where nothing is left is mixed
toward the mist. `GuiPainter::ink` draws the words, dark and without a
shadow, and `GuiPainter::soft_button` the two buttons.

What it costs, counted for flat land (some 11,100 of the 18,576 texels of a
picture are not clear), on 1,920 by 1,080 pixels at GUI scale 2:

| islands | texels painted | pixels | light behind the picked one |
|---|---|---|---|
| 3, large | 33,300 | 533,000 | 255,000 pixels |
| 8, middle | 88,900 | 800,000 | 147,000 |
| 20, small, 18 of them in view | 200,000 | 800,000 | 147,000, and 100,000 for its larger picture |

That is paid while something moves. At rest nothing is painted (R586).

## Making a totem animation pack

The picture that flies at you when a totem saves you comes from the
resource packs (R580). The format is that of the owner's mod Trolling of
Undying, and its README, "Making an animation pack", describes every
field. A pack made for the mod works here as it is, with these points of
this game:

- A pack is a folder. A `.zip` is not read: unpack it first.
- Add the folder to the line `resource_packs=` of `options.txt`, highest
  first, with `;` between two packs. A name without a leading `/` starts
  at the game folder:
  `resource_packs=textures/my_pack;textures/Faithful 32x - 26.3;textures/chill-pack`.
  A pack that holds nothing but totem animations is fine. The packs are
  read once, when the game starts.
- The files:

  ```
  my_pack/
    assets/trollingofundying/
      totem_animations/hello.json             one file per animation
      textures/totem_animations/hello/*.png   its pictures, by name
      sounds/totem_animations/hello.ogg       its sound, if it has one
      sounds.json                             names the sound
  ```

  The namespace `haiku_craft` works in place of `trollingofundying`, and
  its animation is kept when both have one of the same name.
- The least that `hello.json` may hold is
  `{ "frames": "trollingofundying:textures/totem_animations/hello" }`.
- To see it without dying, in a world with commands: `totem play`,
  `totem play hello`, `totem stop`, and `totem info`, which lists what was
  loaded, whose turn is next, and what is wrong and why. The same faults
  go to standard error at the start.
- A picture has at most 2048 texels on a side. The pictures of one
  animation hold at most 33,554,432 texels together (128 MiB) and those
  of all animations 67,108,864 (256 MiB). An animation past that is left
  out.
- A clip is an Ogg Vorbis file; Opus in an `.ogg` does not play. It lasts
  at most 10 minutes, and all clips together at most 20. A clip past that,
  or one that does not decode, is left out, and the other clips of its
  sound still play. The `weight` of a clip in `sounds.json` is at most
  1000.
- Not there yet: `player_face` (the animation plays without the face),
  `sound_source` and `hide_vanilla_particles` (the game has no volume
  sliders and no particles), and the sounds of the game itself by name,
  such as `minecraft:entity.villager.celebrate`, which play nothing.

`TotemPacks::load` reads all of it. `Renderer::set_totem_films` takes the
pictures and `Renderer::draw_totem` lays a pop into the overlay, between
the HUD and the screens, for both ways of drawing.

## Changing the text of a book

The three books of the End ship and of her harbour, that of the dream (R616),
and those of the harbour town and of the towers (R642) are text files in
`books/` (R601): `harbour_light.txt`, `warm_water.txt`, `to_steer_her.txt`,
`the_aether.txt`, `the_log.txt`, `the_log_end.txt`, `the_tally.txt` and
`the_house_rule.txt`. A pack replaces one with a file of the same name in
`assets/haiku_craft/books/`, and needs nothing else. The first line is the
title, of at most 15 characters. Each page follows a line `---`, and has at
most 12 lines of 22 characters. A file that does not fit is left out, and
its reason goes to standard error at the start. `BookTexts::load` reads
them, and the app hands them to `Game::set_book_texts`.

From R618. `Renderer::near_built` says whether the land within some chunks of
the eye has all of its current meshes, with every End ship in view. The
loading screen of a trip into the dream or home from it waits for that alone;
`terrain_progress` cannot say it, since the air of a chunk counts as done.

From R640. `Scene::sight` is what the End shows of the story of the dragon
beside its blocks and entities (`EndSight` of haiku_mobs), in the coordinates
of the land. `draw_world` hands it to `push_sight` (`sight_draw.rs`) after the
entities of the land and inside the same marks, so that it is moved with them
for an eye aboard an End ship. `HudState` has the bars at the top of the
picture, their scale, and the rest of the arm.

From R641 `push_sight` draws the crystals, the figures on the island and the
fireballs into the batch of the world, with a `SightPen`: a `NetPiece` is a
box of a `DragonNet` on a joint, and `DragonNet::cut` gives each side of a
part of it its texels. Of the boxes the sides that look away are left out.
They take the light of the open sky and are darkened
(`FlatBatch::darken_since`); what shines is recorded after that. A crystal
farther than 0.85 of the render distance is drawn nearer to the eye by one
factor. The three pictures (`SkinKey::Crystal`, `Shade`, `Ball`) are always
there: those of the first pack that has them in the layout of
`fight_pictures.rs`, set by `Renderer::set_fight_picture`, or plain ones.

From R649 the dragon is one mesh and no box, and no picture is on her
(docs/dragon_design.md, 23). `DragonMesh` makes it once, 32,632 points and
45,316 triangles in four parts: what is solid, the loose scales, bones and
heart, and the curtains of light. It is made of nets and rods whose crossings
the files `dragon_body_mesh.rs`, `dragon_skull_mesh.rs`,
`dragon_teeth_mesh.rs`, `dragon_wing_mesh.rs`, `dragon_bone_mesh.rs` and
`dragon_heart_mesh.rs` give; only the left half is described, the right one is
its mirror image. A point hangs on a joint with a share to the next one
(`DragonHang`), and beside that one of six numbers shifts it: collar, quills,
lips, ribs, the beat of the heart (`DragonSlot`). `DragonJoints` works out 129
joints from `DragonFrame`: soft curves through neck, trunk and tail and along
each wing, so that nowhere a hinge shows. `DragonLook` is what a frame shows of
her: joints, shifts, night, light and clock.

`GpuDragon` holds the mesh on the card and three pipelines. It is made with
the GPU world, so a fault in its shader stops the game at the start and not in
the fight. A frame writes the uniform `Look`, 8,352 bytes, and no triangle.
`shaders/dragon.wgsl` works out her skin for each pixel: scales that fade where
one is smaller than two pixels, veins, the eye, and in phase two the night in
her, by a noise of whole numbers that is the same on every card. What is solid
is drawn with the land, before the translucent sections. After them bones,
heart and curtains are laid over the picture as light (one minus the light is
what is left of it), the bones tested as if they lay nearer, on the same line
of sight, so that her skin does not hide them and a block does. She is never
darker than `HER_LIGHT`, and never farther away than 0.85 of the render
distance.

Without a GPU `push_dragon` records the same triangles with one colour each.
**The two ways do not show the same picture of her**: without one there are no
scales, veins, stars, bones and curtains, and of phase two only the rim and
the heart in the open breast. APPROX: every figure of her is our own.

From R646 its light is drawn. `glow_shapes.rs` makes beams, round lights,
rings (level or leaning, R703), streaks and motes out of `EndSight`, and
`burst_draw.rs` what bursts, both into a `GlowBatch`: triangles with a light
at each corner that are added to the picture after the translucent sections.
The fog is worked out at the corners,
for two thirds of the way, so a light is seen half as far again as the land.
`GlowBatch::fill` does without a GPU what the third pipeline of `GpuFlat`
does. A round light is drawn nearer from 0.85 of the render distance on, by
the share of what it belongs to (`SIGHT_NEAR`). Where burst follows burst the
stones of the older ones shrink away sooner, so that a frame stays under its
1,200 and none vanishes at once. `EndSight::mood` gives the End its sky, its
light and its fog; a scene without a sight has `EndMood::STILL`, the End as it
always was. The shake is in `Camera::of` and turns no look. `boss_bars.rs`
draws the bars, and the readout of the target moves under them.

## The ground of the evening sky and the weather

From R710 (docs/sky_design.md, 8.2). `SkyMood` says what the hour and the
weather make of a frame, and both ways of drawing start from it. While it is
plain the picture is the one without any of this, and nothing is asked of it.

The twilight is on (R718): `hour_of` in `renderer.rs` gives every frame of the
Overworld under an open sky the evening or the morning of its hour, and a
plain mood by day, at night, in full rain and in all other places. The rain
keeps its old look, and the twilight goes as it comes. DEFER: the showers, the
falling rain, the drops, the lightning and the rainbow (docs/sky_design.md,
8.8). Their modules have an `allow(dead_code)` with the row they wait for.

- `TwilightTones` is the evening or the morning of a moment, `Shower` how deep
  in a shower a cell of the clouds lies and what that makes of its cloud.
  `sky_look.rs`, `shower.rs` and `overhead.rs` have the functions of
  `twilight.wgsl`, `shower.wgsl` and `overhead.wgsl` under the same names.
- Every figure of the look is in `sky_constants.rs` and nowhere else.
  `sky_shader` writes all of them and the shared texts before a shader. WGSL
  looks up every name, also in functions that nobody calls, so a shader that
  takes a text has to have all that the text names.
- `GpuMood` has the uniforms of both, 336 and 176 bytes, and `GpuCloudTable`
  the tables of the map. Group 0 of every world shader is: frame, twilight,
  shower, cells of the map.
- `CloudStore` makes the map of a world on a thread of its own.
  `Renderer::begin_sky` begins it, and `terrain_built` and `near_built` are
  false until it is there. In a frame before that there are no clouds.
- `LightPair` has the lights of a frame, `LandLook` what a texel of the land
  goes through without a GPU.

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.
