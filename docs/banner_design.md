# Banners: patterns, the Loom, cloth that moves, shields with arms (R652)

The owner, 27 December 2026: "Where are we on banners?" and, to the proposal of patterns, Loom, copies, swaying cloth and
banners on shields in one job after the shield (R650): "Yes pls :)". Sources: cleanroom-game-description.md 6.10.1
(L2737), L1710, L2366, L2373, L2374, L2393, L2542, L2780, L2806, L2863, L2864, L3169, L5529, L6289. What they leave open is
ours and marked APPROX.

**Before**: 16 plain banners, standing and on a wall (R375), recipe, trades. They are drawn into the land as a stiff
board. The Loom is a block that does nothing.

## 1. The data

- `BannerPattern`: the 42 of the document in its order, each with its display name, the file name of its picture, and the
  pattern item that it needs, if any (10 of them). `BannerLayer { pattern, dye }`. A list holds 6 at most.
- `ItemStack` carries the list for banners and shields, and for a shield the colour of its field as well. A stack without
  layers is saved byte for byte as before. New bytes are appended by a tag of their own; an older build refuses them.
  Two stacks merge only when all of it is the same.
- `BlockEntity::Banner` exists only for a placed banner that has layers. Breaking, picking, a piston and water give the item
  with its layers back.
- Tooltip: a line for each layer, colour and name ("Red Chevron"), in the grey of the other lines. A shield is called by
  its colour ("Red Shield").

## 2. The pattern items

Ten items, one to a stack, rarity as in the document, pictures `item/*_banner_pattern.png`. The Loom does not use them up.
Paper and one thing make them (APPROX, own): Flower Charge any small flower; Creeper Charge gunpowder; Skull Charge a bone
block; Thing an Eye of Ender; Field Masoned a brick block; Bordure Indented vines; Guster a Wind Charge; Flow a Prismarine
Crystal; Snout a gold ingot; Globe a compass. Where the documents name a chest or a trade for one, that is added too, if the
chest or the trade is in the game.

## 3. The Loom

- Slots for banner, dye and pattern item, a grid of 4 by 4 previews with a scroll bar, the preview of the result, a slot
  for the result; the pack's picture `gui/container/loom.png` and its sprites. What lies in it comes back when it closes.
- With a banner and a dye it offers the 32 patterns that need no item, with a pattern item in its slot only that one.
- One banner, one dye, one layer more (APPROX). With 6 layers it offers nothing, and says why.
- A click on a preview plays `ui.loom.select_pattern`, taking the result `ui.loom.take_result`. Shift and click on the
  result makes as many as banner and dye allow.
- A shield is not decorated here but with a finished banner (5).

## 4. How a banner is seen

- One picture for a design: the field in its colour and each layer in its dye laid over it by its alpha (some patterns fade
  out, so layers cannot be drawn one over the other with a hard edge). Made once for each design in sight and kept.
- **The cloth moves.** It hangs from its bar and swings a little, never the whole board at once: three or four strips, each
  a little later than the one above, by the game time and by its place, so that two beside each other do not swing alike
  (APPROX: 4 degrees at the lower edge, a swing of 5 seconds; twice as much in rain and storm; still in the Nether and
  in a room without sky APPROX a quarter). Farther than 48 blocks it hangs still.
- It is a figure like those of the pedestals and no longer part of the land's mesh, so its light, fog and range follow
  theirs. Its outline and hitbox stay.
- In the hand, in the inventory, dropped and in the menus it shows its pattern too.

## 5. The shield

- In the crafting grid a shield and a banner make a shield with the field and the layers of the banner; the banner is used
  up. A shield that has arms takes no second banner. Pictures: `entity/shield/<pattern>.png`, laid out as the plate of R650.
- Wear, enchantments, name and the mark of a kit stay.

## 6. The rest

- A banner with layers and a plain one of the same colour in the grid give two of the first: a copy, and the first stays.
- A banner with layers used on a cauldron with water loses its last layer and the cauldron a third of its water (APPROX),
  if cauldrons hold water in the game.
- Creative: the ten items, and the plain banners as today.

## 7. After that, with the owner

Arms of the game's own: one design for the stronghold, one for the End ship, one for the harbour, drawn and shown to the
owner before they hang anywhere.
