//! ScreenLayout: builds the UiFrame of each screen (12.1.1 to 12.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Content, CookingStation, Dose, EffectCategory, Enchantment, PotionEffect,
  PotionForm,
};
use haiku_core::{text_width, Rgb, GLYPH_ADVANCE, TICKS_PER_SECOND};
use haiku_items::{
  level_name, BlockEntities, BlockEntity, BookText, BrewingStand, Furnace,
  ItemStack, Menu, MenuKind, PlayerInventory, SlotRef, TradeList,
  TradeVisit, WingLoom, BREW_TICKS, FRUIT_PER_PAIR, FUEL_USES_PER_POWDER,
  LOOM_TICKS, SIGN_LINES, SIGN_LINE_UNITS,
};
use haiku_player::{GameMode, MainHand};
use haiku_world::Difficulty;

use crate::action::Action;
use crate::chat_place::ChatPlace;
use crate::chat_row::ChatRow;
use crate::create_world_options::CreateWorldOptions;
use crate::creative_list::{CreativeList, CREATIVE_COLUMNS, CREATIVE_ROWS};
use crate::debug_option::DebugOption;
use crate::debug_options::DebugOptions;
use crate::key::Key;
use crate::key_bindings::KeyBindings;
use crate::settings::{
  fov_effects_fraction, Settings, MAX_FOV, MAX_FRAMERATE,
  MAX_RENDER_DISTANCE, MAX_SIMULATION_DISTANCE, MIN_FOV, MIN_FRAMERATE,
  MIN_RENDER_DISTANCE, MIN_SIMULATION_DISTANCE, SENSITIVITY_PERCENT,
};
use crate::text_edit::TextEdit;
use crate::ui_frame::UiFrame;
use crate::ui_prim::UiPrim;
use crate::ui_rect::UiRect;

mod cooling;
mod effect_list;
mod sounds;
mod wake;
mod weave;

pub(crate) use cooling::veil_cooling;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The narrowest canvas, in canvas units (L5409).
const MIN_CANVAS_W: i32 = 320;

/// The shortest canvas, in canvas units (L5409).
const MIN_CANVAS_H: i32 = 240;

/// The colour of the splash line, yellow (L5435).
const SPLASH: Rgb = Rgb::from_hex(0xFFFF00);

/// The colour toward which the line on the cover of a sleep goes, so that it
/// is a little darker than a white cover and a little lighter than a black
/// one (APPROX, R618).
const COVER_LINE_TONE: Rgb = Rgb::from_hex(0x808080);

/// How far that line goes toward `COVER_LINE_TONE` (APPROX, R618).
const COVER_LINE_SHARE: f32 = 0.2;

/// The alpha bits of a colour that lets nothing through.
const OPAQUE: u32 = 0xFF00_0000;

/// The colour of a key that another action also uses, red (L5804).
const CONFLICT: Rgb = Rgb::from_hex(0xFF5555);

/// The colour of the body text (R113).
const TEXT: Rgb = Rgb::from_hex(0xFFFFFF);

/// The colour of secondary text (R113).
const MUTED: Rgb = Rgb::from_hex(0xAAAAAA);

/// The colour of a curse in a tooltip: Red of the table of 12.8.1 (L5713;
/// R590).
const CURSE: Rgb = Rgb::from_hex(0xFF5555);

/// Why the Game Mode button of World Options is disabled. Own text: the
/// document names the reason and not the words (L5475, R572).
const NO_MODE_REASON: &str = "No permission: commands are off";

/// The loading overlay, opaque black (R113).
const LOADING_ARGB: u32 = 0xFF00_0000;

/// The width of the loading bar in canvas units. Own value, R143.
const BAR_W: i32 = 200;

/// The height of the loading bar in canvas units. Own value, R143.
const BAR_H: i32 = 6;

/// The gap between the status line and the loading bar. Own value, R143.
const BAR_GAP: i32 = 6;

/// The empty part of the loading bar. Own colour, R143.
const BAR_TRACK_ARGB: u32 = 0xFF40_4040;

/// The meshed part of the loading bar. Own colour, R143.
const BAR_FILL_ARGB: u32 = 0xFF5A_B04A;

/// The tint over the death screen, a dark red (R113).
const DEATH_ARGB: u32 = 0x9040_0000;

/// The backing of the chat and its suggestions, black at half opacity
/// (L5808).
const CHAT_BACKGROUND_ARGB: u32 = 0x8000_0000;

/// The highlight of one chat suggestion (R113).
const HIGHLIGHT_ARGB: u32 = 0x80FF_FFFF;

/// The width of a standard button (R113).
const BUTTON_W: i32 = 200;

/// The width of a button in a row of two (R113).
const WIDE_W: i32 = 150;

/// The width of a button in a row of three (R113).
const NARROW_W: i32 = 90;

/// The height of a button (R113).
const BUTTON_H: i32 = 20;

/// The gap between two buttons (R113).
const BUTTON_GAP: i32 = 4;

/// The pitch of stacked buttons (R113).
const BUTTON_STEP: i32 = BUTTON_H + BUTTON_GAP;

/// The space between the edge of the Debug window and its rows (R545).
const DEBUG_PAD: i32 = 8;

/// The height of the heading of the Debug window, in canvas units.
const DEBUG_HEADING_H: i32 = 16;

/// The highest the Debug window may start, so that the target readout
/// at the top centre (up to six lines of 9 units) stays in view above
/// it (R545).
const DEBUG_TOP: i32 = 64;

/// The pitch of a line of text (R113).
const LINE_H: i32 = 12;

/// The width of a search box, and the least width of the list of worlds
/// (own tunable, R113).
const LIST_W: i32 = 300;

/// The greatest width of the list of worlds, on a canvas that has room for
/// it (APPROX, R606).
const LIST_MAX_W: i32 = 400;

/// The least room beside the list of worlds (APPROX, R606).
const LIST_SIDE: i32 = 10;

/// The height of one world row: its picture and the two lines about it
/// (R113, R606).
const ROW_H: i32 = PICTURE_H + 2 * PICTURE_INSET;

/// The gap between two world rows (APPROX, R606).
const ROW_GAP: i32 = 3;

/// The pitch of the world rows (R606).
const ROW_STEP: i32 = ROW_H + ROW_GAP;

/// The width of the picture of a world in its row, 16 to 9 with the height
/// (APPROX, R606).
const PICTURE_W: i32 = 64;

/// The height of the picture of a world in its row (APPROX, R606).
const PICTURE_H: i32 = 36;

/// The space between the edge of a world row and its picture, for the line
/// about the row and the dark frame of the picture (R606).
const PICTURE_INSET: i32 = 2;

/// By how much the ground behind the list of worlds reaches past the rows
/// at the sides (APPROX, R606).
const LIST_GROUND_SIDE: i32 = 4;

/// By how much the ground reaches past the rows above and below (APPROX,
/// R606).
const LIST_GROUND_END: i32 = 3;

/// The ground behind the list of worlds, black at half opacity (the owner,
/// 27 December 2026, R606).
const LIST_GROUND_ARGB: u32 = 0x8000_0000;

/// The top of the world details on the Edit World screen, under its
/// buttons (R550). Own value.
const DETAILS_TOP: i32 = 126;

/// The top of the world list (R113). The ground behind it begins between
/// the search box and the first row, and three rows fit the smallest canvas
/// (R606).
const LIST_TOP: i32 = 50;

/// The room kept under the world list for its buttons (R113).
const LIST_RESERVE: i32 = 64;

/// The top of the key bind rows (R113).
const KEYS_TOP: i32 = 112;

/// The room kept under the key bind rows for the footer (R113).
const KEYS_RESERVE: i32 = 40;

/// The top of the first option row (R113).
const OPTIONS_TOP: i32 = 28;

/// The top of the buttons under a logo (R113).
const TITLE_TOP: i32 = 96;

/// The top of a heading line (R113).
const HEADING_Y: i32 = 8;

/// The height of the logo, drawn at twice the glyph size (R113).
const LOGO_Y: i32 = 30;

/// The glyph scale of the logo and the death title (R113).
const LARGE_SCALE: u32 = 2;

/// The top of the splash line (R113).
const SPLASH_Y: i32 = 60;

/// The width of a dialog (R113).
const DIALOG_W: i32 = 240;

/// The padding inside a dialog (R113).
const DIALOG_PAD: i32 = 8;

/// The gap between a dialog's text and its buttons (R113).
const DIALOG_GAP: i32 = 12;

/// The width of a Create World tab (R113).
const TAB_W: i32 = 100;

/// The top of the Create World tabs (R113).
const TAB_Y: i32 = 24;

/// The tabs of Create World, in order (L5452, L5453).
const CREATE_TABS: [&str; 2] = ["Game", "World"];

/// The top of the search box of the world list (R113).
const SEARCH_Y: i32 = 24;

/// The gap from the bottom of the canvas to a footer row (R113).
const FOOTER_Y: i32 = 28;

/// The ticks a death screen waits before its buttons work. The spec
/// says only "a short delay" (L5479), so this is our own value (R114).
const DEATH_DELAY_TICKS: u32 = 20;

/// The height of the chat input (R113).
pub(crate) const CHAT_INPUT_H: i32 = 12;

/// The height of one suggestion (R113).
const SUGGESTION_H: i32 = 10;

/// The pitch of container slots, one slot and its border (R113).
const SLOT_PITCH: i32 = 18;

/// The side of an item drawn in a slot (R113).
const ITEM_SIZE: i32 = 16;

/// The width of a container window (R113).
const WINDOW_W: i32 = 176;

/// The top of the first row of container slots (R113).
const GRID_TOP: i32 = 18;

/// The left edge of the first column of container slots (R113).
const LEFT: i32 = 8;

/// The top of the main inventory when no chest is shown (R113).
const MAIN_TOP: i32 = 84;

/// The gap between a chest's rows and the main inventory (R113).
const CHEST_GAP: i32 = 12;

/// The gap from the main inventory to the hotbar (R113).
const HOTBAR_GAP: i32 = 58;

/// The space from the hotbar to the bottom of a window (R113).
const WINDOW_BOTTOM: i32 = 25;

/// The rows of one chest (L5521).
const CHEST_ROWS: u8 = 3;

/// Side of the 3 by 3 grid of a Dispenser, Dropper, or Crafter (L5522,
/// L5523; R307).
const GRID_BLOCK_SIDE: usize = 3;

/// The left edge of that grid in its window, centred as the vanilla screen
/// has it (APPROX, R307: the spec gives no position for it).
const BLOCK_GRID_X: i32 = 62;

/// The left edge of a Hopper's row of five slots in its window, centred
/// as the vanilla screen has it (APPROX, R308: the spec gives no position
/// for it, only the row of five, L5522).
const HOPPER_X: i32 = 44;

/// The slots in one row of a container, nine across (L5516).
const ROW_SLOTS: usize = 9;

/// The place of the Stonecutter input slot in its window (R113).
const STONECUT_INPUT_X: i32 = 20;

/// The place of the Stonecutter input slot in its window (R113).
const STONECUT_INPUT_Y: i32 = 33;

/// The place of the Stonecutter output slot in its window (R113).
const STONECUT_OUTPUT_X: i32 = 143;

/// The place of the Stonecutter output slot in its window (R113).
const STONECUT_OUTPUT_Y: i32 = 33;

/// The left edge of the recipe button grid of the Stonecutter (L5531).
const STONECUT_GRID_X: i32 = 52;

/// The recipe buttons in one row of the Stonecutter grid (R113).
const STONECUT_COLUMNS: usize = 4;

/// The rows of recipe buttons a Stonecutter window holds (R113). The
/// largest option list, Deepslate with 17 options (L2882), needs 5.
const STONECUT_ROWS: usize = 5;

/// The gap from the recipe grid to the main inventory (R113).
const STONECUT_GAP: i32 = 12;

/// The enchant offer buttons of the Enchanting Table, one per offer
/// (L5525, 7.9.2).
const ENCHANT_OFFERS: usize = 3;

/// The width of an enchant offer button: the window less a side gutter
/// on each side (APPROX: the spec gives no size; own layout, R334).
const ENCHANT_BUTTON_W: i32 = WINDOW_W - 2 * LEFT;

/// The height of an enchant offer button, for three text lines (APPROX:
/// own layout, R334).
const ENCHANT_BUTTON_H: i32 = 30;

/// The distance from the top of one enchant offer button to the next
/// (APPROX: own layout, R334).
const ENCHANT_BUTTON_PITCH: i32 = 32;

/// The distance from the top of an offer button to its first text line
/// (APPROX: own layout, R334).
const ENCHANT_TEXT_TOP: i32 = 3;

/// The distance between the text lines of an offer button (APPROX: own
/// layout, R334).
const ENCHANT_TEXT_PITCH: i32 = 9;

/// The inset of the text from the left edge of an offer button (APPROX:
/// own layout, R334).
const ENCHANT_INSET: i32 = 4;

/// The gap between the Enchanting Table's buttons, slots, and inventory
/// (APPROX: own layout, R334).
const ENCHANT_GAP: i32 = 6;

/// Columns of the offer buttons of a Trading window. APPROX: the spec's
/// list of seven rows with a scroll bar (L5539) is not built, so the
/// offers form a grid of two columns, which shows all ten a villager can
/// hold (R431).
const TRADE_COLUMNS: usize = 2;

/// Rows of the offer grid: five rows of two make the ten offers of a
/// villager (L3127).
const TRADE_ROWS: usize = 5;

/// Gap between the two columns of offer buttons.
const TRADE_GAP: i32 = 4;

/// Width of one offer button: two across the window's inner width.
const TRADE_BUTTON_W: i32 = (WINDOW_W - 2 * LEFT - TRADE_GAP) / 2;

/// Height of one offer button, a slot tall.
const TRADE_BUTTON_H: i32 = SLOT_PITCH;

/// Distance from the top of one offer button to the next row's.
const TRADE_PITCH: i32 = 19;

/// Distance between two payment icons of one offer.
const TRADE_PAY_STEP: i32 = 18;

/// Left edge of the sign board, which holds the 90 unit line with a
/// margin of 8 on each side (L5639; R424).
const SIGN_BOARD_W: i32 = SIGN_LINE_UNITS + 2 * SIGN_TEXT_LEFT;

/// Top edge of the sign board, under the heading (APPROX, R424).
const SIGN_BOARD_Y: i32 = 40;

/// Height of the sign board: four lines of 10 units and a margin of 8
/// above and below (L5639; R424).
const SIGN_BOARD_H: i32 =
  SIGN_LINE_H * SIGN_LINES as i32 + 2 * SIGN_TEXT_TOP;

/// Height of one sign line (L5639).
const SIGN_LINE_H: i32 = 10;

/// Offset of the first sign line from the top of the board (R424).
const SIGN_TEXT_TOP: i32 = 8;

/// Offset of the sign lines from the left of the board (R424).
const SIGN_TEXT_LEFT: i32 = 8;

/// Top edge of the Done button under the sign board (APPROX, R424).
const SIGN_DONE_Y: i32 = SIGN_BOARD_Y + SIGN_BOARD_H + 12;

/// Fill of the sign board: a plain wood colour, since the sign's real
/// texture is not drawn on this screen (R424).
const SIGN_BOARD_ARGB: u32 = 0xFF9C_7442;

/// Colour of the sign text, black as on a sign (APPROX, R424).
const SIGN_TEXT: Rgb = Rgb::from_hex(0x0000_0000);

/// Times per second the caret changes state: on for one step, off for
/// the next, so it flashes once a second (APPROX, R424).
const CARET_STEPS_PER_SECOND: f32 = 2.0;

/// The top of the player's rows in a Trading window, under the offer grid.
const TRADE_MAIN_TOP: i32 =
  GRID_TOP + TRADE_PITCH * TRADE_ROWS as i32 + CHEST_GAP;

/// The place of the Enchanting Table's item slot in its window, under the
/// offer buttons (APPROX: own layout, R334). The Lapis slot sits one slot
/// pitch to its right.
const ENCHANT_SLOT_Y: i32 =
  GRID_TOP + 2 * ENCHANT_BUTTON_PITCH + ENCHANT_BUTTON_H + ENCHANT_GAP;

/// The top of the main inventory rows in the Enchanting Table window,
/// under its slots (APPROX: own layout, R334).
const ENCHANT_MAIN_TOP: i32 = ENCHANT_SLOT_Y + SLOT_PITCH + ENCHANT_GAP;

/// The row of the Anvil's slots: the left and right inputs, then the
/// result (APPROX: own layout, the spec gives no slot positions; R401).
const ANVIL_SLOT_Y: i32 = 33;

/// The Anvil's left input (APPROX, R401).
const ANVIL_LEFT_X: i32 = 26;

/// The Anvil's right input, two slots past the left (APPROX, R401).
const ANVIL_RIGHT_X: i32 = ANVIL_LEFT_X + 2 * SLOT_PITCH;

/// The Anvil's result, past its inputs (APPROX, R401).
const ANVIL_RESULT_X: i32 = 124;

/// The row of the Smithing Table's slots (APPROX: own layout, the spec
/// gives no slot positions; R401).
const SMITH_SLOT_Y: i32 = 48;

/// The Smithing Table's template slot (APPROX, R401).
const SMITH_TEMPLATE_X: i32 = LEFT;

/// The Smithing Table's base slot (APPROX, R401).
const SMITH_BASE_X: i32 = LEFT + SLOT_PITCH;

/// The Smithing Table's addition slot (APPROX, R401).
const SMITH_ADDITION_X: i32 = LEFT + 2 * SLOT_PITCH;

/// The Smithing Table's result slot (APPROX, R401).
const SMITH_RESULT_X: i32 = 98;

/// The Grindstone's top and bottom inputs, and its result (APPROX: own
/// layout, the spec gives no slot positions; R403).
const GRIND_INPUT_X: i32 = 49;
const GRIND_TOP_Y: i32 = 19;
const GRIND_BOTTOM_Y: i32 = 40;
const GRIND_RESULT_X: i32 = 129;
const GRIND_RESULT_Y: i32 = 34;

/// The Cartography Table's map and other inputs, and its result (APPROX:
/// own layout, the spec gives no slot positions; R403).
const CART_MAP_X: i32 = 15;
const CART_MAP_Y: i32 = 15;
const CART_OTHER_Y: i32 = 52;
const CART_RESULT_X: i32 = 145;
const CART_RESULT_Y: i32 = 33;

/// The top of the armor column in the inventory (R113).
const ARMOR_TOP: i32 = 8;

/// The place of the off-hand slot in the inventory window (R113).
const OFFHAND_X: i32 = 77;

/// The place of the off-hand slot in the inventory window (R113).
const OFFHAND_Y: i32 = 62;

/// The place of the slot of the Super Ender Pearl in the inventory window:
/// right of the off-hand slot, in its row (the owner: "next to the off hand
/// slot"; R694).
const PEARL_X: i32 = OFFHAND_X + SLOT_PITCH;

/// The left edge of the player model in the inventory window (own
/// tunable, R113).
const PREVIEW_X: i32 = 26;

/// The top edge of the player model in the inventory window (own
/// tunable, R113).
const PREVIEW_Y: i32 = 8;

/// The width of the player model (R113).
const PREVIEW_W: i32 = 50;

/// The height of the player model (R113).
const PREVIEW_H: i32 = 70;

/// The distance of a tooltip from the cursor (R113).
const TOOLTIP_OFFSET: i32 = 8;

/// The left edge of a key name in a key bind row (R113).
const KEY_COLUMN_X: i32 = 130;

/// The furnace arrow place in its window (R113).
const ARROW_X: i32 = 79;

/// The furnace arrow place in its window (R113).
const ARROW_Y: i32 = 34;

/// The furnace flame place in its window (R113).
const FLAME_X: i32 = 56;

/// The furnace flame place in its window (R113).
const FLAME_Y: i32 = 36;

/// The brewing stand's slot places in its window, the three bottles in
/// slot order (R402). APPROX: the spec names the slots and gives no places.
const BREW_BOTTLE_OFFSETS: [(i32, i32); 3] = [(56, 51), (79, 58), (102, 51)];

/// The brewing stand's ingredient slot place in its window (R402). APPROX.
const BREW_INGREDIENT_OFFSET: (i32, i32) = (79, 17);

/// The brewing stand's fuel slot place in its window (R402). APPROX.
const BREW_FUEL_OFFSET: (i32, i32) = (17, 17);

/// The brewing progress bar's place in its window (R402). APPROX: a bar
/// stands in for the spec's bubble animation, which is a gap.
const BREW_BAR_X: i32 = 97;

/// The brewing progress bar's top in its window (R402). APPROX.
const BREW_BAR_Y: i32 = 18;

/// The brewing fuel gauge's place in its window (R402). APPROX.
const BREW_FUEL_X: i32 = 17;

/// The brewing fuel gauge's top in its window (R402). APPROX.
const BREW_FUEL_Y: i32 = 36;

/// The Wing Loom's fruit slot place in its window (the End ship design, 9;
/// APPROX, R601).
const LOOM_FRUIT_OFFSET: (i32, i32) = (47, 35);

/// The Wing Loom's wings slot place in its window. The furnace arrow lies
/// between the two (the End ship design, 9; APPROX, R601).
const LOOM_WINGS_OFFSET: (i32, i32) = (119, 35);

/// The top of the fruit count in its window, under the fruit slot (APPROX,
/// R601).
const LOOM_COUNT_Y: i32 = 55;

/// The height of a line of a book (APPROX, R601).
const BOOK_LINE_H: i32 = 10;

/// The margin of the text on the page of a book (APPROX, R601).
const BOOK_PAD: i32 = 8;

/// The height of the line that counts the pages of a book, over the text
/// (APPROX, R601).
const BOOK_COUNT_H: i32 = 12;

/// The width of the page of a book: its longest line and the margins.
const BOOK_W: i32 =
  BookText::LINE_CHARS as i32 * GLYPH_ADVANCE + 2 * BOOK_PAD;

/// The height of the page of a book: its lines, the page count and the
/// margins.
const BOOK_H: i32 =
  BookText::PAGE_LINES as i32 * BOOK_LINE_H + BOOK_COUNT_H + 2 * BOOK_PAD;

/// The top of the page of a book, under the title. From here down to the
/// Done button the screen fits the shortest canvas, above the line of a
/// notice (APPROX, R601).
const BOOK_TOP: i32 = 20;

/// The width of the two arrow buttons under a page (APPROX, R601).
const BOOK_ARROW_W: i32 = 20;

/// The colour of the page of a book (APPROX, R601).
const BOOK_PAPER_ARGB: u32 = 0xFFF0_E6CE;

/// The colour of the text of a book (APPROX, R601).
const BOOK_INK: Rgb = Rgb::from_hex(0x2A2018);

/// The colour of the page count of a book (APPROX, R601).
const BOOK_FAINT_INK: Rgb = Rgb::from_hex(0x8A7A5C);

/// The title of the item panel of the Creative inventory (L5545).
const CREATIVE_TITLE: &str = "Item Selection";

/// The tabs of the Creative inventory, in order (L5547). APPROX: the
/// spec does not confirm which tabs appear (L5953); these two are the
/// ones the catalog data supports, since an item has no category (R561).
const CREATIVE_TABS: [&str; 2] = ["Search Items", "Survival Inventory"];

/// The width of a tab of the Creative inventory. APPROX: the spec's tabs
/// are 26 by 32 units with a picture (L5547); ours carry their names
/// (R561).
const CREATIVE_TAB_W: i32 = 116;

/// The gap between the tabs and the window under them (APPROX; R561).
const CREATIVE_TAB_GAP: i32 = 2;

/// The hint of the search box, the word of the world list's box.
const CREATIVE_HINT: &str = "Search...";

/// The top of the search box, from the window's corner (APPROX; R561).
const CREATIVE_SEARCH_Y: i32 = 17;

/// The top of the item area, from the window's corner (APPROX; R561).
const CREATIVE_GRID_TOP: i32 = 32;

/// The width of the item area and of the search box: nine slots (L5546).
const CREATIVE_GRID_W: i32 = CREATIVE_COLUMNS as i32 * SLOT_PITCH;

/// The top of the hotbar row and of the Destroy Item slot, under the
/// item area (L5546; the gap is APPROX; R561).
const CREATIVE_HOTBAR_TOP: i32 =
  CREATIVE_GRID_TOP + CREATIVE_ROWS as i32 * SLOT_PITCH + 4;

/// The left edge of the column beside the item area, which holds the
/// scroll bar and the Destroy Item slot (APPROX; R561).
const CREATIVE_SIDE_X: i32 = LEFT + CREATIVE_GRID_W + 4;

/// The width of the Item Selection window (APPROX; R561).
const CREATIVE_W: i32 = CREATIVE_SIDE_X + SLOT_PITCH + 6;

/// The height of the Item Selection window (APPROX; R561).
const CREATIVE_H: i32 = CREATIVE_HOTBAR_TOP + WINDOW_BOTTOM;

/// The width of the scroll bar, which is the scroller's (L5546).
const CREATIVE_BAR_W: i32 = 12;

/// The height of the scroller (L5546).
const CREATIVE_THUMB_H: i32 = 15;

/// The colour of the scroller. Own colour, R561.
const CREATIVE_THUMB_ARGB: u32 = 0xFFC6_C6C6;

/// The colour of the scroller when every row fits: greyed (L5546).
const CREATIVE_THUMB_OFF_ARGB: u32 = 0xFF60_6060;

/// The mark on the Destroy Item slot. APPROX: no trash picture is
/// drawn (R561).
const CREATIVE_DESTROY_MARK: &str = "X";

/// The name of the Destroy Item slot, shown as its tooltip (L5550).
const CREATIVE_DESTROY_NAME: &str = "Destroy Item";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The layout of every screen for one canvas and cursor (12.1.1).
///
/// A layout is built for each frame. The cursor sets the hover flags,
/// and the same geometry serves hit tests, so a click finds the button
/// drawn under it. Buttons are listed in the order their labels appear
/// in each method. A background is dimmed when `in_world` is set, and a
/// panorama turns by `seconds` otherwise (12.1.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenLayout {
  canvas_w: i32,
  canvas_h: i32,
  cursor_x: i32,
  cursor_y: i32,
  in_world: bool,
  seconds: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScreenLayout {
  /// A layout for a canvas of `canvas` units, a cursor at `cursor`.
  ///
  /// # Panics
  ///
  /// When the canvas is smaller than 320 by 240 units (L5409). The game
  /// widens the canvas of a smaller window to that size first (R572),
  /// so this is a broken invariant.
  pub fn new(
    canvas: (i32, i32),
    cursor: (i32, i32),
    in_world: bool,
    seconds: f32,
  ) -> ScreenLayout {
    assert!(
      canvas.0 >= MIN_CANVAS_W && canvas.1 >= MIN_CANVAS_H,
      "canvas {}x{} is below 320x240 (L5409)",
      canvas.0,
      canvas.1
    );
    ScreenLayout {
      canvas_w: canvas.0,
      canvas_h: canvas.1,
      cursor_x: cursor.0,
      cursor_y: cursor.1,
      in_world,
      seconds,
    }
  }

  /// How many worlds the list shows at once.
  ///
  /// # Panics
  ///
  /// Never: `new` keeps the canvas at least 240 units high.
  pub fn world_rows_visible(&self) -> usize {
    // The last row has no gap under it.
    let space = self.canvas_h - LIST_RESERVE - LIST_TOP + ROW_GAP;
    rows_in(space, ROW_STEP)
  }

  /// How many key bind rows the Controls screen shows at once.
  ///
  /// # Panics
  ///
  /// Never: `new` keeps the canvas at least 240 units high.
  pub fn key_rows_visible(&self) -> usize {
    rows_in(self.canvas_h - KEYS_RESERVE - KEYS_TOP, LINE_H)
  }

  /// The index, counted from the first row shown, of the key bind row
  /// at canvas height `y`, or `None` above the rows or below the
  /// visible ones.
  pub fn key_row_at(&self, y: i32) -> Option<usize> {
    let offset = y - KEYS_TOP;
    if offset < 0 {
      return None;
    }
    let row = usize::try_from(offset / LINE_H)
      .expect("offset is checked non-negative above");
    (row < self.key_rows_visible()).then_some(row)
  }

  /// The title screen with its splash line and version (12.2.2).
  pub fn title(&self, splash: &str, version: &str) -> UiFrame {
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    self.centered(&mut frame, LOGO_Y, "Haiku Craft", TEXT, LARGE_SCALE);
    self.centered(&mut frame, SPLASH_Y, splash, SPLASH, 1);
    let labels = ["Singleplayer", "Options...", "Quit Game"];
    for (index, label) in labels.iter().enumerate() {
      let rect = self.column_rect(TITLE_TOP, index as i32);
      self.button(&mut frame, rect, label, true);
    }
    let version_y = self.canvas_h - LINE_H;
    self.label(&mut frame, LEFT, version_y, version, MUTED, 1);
    frame
  }

  /// The list of worlds with its search box and footer (12.2.3).
  ///
  /// `rows` holds the folder and the lines of each world, already filtered
  /// by `search`; `selected` and `scroll` index that filtered list.
  ///
  /// A ground of black at half opacity lies behind all places of the list,
  /// also those that no world takes (R606).
  pub fn select_world(
    &self,
    search: &TextEdit,
    selected: Option<usize>,
    scroll: usize,
    rows: &[(String, Vec<String>)],
  ) -> UiFrame {
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    self.centered(&mut frame, HEADING_Y, "Select World", TEXT, 1);
    let search_rect =
      UiRect::new(self.column_x(LIST_W), SEARCH_Y, LIST_W, BUTTON_H);
    self.text_box(&mut frame, search_rect, search, "Search...");
    let visible = self.world_rows_visible();
    let width = (self.canvas_w - 2 * LIST_SIDE).clamp(LIST_W, LIST_MAX_W);
    let left = self.column_x(width);
    frame.push(UiPrim::Fill {
      rect: UiRect::new(
        left - LIST_GROUND_SIDE,
        LIST_TOP - LIST_GROUND_END,
        width + 2 * LIST_GROUND_SIDE,
        visible as i32 * ROW_STEP - ROW_GAP + 2 * LIST_GROUND_END,
      ),
      argb: LIST_GROUND_ARGB,
    });
    let shown = rows.iter().enumerate().skip(scroll).take(visible);
    for (index, (folder, lines)) in shown {
      let top = LIST_TOP + (index - scroll) as i32 * ROW_STEP;
      frame.push(UiPrim::ListRow {
        rect: UiRect::new(left, top, width, ROW_H),
        picture: UiRect::new(
          left + PICTURE_INSET,
          top + PICTURE_INSET,
          PICTURE_W,
          PICTURE_H,
        ),
        folder: folder.clone(),
        lines: lines.clone(),
        selected: selected == Some(index),
      });
    }
    let has_selection = selected.is_some();
    let first = self.button_row(self.canvas_h - 56, WIDE_W, 2);
    let second = self.button_row(self.canvas_h - 32, NARROW_W, 3);
    self.button(&mut frame, first[0], "Play Selected World", has_selection);
    self.button(&mut frame, first[1], "Create New World", true);
    self.button(&mut frame, second[0], "Edit", has_selection);
    self.button(&mut frame, second[1], "Delete", has_selection);
    self.button(&mut frame, second[2], "Back", true);
    frame
  }

  /// The Create World screen on tab `tab` (12.2.4).
  ///
  /// Tab 0 is Game (name, game mode, difficulty, commands) and tab 1 is
  /// World (seed, world type, and the preset of a superflat world; R665).
  /// The active tab is drawn disabled. The More tab is absent: coverage.md
  /// gives 12.2.4 only the seed, game mode, and difficulty as MUST.
  ///
  /// # Panics
  ///
  /// When `tab` is not 0 or 1.
  pub fn create_world(
    &self,
    options: &CreateWorldOptions,
    tab: usize,
    name: &TextEdit,
    seed: &TextEdit,
  ) -> UiFrame {
    assert!(
      tab < CREATE_TABS.len(),
      "Create World has tabs 0 and 1, not {tab}"
    );
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    self.centered(&mut frame, HEADING_Y, "Create New World", TEXT, 1);
    let tabs = self.button_row(TAB_Y, TAB_W, CREATE_TABS.len() as i32);
    for (index, (rect, name)) in tabs.iter().zip(CREATE_TABS).enumerate() {
      self.button(&mut frame, *rect, name, index != tab);
    }
    if tab == 0 {
      self.create_game_tab(&mut frame, options, name);
    } else {
      self.create_land_tab(&mut frame, options, seed);
    }
    let footer = self.button_row(self.canvas_h - FOOTER_Y, WIDE_W, 2);
    self.button(&mut frame, footer[0], "Create New World", true);
    self.button(&mut frame, footer[1], "Cancel", true);
    frame
  }

  /// The Edit World screen, which renames a world (12.2.3), with the
  /// lines of `details` about the world under the buttons (R550). When
  /// they do not all fit, the last line shown counts the ones left out.
  pub fn edit_world(
    &self,
    name: &TextEdit,
    details: &[String],
  ) -> UiFrame {
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    self.centered(&mut frame, HEADING_Y, "Edit World", TEXT, 1);
    let left = self.column_x(BUTTON_W);
    self.label(&mut frame, left, 56, "World Name", TEXT, 1);
    let rect = UiRect::new(left, 66, BUTTON_W, BUTTON_H);
    self.text_box(&mut frame, rect, name, "");
    let row = self.button_row(96, WIDE_W, 2);
    self.button(&mut frame, row[0], "Save", true);
    self.button(&mut frame, row[1], "Cancel", true);
    let room = rows_in(self.canvas_h - DETAILS_TOP, LINE_H);
    let shown = if details.len() > room {
      room - 1
    } else {
      details.len()
    };
    let mut lines: Vec<String> = details[..shown].to_vec();
    if shown < details.len() {
      lines.push(format!("... and {} more", details.len() - shown));
    }
    for (index, line) in lines.iter().enumerate() {
      let y = DETAILS_TOP + index as i32 * LINE_H;
      self.label(&mut frame, left, y, line, MUTED, 1);
    }
    frame
  }

  /// The question before a world is deleted (12.2.3).
  pub fn confirm_delete(&self, world: &str) -> UiFrame {
    let detail = format!("'{world}' will be lost forever!");
    self.dialog(
      &[
        "Are you sure you want to delete this world?",
        detail.as_str(),
      ],
      &["Delete", "Cancel"],
    )
  }

  /// The warning for a world saved by a newer version (12.2.3).
  pub fn newer_world(&self, world: &str) -> UiFrame {
    let detail = format!("'{world}' was saved by a newer version.");
    self.dialog(
      &[detail.as_str(), "Loading it may corrupt it."],
      &["Back Up and Load", "Load Anyway", "Cancel"],
    )
  }

  /// The question before leaving for the title screen (12.3.2).
  pub fn confirm_quit(&self) -> UiFrame {
    self.dialog(&["Are you sure you want to quit?"], &["Yes", "No"])
  }

  /// The sign edit screen (12.6.2; R424): a board with the four lines of
  /// the side being edited, a flashing caret after the active line, and a
  /// Done button. The title "Edit Sign" is ours (APPROX): the spec gives
  /// no title.
  ///
  /// # Panics
  ///
  /// When `lines` does not hold `SIGN_LINES` lines (L5638).
  pub fn sign_edit(&self, lines: &[String], active: usize) -> UiFrame {
    assert_eq!(lines.len(), SIGN_LINES, "a sign has {SIGN_LINES} lines");
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    self.centered(&mut frame, HEADING_Y, "Edit Sign", TEXT, 1);
    let left = self.column_x(SIGN_BOARD_W);
    frame.push(UiPrim::Fill {
      rect: UiRect::new(left, SIGN_BOARD_Y, SIGN_BOARD_W, SIGN_BOARD_H),
      argb: SIGN_BOARD_ARGB,
    });
    let ticks = (self.seconds * CARET_STEPS_PER_SECOND) as u32;
    let caret_on = ticks.is_multiple_of(2);
    for (index, text) in lines.iter().enumerate() {
      let shown = if index == active && caret_on {
        format!("{text}_")
      } else {
        text.clone()
      };
      let x = left + SIGN_TEXT_LEFT;
      let y = SIGN_BOARD_Y + SIGN_TEXT_TOP + index as i32 * SIGN_LINE_H;
      self.label(&mut frame, x, y, &shown, SIGN_TEXT, 1);
    }
    let done = UiRect::new(
      self.column_x(BUTTON_W),
      SIGN_DONE_Y,
      BUTTON_W,
      BUTTON_H,
    );
    self.button(&mut frame, done, "Done", true);
    frame
  }

  /// The reading screen (12.6.1; the End ship design, 9; R601): the title,
  /// the page `page` of `text` counted from 0, and the buttons. They come in
  /// this order: the two arrows, of which the one at an end of the book is
  /// disabled, Done, and "Take the book" where `loose` says that the lectern
  /// lets it go. APPROX: the look is our own.
  ///
  /// # Panics
  ///
  /// When `text` has no page `page`.
  pub fn book(&self, text: &BookText, page: usize, loose: bool) -> UiFrame {
    let count = text.pages().len();
    let lines = text.pages().get(page).unwrap_or_else(|| {
      panic!("the book {} has {count} pages, not {page}", text.title())
    });
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    // The height of the shortest canvas, in the middle of this one.
    let top = (self.canvas_h - MIN_CANVAS_H) / 2;
    self.centered(&mut frame, top + HEADING_Y, text.title(), TEXT, 1);
    let left = self.column_x(BOOK_W);
    let paper = UiRect::new(left, top + BOOK_TOP, BOOK_W, BOOK_H);
    frame.push(UiPrim::Fill {
      rect: paper,
      argb: BOOK_PAPER_ARGB,
    });
    // Dark on a light page, so without the shadow of the other labels.
    let mut ink = |x: i32, y: i32, text: &str, color: Rgb| {
      frame.push(UiPrim::Label {
        x,
        y,
        text: text.to_string(),
        color,
        shadow: false,
        scale: 1,
      });
    };
    let number = format!("Page {} of {count}", page + 1);
    let middle = left + (BOOK_W - text_width(&number)) / 2;
    let first = paper.y + BOOK_PAD;
    ink(middle, first, &number, BOOK_FAINT_INK);
    for (row, line) in lines.iter().enumerate() {
      let y = first + BOOK_COUNT_H + row as i32 * BOOK_LINE_H;
      ink(left + BOOK_PAD, y, line, BOOK_INK);
    }
    let under = paper.y + BOOK_H + BUTTON_GAP;
    let arrow = |x: i32| UiRect::new(x, under, BOOK_ARROW_W, BUTTON_H);
    self.button(&mut frame, arrow(left), "<", page > 0);
    let right = left + BOOK_W - BOOK_ARROW_W;
    self.button(&mut frame, arrow(right), ">", page + 1 < count);
    let done = self.column_rect(under + BUTTON_STEP, 0);
    self.button(&mut frame, done, "Done", true);
    if loose {
      let inset = BOOK_ARROW_W + BUTTON_GAP;
      let take =
        UiRect::new(left + inset, under, BOOK_W - 2 * inset, BUTTON_H);
      self.button(&mut frame, take, "Take the book", true);
    }
    frame
  }

  /// The loading screen of a trip into the dream or home from it: nothing
  /// but `over`, the colour of the sleep, so that the picture before it goes
  /// over into it and the one after it comes out of it. A line one unit high
  /// at the lower edge, a little darker or lighter, is as long as
  /// `progress`, from 0 to 1 (docs/aether_design.md, 12; APPROX, R618).
  fn sleep_cover(&self, over: Rgb, progress: f32) -> UiFrame {
    let mut frame = UiFrame::new();
    let opaque = |colour: Rgb| OPAQUE | colour.to_u32();
    let whole = UiRect::new(0, 0, self.canvas_w, self.canvas_h);
    frame.push(UiPrim::Fill {
      rect: whole,
      argb: opaque(over),
    });
    let share = progress.clamp(0.0, 1.0);
    let filled = (self.canvas_w as f32 * share).round() as i32;
    if filled > 0 {
      let line = over.lerp(COVER_LINE_TONE, COVER_LINE_SHARE);
      frame.push(UiPrim::Fill {
        rect: UiRect::new(0, self.canvas_h - 1, filled, 1),
        argb: opaque(line),
      });
    }
    frame
  }

  /// The loading overlay with its status line (12.2.6) and the bar of the
  /// share of terrain meshed, from 0 to 1 (R143). With a colour in `over` it
  /// is the cover of a sleep and says nothing (`sleep_cover`; R618).
  pub fn loading(
    &self,
    status: &str,
    progress: f32,
    over: Option<Rgb>,
  ) -> UiFrame {
    if let Some(over) = over {
      return self.sleep_cover(over, progress);
    }
    let mut frame = UiFrame::new();
    let whole = UiRect::new(0, 0, self.canvas_w, self.canvas_h);
    frame.push(UiPrim::Fill {
      rect: whole,
      argb: LOADING_ARGB,
    });
    let y = self.canvas_h / 2 - LINE_H / 2;
    self.centered(&mut frame, y, status, TEXT, 1);
    let bar_y = y + LINE_H + BAR_GAP;
    let left = (self.canvas_w - BAR_W) / 2;
    frame.push(UiPrim::Fill {
      rect: UiRect::new(left, bar_y, BAR_W, BAR_H),
      argb: BAR_TRACK_ARGB,
    });
    let share = progress.clamp(0.0, 1.0);
    let filled = (BAR_W as f32 * share).round() as i32;
    if filled > 0 {
      frame.push(UiPrim::Fill {
        rect: UiRect::new(left, bar_y, filled, BAR_H),
        argb: BAR_FILL_ARGB,
      });
    }
    frame
  }

  /// The pause menu of a world (12.3.1). Advancements, statistics, and
  /// the feedback and report buttons are absent (coverage DEFER rows
  /// 12.3.3 to 12.3.9, and network-only features under R19).
  pub fn pause(&self) -> UiFrame {
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    let top = self.column_top(4);
    self.centered(&mut frame, top - 2 * LINE_H, "Game Menu", TEXT, 1);
    let labels = [
      "Back to Game",
      "Options...",
      "World Options...",
      "Save and Quit to Title",
    ];
    for (index, label) in labels.iter().enumerate() {
      let rect = self.column_rect(top, index as i32);
      self.button(&mut frame, rect, label, true);
    }
    frame
  }

  /// The in-world difficulty and game mode (12.3.1).
  ///
  /// The game rules list is absent: coverage.md has no row for a rule
  /// editor on 12.3.1 (game rules are set by command, 9.12).
  ///
  /// The Game Mode button is disabled unless `may_change_mode` is set,
  /// and a tooltip over it says why (L5475, R572).
  pub fn world_options(
    &self,
    difficulty: Difficulty,
    mode: GameMode,
    may_change_mode: bool,
  ) -> UiFrame {
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    self.centered(&mut frame, HEADING_Y, "World Options", TEXT, 1);
    let top = self.column_top(3);
    let difficulty_text =
      format!("Difficulty: {}", difficulty_label(difficulty));
    let mode_text = format!("Game Mode: {}", mode_label(mode));
    let difficulty_rect = self.column_rect(top, 0);
    self.button(&mut frame, difficulty_rect, &difficulty_text, true);
    let mode_rect = self.column_rect(top, 1);
    self.button(&mut frame, mode_rect, &mode_text, may_change_mode);
    let done = self.column_rect(top, 2);
    self.button(&mut frame, done, "Done", true);
    if !may_change_mode && mode_rect.contains(self.cursor_x, self.cursor_y)
    {
      // It stands just below the button, which is wider than the line, so
      // that the narrowest canvas holds it.
      frame.push(UiPrim::Tooltip {
        x: mode_rect.x,
        y: mode_rect.y + mode_rect.h,
        lines: vec![(NO_MODE_REASON.to_string(), TEXT)],
      });
    }
    frame
  }

  /// The options screen (12.9).
  ///
  /// `difficulty` is `Some` only in a world, where the difficulty cycle
  /// shows (12.9). `max_gui_scale` is the largest GUI scale the window
  /// allows (12.1.1); the scale slider runs from Auto up to it.
  ///
  /// # Panics
  ///
  /// When `max_gui_scale` is 0.
  pub fn options(
    &self,
    settings: &Settings,
    difficulty: Option<Difficulty>,
    max_gui_scale: u32,
  ) -> UiFrame {
    assert!(max_gui_scale >= 1, "the GUI scale runs up to at least 1");
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    self.centered(&mut frame, HEADING_Y, "Options", TEXT, 1);
    let mut row = 0;
    let fov = settings.fov_degrees;
    let fov_fraction = fraction(fov - MIN_FOV, MAX_FOV - MIN_FOV);
    let fov_rect = self.column_rect(OPTIONS_TOP, row);
    let fov_label = format!("FOV: {}", fov.round());
    self.slider(&mut frame, fov_rect, fov_label, fov_fraction);
    row += 1;
    // The FOV effects slider is logarithmic, with 100 percent at the
    // right end (issue fov_effects).
    let effects = settings.fov_effects;
    let effects_rect = self.column_rect(OPTIONS_TOP, row);
    let percent = (effects * 100.0).round();
    let effects_label = format!("FOV Effects: {percent}%");
    let effects_fraction = fov_effects_fraction(effects);
    self.slider(&mut frame, effects_rect, effects_label, effects_fraction);
    row += 1;
    if let Some(difficulty) = difficulty {
      let text = format!("Difficulty: {}", difficulty_label(difficulty));
      let rect = self.column_rect(OPTIONS_TOP, row);
      self.button(&mut frame, rect, &text, true);
      row += 1;
    }
    let distance = settings.render_distance as f32;
    let distance_fraction = fraction(
      distance - MIN_RENDER_DISTANCE as f32,
      (MAX_RENDER_DISTANCE - MIN_RENDER_DISTANCE) as f32,
    );
    let distance_rect = self.column_rect(OPTIONS_TOP, row);
    let distance_label =
      format!("Render Distance: {}", settings.render_distance);
    self.slider(
      &mut frame,
      distance_rect,
      distance_label,
      distance_fraction,
    );
    row += 1;
    let simulation = settings.simulation_distance as f32;
    let simulation_fraction = fraction(
      simulation - MIN_SIMULATION_DISTANCE as f32,
      (MAX_SIMULATION_DISTANCE - MIN_SIMULATION_DISTANCE) as f32,
    );
    let simulation_rect = self.column_rect(OPTIONS_TOP, row);
    let simulation_label =
      format!("Simulation Distance: {}", settings.simulation_distance);
    self.slider(
      &mut frame,
      simulation_rect,
      simulation_label,
      simulation_fraction,
    );
    row += 1;
    let (gui_fraction, gui_label) = if settings.gui_scale == 0 {
      (0.0, "GUI Scale: Auto".to_string())
    } else {
      let scale = settings.gui_scale as f32;
      let label = format!("GUI Scale: {}", settings.gui_scale);
      (fraction(scale, max_gui_scale as f32), label)
    };
    let gui_rect = self.column_rect(OPTIONS_TOP, row);
    self.slider(&mut frame, gui_rect, gui_label, gui_fraction);
    row += 1;
    // Two buttons share each of the last two rows, since the smallest
    // canvas has no room for another one over Done (R586, R609).
    let controls_y = OPTIONS_TOP + row * BUTTON_STEP;
    let upper = self.button_row(controls_y, WIDE_W, 2);
    let lower = self.button_row(controls_y + BUTTON_STEP, WIDE_W, 2);
    self.button(&mut frame, upper[0], "Controls...", true);
    self.button(&mut frame, lower[0], "Skin...", true);
    self.button(&mut frame, lower[1], "Video Settings...", true);
    self.button(&mut frame, upper[1], "Sounds...", true);
    let done = self.button_row(self.canvas_h - FOOTER_Y, BUTTON_W, 1);
    self.button(&mut frame, done[0], "Done", true);
    frame
  }

  /// The Debug window: a panel with a row for each option of
  /// `DebugOption::ALL` and a Done button (R545).
  ///
  /// The rows are buttons, drawn as `[x] Label` when ticked and
  /// `[ ] Label` when not, in the order of the table, then Done. The
  /// window dims nothing, and sits low enough that the readout at the
  /// top centre stays in view.
  pub fn debug(&self, options: &DebugOptions) -> UiFrame {
    let mut frame = UiFrame::new();
    let rows = DebugOption::ALL.len() as i32 + 1;
    let width = BUTTON_W + 2 * DEBUG_PAD;
    let height =
      2 * DEBUG_PAD + DEBUG_HEADING_H + rows * BUTTON_STEP - BUTTON_GAP;
    let x0 = (self.canvas_w - width) / 2;
    let y0 = DEBUG_TOP.min(self.canvas_h - height);
    frame.push(UiPrim::Panel {
      rect: UiRect::new(x0, y0, width, height),
    });
    let title_y = y0 + DEBUG_PAD;
    self.centered(&mut frame, title_y, "Debug", TEXT, 1);
    let top = title_y + DEBUG_HEADING_H;
    for (index, option) in DebugOption::ALL.into_iter().enumerate() {
      let mark = if options.get(option) { "[x]" } else { "[ ]" };
      let label = format!("{mark} {}", option.label());
      let rect = self.column_rect(top, index as i32);
      self.button(&mut frame, rect, &label, true);
    }
    let done = self.column_rect(top, DebugOption::ALL.len() as i32);
    self.button(&mut frame, done, "Done", true);
    frame
  }

  /// The Skin menu: the main hand button and the Done footer (R211).
  ///
  /// The button names the side the arm and held item are drawn on. The
  /// layout is our own, R211, and reuses the Options column and footer.
  pub fn skin(&self, settings: &Settings) -> UiFrame {
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    self.centered(&mut frame, HEADING_Y, "Skin", TEXT, 1);
    let hand = format!("Main Hand: {}", hand_label(settings.main_hand));
    let hand_rect = self.column_rect(OPTIONS_TOP, 0);
    self.button(&mut frame, hand_rect, &hand, true);
    let done = self.button_row(self.canvas_h - FOOTER_Y, BUTTON_W, 1);
    self.button(&mut frame, done[0], "Done", true);
    frame
  }

  /// The Video Settings screen: VSync, the frame rate limit, the switch of
  /// the lingering effect indicator, and Done (L5769, L5770, R586; SS 2,
  /// R597).
  ///
  /// The other options of 12.9.3 that the game has stay on the Options
  /// screen (R63).
  pub fn video(&self, settings: &Settings) -> UiFrame {
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    self.centered(&mut frame, HEADING_Y, "Video Settings", TEXT, 1);
    let vsync = format!("VSync: {}", on_off(settings.vsync));
    let vsync_rect = self.column_rect(OPTIONS_TOP, 0);
    self.button(&mut frame, vsync_rect, &vsync, true);
    let limit = match settings.frame_limit() {
      Some(limit) => format!("Max Framerate: {limit} fps"),
      None => "Max Framerate: Unlimited".to_string(),
    };
    let part = settings.max_framerate as f32 - MIN_FRAMERATE as f32;
    let limit_fraction =
      fraction(part, (MAX_FRAMERATE - MIN_FRAMERATE) as f32);
    let limit_rect = self.column_rect(OPTIONS_TOP, 1);
    self.slider(&mut frame, limit_rect, limit, limit_fraction);
    let state = on_off(settings.lingering_effects);
    let lingering = format!("Lingering effect indicator: {state}");
    let lingering_rect = self.column_rect(OPTIONS_TOP, 2);
    self.button(&mut frame, lingering_rect, &lingering, true);
    let done = self.button_row(self.canvas_h - FOOTER_Y, BUTTON_W, 1);
    self.button(&mut frame, done[0], "Done", true);
    frame
  }

  /// The Controls screen: mouse sensitivity, the mouse axes, and the key
  /// binds from `scroll` on (12.9.4).
  ///
  /// A key shared with another action is drawn red. The action waiting
  /// for a key is drawn in yellow with a prompt.
  pub fn controls(
    &self,
    settings: &Settings,
    bindings: &KeyBindings,
    scroll: usize,
    listening: Option<Action>,
  ) -> UiFrame {
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    self.centered(&mut frame, HEADING_Y, "Controls", TEXT, 1);
    let percent = (settings.sensitivity * SENSITIVITY_PERCENT).round();
    let sensitivity_rect = self.column_rect(OPTIONS_TOP, 0);
    let sensitivity_label = format!("Sensitivity: {percent}%");
    let sensitivity = settings.sensitivity;
    self.slider(
      &mut frame,
      sensitivity_rect,
      sensitivity_label,
      sensitivity,
    );
    let invert_x = format!("Invert Mouse X: {}", on_off(settings.invert_x));
    let invert_x_rect = self.column_rect(OPTIONS_TOP, 1);
    self.button(&mut frame, invert_x_rect, &invert_x, true);
    let invert_y = format!("Invert Mouse Y: {}", on_off(settings.invert_y));
    let invert_y_rect = self.column_rect(OPTIONS_TOP, 2);
    self.button(&mut frame, invert_y_rect, &invert_y, true);
    let left = self.column_x(BUTTON_W);
    let header_y = KEYS_TOP - LINE_H - 2;
    self.label(&mut frame, left, header_y, "Key Binds", TEXT, 1);
    let visible = self.key_rows_visible();
    for (index, (action, key)) in
      bindings.iter().enumerate().skip(scroll).take(visible)
    {
      let top = KEYS_TOP + (index - scroll) as i32 * LINE_H;
      let name = action_label(action);
      self.label(&mut frame, left, top, &name, TEXT, 1);
      let (text, color) = if listening == Some(action) {
        ("> Press a key <".to_string(), SPLASH)
      } else {
        let key_name = key.map_or("unbound", Key::name);
        let clashes = !bindings.conflicts(action).is_empty();
        let color = if clashes { CONFLICT } else { TEXT };
        (key_name.to_string(), color)
      };
      let key_x = left + KEY_COLUMN_X;
      self.label(&mut frame, key_x, top, &text, color, 1);
    }
    let footer = self.button_row(self.canvas_h - FOOTER_Y, WIDE_W, 2);
    self.button(&mut frame, footer[0], "Reset Keys", true);
    self.button(&mut frame, footer[1], "Done", true);
    frame
  }

  /// The death screen with its score and message (12.3.2).
  ///
  /// Its buttons wait `DEATH_DELAY_TICKS` after death, so a stray click
  /// does not respawn the player at once. Hardcore is absent (DEFER).
  pub fn death(
    &self,
    score: u32,
    ticks_dead: u32,
    message: &str,
  ) -> UiFrame {
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    let whole = UiRect::new(0, 0, self.canvas_w, self.canvas_h);
    frame.push(UiPrim::Fill {
      rect: whole,
      argb: DEATH_ARGB,
    });
    self.centered(&mut frame, 60, "You Died!", TEXT, LARGE_SCALE);
    let score_text = format!("Score: {score}");
    self.centered(&mut frame, 96, &score_text, TEXT, 1);
    self.centered(&mut frame, 108, message, MUTED, 1);
    let enabled = ticks_dead >= DEATH_DELAY_TICKS;
    let respawn = self.column_rect(132, 0);
    self.button(&mut frame, respawn, "Respawn", enabled);
    let title = self.column_rect(132, 1);
    self.button(&mut frame, title, "Title Screen", enabled);
    frame
  }

  /// The chat screen: history, the input, and the suggestions (12.7).
  ///
  /// `rows` are the lines as `place` lays them out, `input` is the text of
  /// the input line with its cursor and its selection, and `highlight`
  /// indexes `suggestions`. The suggestions take the place of the lowest
  /// lines, since no text can be read through another (APPROX). They are
  /// as many as there is room for over the input line, the highlighted one
  /// among them (R592).
  ///
  /// # Panics
  ///
  /// When `highlight` is past the last suggestion.
  pub(crate) fn chat(
    &self,
    place: &ChatPlace,
    rows: Vec<ChatRow>,
    input: (&str, usize, Option<(usize, usize)>),
    suggestions: &[(String, Rgb)],
    highlight: Option<usize>,
  ) -> UiFrame {
    if let Some(index) = highlight {
      assert!(
        index < suggestions.len(),
        "the highlight {index} is past the suggestions"
      );
    }
    let mut frame = UiFrame::new();
    let (left, bottom, width) = (place.input.x, place.input.y, place.width);
    let fit = rows_in(bottom, SUGGESTION_H);
    let first = highlight.map_or(0, |at| (at + 1).saturating_sub(fit));
    let end = suggestions.len().min(first + fit);
    let shown = &suggestions[first..end];
    let popup_h = shown.len() as i32 * SUGGESTION_H;
    for row in rows {
      if row.rect.y + row.rect.h <= bottom - popup_h {
        frame.push(UiPrim::ChatRow(row));
      }
    }
    if !shown.is_empty() {
      let rect = UiRect::new(left, bottom - popup_h, width, popup_h);
      frame.push(UiPrim::Fill {
        rect,
        argb: CHAT_BACKGROUND_ARGB,
      });
    }
    for (index, (text, color)) in shown.iter().enumerate() {
      let y = bottom - popup_h + index as i32 * SUGGESTION_H;
      if highlight == Some(first + index) {
        let rect = UiRect::new(left, y, width, SUGGESTION_H);
        frame.push(UiPrim::Fill {
          rect,
          argb: HIGHLIGHT_ARGB,
        });
      }
      self.label(&mut frame, left + 2, y + 1, text, *color, 1);
    }
    let (text, cursor, selection) = input;
    frame.push(UiPrim::TextField {
      rect: place.input,
      text: text.to_string(),
      hint: String::new(),
      focused: true,
      cursor,
      selection,
    });
    frame
  }

  /// A container screen: the inventory, a crafting grid, a furnace, or a
  /// chest, with its slots, furnace gauges, held item, and tooltip
  /// (12.4).
  ///
  /// # Panics
  ///
  /// When a slot of `menu` has no block entity behind it, or a furnace
  /// menu has no furnace (the game closes such a menu first).
  pub fn container(
    &self,
    menu: &Menu,
    inv: &PlayerInventory,
    e: &BlockEntities,
    c: &Content,
  ) -> UiFrame {
    let kind = menu.kind;
    let height = window_height(kind);
    let x0 = (self.canvas_w - WINDOW_W) / 2;
    let y0 = (self.canvas_h - height) / 2;
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    let window = UiRect::new(x0, y0, WINDOW_W, height);
    // The painter draws the picture of the pack for this container, or
    // the panel where the pack has none that fits (R569).
    frame.push(UiPrim::Window { rect: window, kind });
    if let Some(title) = container_title(kind) {
      self.label(&mut frame, x0 + LEFT, y0 + 6, title, TEXT, 1);
    }
    let mut hovered_goods: Option<Vec<(String, Rgb)>> = None;
    if let Some(visit) = menu.trade_visit() {
      let title = trade_title(&visit.list);
      self.label(&mut frame, x0 + LEFT, y0 + 6, &title, TEXT, 1);
      hovered_goods = self.trade_buttons(&mut frame, (x0, y0), visit, c);
    }
    let mut hovered_item: Option<Vec<(String, Rgb)>> = None;
    for slot in menu.slots() {
      let (dx, dy) = slot_offset(kind, slot);
      let (x, y) = (x0 + dx, y0 + dy);
      let stack = menu.stack(slot, inv, e, c);
      let item_rect = UiRect::new(x, y, ITEM_SIZE, ITEM_SIZE);
      let hovered = item_rect.contains(self.cursor_x, self.cursor_y);
      if let Some(item) = stack.as_ref().filter(|_| hovered) {
        hovered_item = Some(item_lines(item, c));
      }
      if slot == SlotRef::Player(PlayerInventory::PEARL) {
        // R694: no pack has this slot in its picture of the window.
        frame.push(UiPrim::PearlPlace { x, y });
      }
      frame.push(UiPrim::Slot {
        x,
        y,
        stack,
        hovered,
      });
    }
    if matches!(kind, MenuKind::Furnace(_)) {
      let furnace = furnace_of(menu, e);
      let total = furnace.cook_total(c);
      frame.push(UiPrim::FurnaceArrow {
        x: x0 + ARROW_X,
        y: y0 + ARROW_Y,
        fraction: ratio(furnace.progress, total),
      });
      frame.push(UiPrim::FurnaceFlame {
        x: x0 + FLAME_X,
        y: y0 + FLAME_Y,
        fraction: ratio(furnace.burn_left, furnace.burn_total),
      });
    }
    if kind == MenuKind::BrewingStand {
      let stand = brewing_of(menu, e);
      frame.push(UiPrim::BrewProgress {
        x: x0 + BREW_BAR_X,
        y: y0 + BREW_BAR_Y,
        fraction: ratio(stand.progress_ticks(), BREW_TICKS),
      });
      frame.push(UiPrim::BrewFuel {
        x: x0 + BREW_FUEL_X,
        y: y0 + BREW_FUEL_Y,
        fraction: ratio(
          u32::from(stand.fuel_uses),
          u32::from(FUEL_USES_PER_POWDER),
        ),
      });
    }
    if kind == MenuKind::WingLoom {
      self.loom_gauges(&mut frame, (x0, y0), loom_of(menu, e));
    }
    if kind == MenuKind::Stonecutter {
      let input = menu.stack(SlotRef::StonecutterInput, inv, e, c);
      let chosen = menu.stonecut_choice();
      self.stonecutter_buttons(
        &mut frame,
        (x0, y0),
        input.as_ref(),
        chosen,
        c,
      );
    }
    if kind == MenuKind::EnchantingTable {
      self.enchant_buttons(&mut frame, (x0, y0), menu);
    }
    if let Some(state) = menu.weave() {
      hovered_goods = self.weave_window(&mut frame, (x0, y0), state, c);
    }
    if kind == MenuKind::Inventory {
      let rect =
        UiRect::new(x0 + PREVIEW_X, y0 + PREVIEW_Y, PREVIEW_W, PREVIEW_H);
      let centre_x = rect.x + rect.w / 2;
      let centre_y = rect.y + rect.h / 2;
      frame.push(UiPrim::PlayerPreview {
        rect,
        look_x: (self.cursor_x - centre_x) as f32,
        look_y: (self.cursor_y - centre_y) as f32,
      });
    }
    if let Some(held) = menu.cursor.clone() {
      let x = self.cursor_x - ITEM_SIZE / 2;
      let y = self.cursor_y - ITEM_SIZE / 2;
      frame.push(UiPrim::Item { x, y, stack: held });
    } else if let Some(lines) = hovered_item.or(hovered_goods) {
      frame.push(UiPrim::Tooltip {
        x: self.cursor_x + TOOLTIP_OFFSET,
        y: self.cursor_y - TOOLTIP_OFFSET,
        lines,
      });
    }
    frame
  }

  /// The Item Selection screen of Creative mode (12.4.2, L5545 to L5550;
  /// R561): the two tabs, the title, the search box, the Destroy Item
  /// slot, the item area of 9 by 5 cells with its scroll bar, and the
  /// hotbar row, then the carried stack or a tooltip.
  ///
  /// The cells are buttons, as the Stonecutter's recipes are, so the
  /// slots of the frame are the slots of `menu` and nothing else
  /// (APPROX: the spec calls the cells slots and gives no look). A
  /// press finds a cell with `UiFrame::button_at` and a hotbar slot with
  /// `UiFrame::slot_at`. The buttons come in this order: the two tabs,
  /// the Destroy Item slot, then the 45 cells row by row. A cell past
  /// the end of `list` is drawn disabled.
  ///
  /// # Panics
  ///
  /// When `menu` has a slot that is not a player slot, which only a menu
  /// other than `Menu::creative` has.
  pub(crate) fn creative(
    &self,
    menu: &Menu,
    inv: &PlayerInventory,
    c: &Content,
    list: &CreativeList,
    search: &TextEdit,
    typing: bool,
  ) -> UiFrame {
    let (x0, y0) = self.creative_origin();
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    for tab in self.creative_tabs(y0, 0) {
      frame.push(tab);
    }
    let window = UiRect::new(x0, y0, CREATIVE_W, CREATIVE_H);
    frame.push(UiPrim::SolidPanel { rect: window });
    self.label(&mut frame, x0 + LEFT, y0 + 6, CREATIVE_TITLE, TEXT, 1);
    let search_rect = UiRect::new(
      x0 + LEFT,
      y0 + CREATIVE_SEARCH_Y,
      CREATIVE_GRID_W,
      CHAT_INPUT_H,
    );
    frame.push(UiPrim::TextField {
      rect: search_rect,
      text: search.text().to_string(),
      hint: CREATIVE_HINT.to_string(),
      focused: typing,
      cursor: search.caret(),
      selection: search.selection(),
    });
    let destroy = UiRect::new(
      x0 + CREATIVE_SIDE_X,
      y0 + CREATIVE_HOTBAR_TOP,
      SLOT_PITCH,
      SLOT_PITCH,
    );
    self.button(&mut frame, destroy, CREATIVE_DESTROY_MARK, true);
    let mut hovered_item: Option<Vec<(String, Rgb)>> = None;
    if destroy.contains(self.cursor_x, self.cursor_y) {
      hovered_item = Some(vec![(CREATIVE_DESTROY_NAME.to_string(), TEXT)]);
    }
    for cell in 0..CREATIVE_COLUMNS * CREATIVE_ROWS {
      let column = (cell % CREATIVE_COLUMNS) as i32;
      let row = (cell / CREATIVE_COLUMNS) as i32;
      let rect = UiRect::new(
        x0 + LEFT + column * SLOT_PITCH,
        y0 + CREATIVE_GRID_TOP + row * SLOT_PITCH,
        SLOT_PITCH,
        SLOT_PITCH,
      );
      let item = list.item_at(cell);
      self.button(&mut frame, rect, "", item.is_some());
      let Some(item) = item else {
        continue;
      };
      let stack = ItemStack::new(item, 1, c);
      if rect.contains(self.cursor_x, self.cursor_y) {
        hovered_item = Some(item_lines(&stack, c));
      }
      let (x, y) = (rect.x + 1, rect.y + 1);
      frame.push(UiPrim::Item { x, y, stack });
    }
    self.creative_bar(&mut frame, list);
    for slot in menu.slots() {
      let SlotRef::Player(index) = slot else {
        panic!("{slot:?} is no hotbar slot of the Item Selection screen");
      };
      let (dx, dy) =
        player_offset(index, CREATIVE_HOTBAR_TOP, CREATIVE_HOTBAR_TOP);
      let (x, y) = (x0 + dx, y0 + dy);
      let stack = inv.slot(index).cloned();
      let item_rect = UiRect::new(x, y, ITEM_SIZE, ITEM_SIZE);
      let hovered = item_rect.contains(self.cursor_x, self.cursor_y);
      if let Some(item) = stack.as_ref().filter(|_| hovered) {
        hovered_item = Some(item_lines(item, c));
      }
      frame.push(UiPrim::Slot {
        x,
        y,
        stack,
        hovered,
      });
    }
    if let Some(held) = menu.cursor.clone() {
      let x = self.cursor_x - ITEM_SIZE / 2;
      let y = self.cursor_y - ITEM_SIZE / 2;
      frame.push(UiPrim::Item { x, y, stack: held });
    } else if let Some(lines) = hovered_item {
      frame.push(UiPrim::Tooltip {
        x: self.cursor_x + TOOLTIP_OFFSET,
        y: self.cursor_y - TOOLTIP_OFFSET,
        lines,
      });
    }
    frame
  }

  /// The Survival Inventory tab of the Creative inventory (12.4.2,
  /// L5547; R561): the inventory window of `container`, with the two
  /// tabs above it, the second one shown. The tabs go in right after the
  /// background, so the carried stack and the tooltip stay on top of
  /// them, and they are the only buttons of the frame. APPROX: the spec
  /// says "a normal-looking inventory view with armor slots and a
  /// model"; ours is the whole inventory window, crafting grid included.
  ///
  /// # Panics
  ///
  /// As `container`.
  pub fn survival_tab(
    &self,
    menu: &Menu,
    inv: &PlayerInventory,
    e: &BlockEntities,
    c: &Content,
  ) -> UiFrame {
    let mut frame = self.container(menu, inv, e, c);
    let top = (self.canvas_h - window_height(menu.kind)) / 2;
    for (offset, tab) in self.creative_tabs(top, 1).into_iter().enumerate()
    {
      frame.prims.insert(1 + offset, tab);
    }
    frame
  }

  /// The scroll that a press at the cursor asks of the scroll bar of
  /// the Item Selection screen, for a list that scrolls `max_scroll`
  /// rows: the row whose scroller place is nearest (L5546; APPROX: the
  /// spec does not say what a press on the bar does; R561). `None` when
  /// the cursor is off the bar or every row fits.
  pub fn creative_bar_scroll(&self, max_scroll: usize) -> Option<usize> {
    let track = self.creative_track();
    if max_scroll == 0 || !track.contains(self.cursor_x, self.cursor_y) {
      return None;
    }
    let span = track.h - CREATIVE_THUMB_H;
    let along =
      (self.cursor_y - track.y - CREATIVE_THUMB_H / 2).clamp(0, span);
    let last = i32::try_from(max_scroll).expect("a row count fits an i32");
    let row = (along * last + span / 2) / span;
    Some(usize::try_from(row).expect("a row on the bar is 0 or more"))
  }

  /// The gauges of a Wing Loom window at `origin` (the End ship design, 9;
  /// R601): the arrow, which fills with the work, and under the fruit slot
  /// how much of the fruit of a pair lies there, while it is short.
  fn loom_gauges(
    &self,
    frame: &mut UiFrame,
    origin: (i32, i32),
    loom: &WingLoom,
  ) {
    let (x0, y0) = origin;
    frame.push(UiPrim::FurnaceArrow {
      x: x0 + ARROW_X,
      y: y0 + ARROW_Y,
      fraction: ratio(loom.progress_ticks(), LOOM_TICKS),
    });
    let fruit = loom.fruit.as_ref().map_or(0, |stack| stack.count);
    if fruit < FRUIT_PER_PAIR {
      let text = format!("{fruit} / {FRUIT_PER_PAIR}");
      let slot = x0 + LOOM_FRUIT_OFFSET.0;
      let x = slot + (ITEM_SIZE - text_width(&text)) / 2;
      self.label(frame, x, y0 + LOOM_COUNT_Y, &text, TEXT, 1);
    }
  }

  /// The recipe buttons of a Stonecutter window at `origin`: one per
  /// option of `input`, in table order, each showing the option's output
  /// icon. The chosen option is highlighted. No input draws no button
  /// (L2874, L5531).
  ///
  /// # Panics
  ///
  /// When the input has more options than the window holds (see
  /// `stonecutter_cell`).
  fn stonecutter_buttons(
    &self,
    frame: &mut UiFrame,
    origin: (i32, i32),
    input: Option<&ItemStack>,
    chosen: Option<usize>,
    c: &Content,
  ) {
    let Some(input) = input else {
      return;
    };
    let (x0, y0) = origin;
    let options = c.stonecutting_options(input.item);
    for (index, option) in options.iter().enumerate() {
      let (dx, dy) = stonecutter_cell(index);
      let rect = UiRect::new(x0 + dx, y0 + dy, SLOT_PITCH, SLOT_PITCH);
      self.button(frame, rect, "", true);
      let (x, y) = (rect.x + 1, rect.y + 1);
      if chosen == Some(index) {
        let inner = UiRect::new(x, y, ITEM_SIZE, ITEM_SIZE);
        frame.push(UiPrim::Fill {
          rect: inner,
          argb: HIGHLIGHT_ARGB,
        });
      }
      let stack = ItemStack::new(option.result, option.count, c);
      frame.push(UiPrim::Item { x, y, stack });
    }
  }

  /// The offer buttons of a Trading window at `origin`: one per offer, in
  /// the order the villager lists them, two to a row (APPROX, see
  /// `TRADE_COLUMNS`). Each shows the payment, an arrow, and the result
  /// (L5539). A sold-out offer draws a disabled button and a red cross.
  /// The payment is what this player pays (`OfferState::payment`; R573).
  /// Returns the tooltip lines of the goods under the cursor, if any.
  ///
  /// # Panics
  ///
  /// When the villager holds more offers than the grid has cells.
  fn trade_buttons(
    &self,
    frame: &mut UiFrame,
    origin: (i32, i32),
    visit: &TradeVisit,
    c: &Content,
  ) -> Option<Vec<(String, Rgb)>> {
    let offers = visit.list.offers();
    assert!(
      offers.len() <= TRADE_COLUMNS * TRADE_ROWS,
      "{} offers have no room in the grid",
      offers.len()
    );
    let (x0, y0) = origin;
    let mut hovered = None;
    for (index, offer) in offers.iter().enumerate() {
      let column = (index % TRADE_COLUMNS) as i32;
      let row = (index / TRADE_COLUMNS) as i32;
      let left = x0 + LEFT + column * (TRADE_BUTTON_W + TRADE_GAP);
      let top = y0 + GRID_TOP + row * TRADE_PITCH;
      let rect = UiRect::new(left, top, TRADE_BUTTON_W, TRADE_BUTTON_H);
      let sold_out = offer.sold_out();
      self.button(frame, rect, "", !sold_out);
      let y = rect.y + 1;
      let mut x = rect.x + 1;
      for stack in offer.payment(&visit.terms, c) {
        frame.push(UiPrim::Item { x, y, stack });
        x += TRADE_PAY_STEP;
      }
      let (arrow, colour) = if sold_out {
        ("X", CONFLICT)
      } else {
        ("->", TEXT)
      };
      self.label(frame, x + 2, rect.y + 5, arrow, colour, 1);
      let result_x = rect.x + TRADE_BUTTON_W - ITEM_SIZE - 1;
      frame.push(UiPrim::Item {
        x: result_x,
        y,
        stack: offer.gives().clone(),
      });
      if rect.contains(self.cursor_x, self.cursor_y) {
        hovered = Some(item_lines(offer.gives(), c));
      }
    }
    hovered
  }

  /// The offer buttons of an Enchanting Table window at `origin`: one per
  /// offer, from the top (L5525). Each shows its clue, its level
  /// requirement, and its cost (L3086, L3091). A blank offer draws a
  /// disabled button with no text (L3078). The clue is plain text, since
  /// the clue font is not built (L6181, R334).
  fn enchant_buttons(
    &self,
    frame: &mut UiFrame,
    origin: (i32, i32),
    menu: &Menu,
  ) {
    let (x0, y0) = origin;
    for index in 0..ENCHANT_OFFERS {
      let top = y0 + GRID_TOP + index as i32 * ENCHANT_BUTTON_PITCH;
      let rect =
        UiRect::new(x0 + LEFT, top, ENCHANT_BUTTON_W, ENCHANT_BUTTON_H);
      let slot = u8::try_from(index + 1).expect("an offer slot fits a u8");
      let offer = menu.enchant_offer(slot);
      self.button(frame, rect, "", offer.is_some());
      let Some(plan) = offer else {
        continue;
      };
      let (name, level) = plan.clue();
      let lines = [
        format!("{} {}", name.display_name(), level_text(level)),
        format!("Level Requirement {}", plan.offered_level()),
        cost_text(plan.slot()),
      ];
      for (line, text) in lines.iter().enumerate() {
        let y =
          rect.y + ENCHANT_TEXT_TOP + line as i32 * ENCHANT_TEXT_PITCH;
        let color = if line == 0 { TEXT } else { MUTED };
        self.label(frame, rect.x + ENCHANT_INSET, y, text, color, 1);
      }
    }
  }

  /// The top left corner of the Item Selection window (R561). The
  /// window is centred across the canvas. Its top edge is the inventory
  /// window's, which is the taller of the two, so the tabs above stay in
  /// place when the tab changes (APPROX: the spec gives no place).
  fn creative_origin(&self) -> (i32, i32) {
    let x0 = (self.canvas_w - CREATIVE_W) / 2;
    let y0 = (self.canvas_h - window_height(MenuKind::Inventory)) / 2;
    (x0, y0)
  }

  /// The two tabs of the Creative inventory, for a window whose top
  /// edge is `window_top`: Search Items, then Survival Inventory (L5547;
  /// R561). They are centred across the canvas and both windows have the
  /// same top edge (`creative_origin`), so they stay in place when the
  /// tab changes. The tab shown, `active`, is drawn disabled, as the
  /// tabs of Create World are.
  fn creative_tabs(&self, window_top: i32, active: usize) -> Vec<UiPrim> {
    let top = window_top - BUTTON_H - CREATIVE_TAB_GAP;
    let count = CREATIVE_TABS.len() as i32;
    let rects = self.button_row(top, CREATIVE_TAB_W, count);
    rects
      .into_iter()
      .zip(CREATIVE_TABS)
      .enumerate()
      .map(|(index, (rect, label))| UiPrim::Button {
        rect,
        label: label.to_string(),
        hovered: rect.contains(self.cursor_x, self.cursor_y),
        enabled: index != active,
      })
      .collect()
  }

  /// The track of the scroll bar of the Item Selection screen, beside
  /// the item area (R561).
  fn creative_track(&self) -> UiRect {
    let (x0, y0) = self.creative_origin();
    UiRect::new(
      x0 + CREATIVE_SIDE_X,
      y0 + CREATIVE_GRID_TOP,
      CREATIVE_BAR_W,
      CREATIVE_ROWS as i32 * SLOT_PITCH,
    )
  }

  /// The scroll bar of the Item Selection screen: its track, and the
  /// scroller at the place of the scroll of `list`, greyed when every
  /// row fits (L5546; R561).
  fn creative_bar(&self, frame: &mut UiFrame, list: &CreativeList) {
    let track = self.creative_track();
    frame.push(UiPrim::Fill {
      rect: track,
      argb: BAR_TRACK_ARGB,
    });
    let last = list.max_scroll();
    let span = track.h - CREATIVE_THUMB_H;
    let (offset, argb) = if last == 0 {
      (0, CREATIVE_THUMB_OFF_ARGB)
    } else {
      let offset = span * list.scroll() as i32 / last as i32;
      (offset, CREATIVE_THUMB_ARGB)
    };
    let thumb = UiRect::new(
      track.x,
      track.y + offset,
      CREATIVE_BAR_W,
      CREATIVE_THUMB_H,
    );
    frame.push(UiPrim::Fill { rect: thumb, argb });
  }

  /// Dims the world behind an in-world menu, or turns the panorama.
  fn background(&self, frame: &mut UiFrame) {
    if self.in_world {
      frame.push(UiPrim::Dim);
    } else {
      frame.push(UiPrim::Panorama {
        seconds: self.seconds,
      });
    }
  }

  /// A label whose text is centred across the canvas.
  fn centered(
    &self,
    frame: &mut UiFrame,
    y: i32,
    text: &str,
    color: Rgb,
    scale: u32,
  ) {
    let x = (self.canvas_w - text_width(text) * scale as i32) / 2;
    self.label(frame, x, y, text, color, scale);
  }

  /// A label with its top left corner at `(x, y)`.
  fn label(
    &self,
    frame: &mut UiFrame,
    x: i32,
    y: i32,
    text: &str,
    color: Rgb,
    scale: u32,
  ) {
    frame.push(UiPrim::Label {
      x,
      y,
      text: text.to_string(),
      color,
      shadow: true,
      scale,
    });
  }

  /// A button at `rect`, hovered when the cursor is over it.
  fn button(
    &self,
    frame: &mut UiFrame,
    rect: UiRect,
    label: &str,
    enabled: bool,
  ) {
    frame.push(UiPrim::Button {
      rect,
      label: label.to_string(),
      hovered: rect.contains(self.cursor_x, self.cursor_y),
      enabled,
    });
  }

  /// A slider at `rect` filled to `fraction`.
  fn slider(
    &self,
    frame: &mut UiFrame,
    rect: UiRect,
    label: String,
    fraction: f32,
  ) {
    frame.push(UiPrim::Slider {
      rect,
      label,
      fraction,
      hovered: rect.contains(self.cursor_x, self.cursor_y),
    });
  }

  /// A text box at `rect`, with the hint shown while it is empty.
  fn text_box(
    &self,
    frame: &mut UiFrame,
    rect: UiRect,
    edit: &TextEdit,
    hint: &str,
  ) {
    frame.push(UiPrim::TextField {
      rect,
      text: edit.text().to_string(),
      hint: hint.to_string(),
      focused: true,
      cursor: edit.caret(),
      selection: edit.selection(),
    });
  }

  /// The Game tab of Create World: name, mode, difficulty, commands.
  fn create_game_tab(
    &self,
    frame: &mut UiFrame,
    options: &CreateWorldOptions,
    name: &TextEdit,
  ) {
    let left = self.column_x(BUTTON_W);
    self.label(frame, left, 56, "World Name", TEXT, 1);
    let rect = UiRect::new(left, 66, BUTTON_W, BUTTON_H);
    self.text_box(frame, rect, name, "New World");
    let mode = format!("Game Mode: {}", mode_label(options.game_mode));
    let mode_rect = self.column_rect(96, 0);
    self.button(frame, mode_rect, &mode, true);
    let difficulty =
      format!("Difficulty: {}", difficulty_label(options.difficulty));
    let difficulty_rect = self.column_rect(96, 1);
    self.button(frame, difficulty_rect, &difficulty, true);
    let commands =
      format!("Allow Commands: {}", on_off(options.commands_allowed));
    let commands_rect = self.column_rect(96, 2);
    self.button(frame, commands_rect, &commands, true);
  }

  /// The World tab of Create World: the seed (blank means random), the
  /// world type, and in a superflat world its preset (R665).
  fn create_land_tab(
    &self,
    frame: &mut UiFrame,
    options: &CreateWorldOptions,
    seed: &TextEdit,
  ) {
    let left = self.column_x(BUTTON_W);
    let label = "Seed for the world generator";
    self.label(frame, left, 56, label, TEXT, 1);
    let rect = UiRect::new(left, 66, BUTTON_W, BUTTON_H);
    self.text_box(frame, rect, seed, "Random");
    let world_type = format!("World Type: {}", options.world_type.name());
    self.button(frame, self.column_rect(96, 0), &world_type, true);
    if let Some(preset) = options.world_type.flat() {
      let preset = format!("Preset: {}", preset.name);
      self.button(frame, self.column_rect(96, 1), &preset, true);
    }
  }

  /// A dialog: a panel with lines of text, then a stack of buttons.
  ///
  /// # Panics
  ///
  /// When `buttons` is empty.
  fn dialog(&self, lines: &[&str], buttons: &[&str]) -> UiFrame {
    assert!(!buttons.is_empty(), "a dialog has at least one button");
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    let lines_h = lines.len() as i32 * LINE_H;
    let buttons_h = buttons.len() as i32 * BUTTON_STEP - BUTTON_GAP;
    let height = DIALOG_PAD + lines_h + DIALOG_GAP + buttons_h + DIALOG_PAD;
    let top = (self.canvas_h - height) / 2;
    let panel = UiRect::new(self.column_x(DIALOG_W), top, DIALOG_W, height);
    frame.push(UiPrim::Panel { rect: panel });
    for (index, line) in lines.iter().enumerate() {
      let y = top + DIALOG_PAD + index as i32 * LINE_H;
      self.centered(&mut frame, y, line, TEXT, 1);
    }
    let buttons_top = top + DIALOG_PAD + lines_h + DIALOG_GAP;
    for (index, label) in buttons.iter().enumerate() {
      let rect = self.column_rect(buttons_top, index as i32);
      self.button(&mut frame, rect, label, true);
    }
    frame
  }

  /// The left edge that centres a column of `width` units.
  fn column_x(&self, width: i32) -> i32 {
    (self.canvas_w - width) / 2
  }

  /// The top of a column of `count` buttons, centred vertically.
  fn column_top(&self, count: i32) -> i32 {
    (self.canvas_h - (count * BUTTON_STEP - BUTTON_GAP)) / 2
  }

  /// The rectangle of the `index`-th button of a centred column that
  /// starts at `top`.
  fn column_rect(&self, top: i32, index: i32) -> UiRect {
    let y = top + index * BUTTON_STEP;
    UiRect::new(self.column_x(BUTTON_W), y, BUTTON_W, BUTTON_H)
  }

  /// `count` buttons of `width` side by side, centred, starting at `top`.
  fn button_row(&self, top: i32, width: i32, count: i32) -> Vec<UiRect> {
    let total = count * width + (count - 1) * BUTTON_GAP;
    let left = (self.canvas_w - total) / 2;
    (0..count)
      .map(|index| {
        let x = left + index * (width + BUTTON_GAP);
        UiRect::new(x, top, width, BUTTON_H)
      })
      .collect()
  }
}

/// The fill of a slider: `part / span`, clamped to 0 to 1.
fn fraction(part: f32, span: f32) -> f32 {
  (part / span).clamp(0.0, 1.0)
}

/// The fill of a gauge: `part / whole`, or 0 when nothing is due.
///
/// A furnace with no recipe or no fuel has a `whole` of 0, and its
/// gauge stays empty.
fn ratio(part: u32, whole: u32) -> f32 {
  if whole == 0 {
    0.0
  } else {
    fraction(part as f32, whole as f32)
  }
}

/// How many rows of `pitch` units fit in `space` units.
///
/// # Panics
///
/// When `space` is negative, which the minimum canvas rules out.
fn rows_in(space: i32, pitch: i32) -> usize {
  usize::try_from(space / pitch).expect("the canvas holds a list")
}

/// The height of a container window of `kind`.
fn window_height(kind: MenuKind) -> i32 {
  hotbar_top(kind) + WINDOW_BOTTOM
}

/// The top of the main inventory rows in a window of `kind`.
fn main_top(kind: MenuKind) -> i32 {
  match kind {
    MenuKind::Chest { rows } => {
      GRID_TOP + SLOT_PITCH * i32::from(rows) + CHEST_GAP
    }
    MenuKind::Barrel | MenuKind::Provisions | MenuKind::ShulkerBox => {
      GRID_TOP + SLOT_PITCH * i32::from(CHEST_ROWS) + CHEST_GAP
    }
    MenuKind::Dispenser | MenuKind::Dropper | MenuKind::Crafter => {
      GRID_TOP + SLOT_PITCH * GRID_BLOCK_SIDE as i32 + CHEST_GAP
    }
    MenuKind::Hopper => GRID_TOP + SLOT_PITCH + CHEST_GAP,
    MenuKind::Stonecutter => {
      GRID_TOP + SLOT_PITCH * STONECUT_ROWS as i32 + STONECUT_GAP
    }
    MenuKind::EnchantingTable => ENCHANT_MAIN_TOP,
    MenuKind::Trading => TRADE_MAIN_TOP,
    _ => MAIN_TOP,
  }
}

/// The place of recipe button `index` of a Stonecutter window, from the
/// window's corner: four across, one row under the next (R113).
///
/// # Panics
///
/// When `index` is past the rows the window holds. The largest option
/// list of the table fits, and a test asserts it.
fn stonecutter_cell(index: usize) -> (i32, i32) {
  let row = index / STONECUT_COLUMNS;
  let column = index % STONECUT_COLUMNS;
  assert!(
    row < STONECUT_ROWS,
    "option {index} has no room, a Stonecutter holds {} options",
    STONECUT_ROWS * STONECUT_COLUMNS
  );
  let x = STONECUT_GRID_X + column as i32 * SLOT_PITCH;
  let y = GRID_TOP + row as i32 * SLOT_PITCH;
  (x, y)
}

/// The top of the hotbar in a window of `kind`.
fn hotbar_top(kind: MenuKind) -> i32 {
  main_top(kind) + HOTBAR_GAP
}

/// The title above a window of `kind`, or none for the inventory, for the
/// Stonecutter, which L5531 gives no title, and for the Trading window,
/// whose title comes from its villager (`trade_title`). The Item
/// Selection screen draws its own title (`creative`; R561).
fn container_title(kind: MenuKind) -> Option<&'static str> {
  match kind {
    MenuKind::Inventory
    | MenuKind::Stonecutter
    | MenuKind::Trading
    | MenuKind::Creative => None,
    MenuKind::Crafting => Some("Crafting"),
    MenuKind::BrewingStand => Some("Brewing Stand"),
    MenuKind::Furnace(station) => Some(match station {
      CookingStation::Furnace => "Furnace",
      CookingStation::BlastFurnace => "Blast Furnace",
      CookingStation::Smoker => "Smoker",
    }),
    MenuKind::Chest { rows } => Some(if rows > CHEST_ROWS {
      "Large Chest"
    } else {
      "Chest"
    }),
    MenuKind::Barrel => Some("Barrel"),
    MenuKind::Provisions => Some("Provisions"),
    MenuKind::ShulkerBox => Some("Shulker Box"),
    MenuKind::EnchantingTable => Some("Enchant"),
    MenuKind::Dispenser => Some("Dispenser"),
    MenuKind::Dropper => Some("Dropper"),
    MenuKind::Crafter => Some("Crafter"),
    MenuKind::Hopper => Some("Item Hopper"),
    MenuKind::Anvil => Some("Repair & Name"),
    MenuKind::SmithingTable => Some("Upgrade Gear"),
    MenuKind::Grindstone => Some("Repair & Disenchant"),
    MenuKind::CartographyTable => Some("Cartography Table"),
    MenuKind::WingLoom => Some("Wing Loom"),
    MenuKind::Loom => Some("Loom"),
  }
}

/// The title of a Trading window: the profession, a dash, and the level
/// name, as "Armorer - Novice" (L5539). The profession's name is its
/// spec name, which the Debug form gives.
fn trade_title(list: &TradeList) -> String {
  format!("{:?} - {}", list.profession(), level_name(list.level()))
}

/// The tooltip of an item (L2393, R590): its name in the colour of its
/// rarity (L2371), then what a potion or a tipped arrow does (R628), then
/// the layers of a banner or a shield from the lowest up, a line each and in
/// grey (R652), and last its enchantments, or those that a book holds, in
/// the order of L4890, curses in red and the others in grey. The documents
/// give an enchantment no say in the colour of the name. The Super Ender
/// Pearl names Infinity in the same way, though no enchantment lies on the
/// stack (the owner: "It is enchanted with infinity"; R693). A suspicious
/// stew has its name alone: nothing on it tells its effect in survival
/// (suspicious stew document, 4, which is newer than L2393; R596).
fn item_lines(stack: &ItemStack, c: &Content) -> Vec<(String, Rgb)> {
  let def = stack.def(c);
  let mut lines = vec![(stack.shown_name(c), def.rarity.color())];
  if let Some(form) = PotionForm::of_item(def.kind) {
    let effects = stack.potion_effects();
    lines.extend(effects.iter().map(|fx| effect_line(fx, form)));
  }
  if let Some(arms) = stack.arms {
    lines.extend(arms.layers().map(|layer| (layer.describe(), MUTED)));
  }
  for enchantment in Enchantment::TOOLTIP_ORDER {
    let level = stack.level_of(enchantment);
    if level > 0 {
      let color = if enchantment.is_curse() {
        CURSE
      } else {
        MUTED
      };
      lines.push((enchant_text(enchantment, level), color));
    }
  }
  if stack.is_super_pearl(c) {
    lines.push((enchant_text(Enchantment::Infinity, 1), MUTED));
  }
  lines
}

/// An enchantment at `level` as a tooltip has it: the name, and the level
/// as a numeral unless the enchantment has only one (R590).
pub(crate) fn enchant_text(enchantment: Enchantment, level: u8) -> String {
  let name = enchantment.display_name();
  if enchantment.max_level() == 1 {
    return name.to_string();
  }
  format!("{name} {}", level_text(level))
}

/// What one effect of a potion item of `form` does, as "Speed II (1:30)":
/// its name, its level from II on, and how long it lasts in minutes and
/// seconds, which a cloud and an arrow make shorter (potion spec, Forms).
/// An effect that acts at once has no time. What harms is red (the owner:
/// "potions still need to have their contents shown"; the form is APPROX,
/// R628).
fn effect_line(fx: &PotionEffect, form: PotionForm) -> (String, Rgb) {
  let mut text = fx.effect.display_name().to_string();
  if fx.amplifier > 0 {
    text = format!("{text} {}", level_text(fx.amplifier + 1));
  }
  if !fx.is_instant() {
    let ticks = Dose::scaled_ticks(fx.ticks, form.duration_scale());
    let seconds = ticks / TICKS_PER_SECOND;
    text = format!("{text} ({}:{:02})", seconds / 60, seconds % 60);
  }
  let harms = fx.effect.category() == EffectCategory::Harmful;
  (text, if harms { CURSE } else { MUTED })
}

/// Adds the effects of the suspicious stew under the cursor, each with its
/// duration, to the tooltip on top of `frame` (suspicious stew document, 4;
/// R596). The game calls it for a player in Creative mode, and for no
/// other: the layouts draw no more than the name.
///
/// APPROX: the document lists them "in the creative inventory"; here it is
/// every screen with slots of a Creative player. The goods of an offer lie
/// in no slot, so they stay a secret in every mode. The form, as in
/// "Night Vision (5 s)", is our own; the 7 ticks of Saturation are 0.35 s.
pub(crate) fn tell_stews(frame: &mut UiFrame) {
  let hovered = frame.prims.iter().find_map(|prim| match prim {
    UiPrim::Slot {
      stack: Some(stack),
      hovered: true,
      ..
    } => Some(stack),
    _ => None,
  });
  let Some(stew) = hovered else {
    return;
  };
  let told: Vec<(String, Rgb)> = stew
    .stew_effects
    .iter()
    .map(|&(effect, ticks)| {
      let seconds = f64::from(ticks) / f64::from(TICKS_PER_SECOND);
      (format!("{} ({seconds} s)", effect.display_name()), MUTED)
    })
    .collect();
  if let Some(UiPrim::Tooltip { lines, .. }) = frame.prims.last_mut() {
    lines.extend(told);
  }
}

/// The level of a clue as a Roman numeral from I to X, and as digits
/// above that (APPROX: the spec gives no numeral form; own text, R334).
fn level_text(level: u8) -> String {
  const NUMERALS: [&str; 10] =
    ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
  match usize::from(level) {
    1..=10 => NUMERALS[usize::from(level) - 1].to_string(),
    _ => level.to_string(),
  }
}

/// The cost of an offer in levels and in Lapis Lazuli, both `slot`
/// (L3086). The singular is "1 level and 1 Lapis" (APPROX: the spec
/// names "1 Enchantment Level" (L5525); the wording is own, R334).
fn cost_text(slot: u8) -> String {
  let plural = if slot == 1 { "" } else { "s" };
  format!("{slot} level{plural} and {slot} Lapis")
}

/// The top left corner of the crafting grid in a window of `kind`, and
/// the grid's width in cells (R113).
///
/// # Panics
///
/// When `kind` has no crafting grid.
fn grid_origin(kind: MenuKind) -> (usize, i32, i32) {
  match kind {
    MenuKind::Inventory => (2, 98, GRID_TOP),
    MenuKind::Crafting => (3, 30, GRID_TOP),
    _ => panic!("a menu of this kind has no crafting grid"),
  }
}

/// The place of a player slot in a window: hotbar, main, armor, the
/// off-hand, or that of the Super Ender Pearl, given the rows of the window.
///
/// # Panics
///
/// When `index` is above 41, the slot of the pearl.
fn player_offset(index: usize, main: i32, hotbar: i32) -> (i32, i32) {
  match index {
    0..=8 => (LEFT + index as i32 * SLOT_PITCH, hotbar),
    9..=35 => {
      let storage = index - 9;
      let column = (storage % ROW_SLOTS) as i32;
      let row = (storage / ROW_SLOTS) as i32;
      (LEFT + column * SLOT_PITCH, main + row * SLOT_PITCH)
    }
    36..=39 => (LEFT, ARMOR_TOP + (index - 36) as i32 * SLOT_PITCH),
    40 => (OFFHAND_X, OFFHAND_Y),
    41 => (PEARL_X, OFFHAND_Y),
    _ => panic!("the player inventory has slots 0 to 41, not {index}"),
  }
}

/// The place of `slot` in a window of `kind`, from the window's corner.
///
/// # Panics
///
/// When `slot` is not a slot of a menu of `kind`. Slots from
/// `Menu::slots` always are.
fn slot_offset(kind: MenuKind, slot: SlotRef) -> (i32, i32) {
  match slot {
    SlotRef::Player(index) => {
      player_offset(index, main_top(kind), hotbar_top(kind))
    }
    SlotRef::Grid(cell) => {
      let (width, x, y) = grid_origin(kind);
      let column = (cell % width) as i32;
      let row = (cell / width) as i32;
      (x + column * SLOT_PITCH, y + row * SLOT_PITCH)
    }
    SlotRef::GridResult => match kind {
      MenuKind::Inventory => (154, 28),
      MenuKind::Crafting => (124, 35),
      _ => panic!("a menu of this kind has no crafting result"),
    },
    SlotRef::Container { index, .. }
      if matches!(
        kind,
        MenuKind::Dispenser | MenuKind::Dropper | MenuKind::Crafter
      ) =>
    {
      let column = (index % GRID_BLOCK_SIDE) as i32;
      let row = (index / GRID_BLOCK_SIDE) as i32;
      (
        BLOCK_GRID_X + column * SLOT_PITCH,
        GRID_TOP + row * SLOT_PITCH,
      )
    }
    SlotRef::Container { index, .. } if kind == MenuKind::Hopper => {
      (HOPPER_X + index as i32 * SLOT_PITCH, GRID_TOP)
    }
    SlotRef::Container { target, index } => {
      let rows = target * usize::from(CHEST_ROWS) + index / ROW_SLOTS;
      let column = (index % ROW_SLOTS) as i32;
      (
        LEFT + column * SLOT_PITCH,
        GRID_TOP + rows as i32 * SLOT_PITCH,
      )
    }
    SlotRef::FurnaceInput => (56, 17),
    SlotRef::FurnaceFuel => (56, 53),
    SlotRef::FurnaceOutput => (116, 35),
    SlotRef::BrewBottle(index) => BREW_BOTTLE_OFFSETS[index],
    SlotRef::BrewIngredient => BREW_INGREDIENT_OFFSET,
    SlotRef::BrewFuel => BREW_FUEL_OFFSET,
    SlotRef::StonecutterInput => (STONECUT_INPUT_X, STONECUT_INPUT_Y),
    SlotRef::StonecutterOutput => (STONECUT_OUTPUT_X, STONECUT_OUTPUT_Y),
    SlotRef::EnchantItem => (LEFT, ENCHANT_SLOT_Y),
    SlotRef::EnchantLapis => (LEFT + SLOT_PITCH, ENCHANT_SLOT_Y),
    SlotRef::AnvilLeft => (ANVIL_LEFT_X, ANVIL_SLOT_Y),
    SlotRef::AnvilRight => (ANVIL_RIGHT_X, ANVIL_SLOT_Y),
    SlotRef::AnvilResult => (ANVIL_RESULT_X, ANVIL_SLOT_Y),
    SlotRef::SmithTemplate => (SMITH_TEMPLATE_X, SMITH_SLOT_Y),
    SlotRef::SmithBase => (SMITH_BASE_X, SMITH_SLOT_Y),
    SlotRef::SmithAddition => (SMITH_ADDITION_X, SMITH_SLOT_Y),
    SlotRef::SmithResult => (SMITH_RESULT_X, SMITH_SLOT_Y),
    SlotRef::GrindTop => (GRIND_INPUT_X, GRIND_TOP_Y),
    SlotRef::GrindBottom => (GRIND_INPUT_X, GRIND_BOTTOM_Y),
    SlotRef::GrindResult => (GRIND_RESULT_X, GRIND_RESULT_Y),
    SlotRef::CartMap => (CART_MAP_X, CART_MAP_Y),
    SlotRef::CartOther => (CART_MAP_X, CART_OTHER_Y),
    SlotRef::CartResult => (CART_RESULT_X, CART_RESULT_Y),
    SlotRef::LoomFruit => LOOM_FRUIT_OFFSET,
    SlotRef::LoomWings => LOOM_WINGS_OFFSET,
    SlotRef::WeaveBanner => weave::WEAVE_BANNER_OFFSET,
    SlotRef::WeaveDye => weave::WEAVE_DYE_OFFSET,
    SlotRef::WeavePattern => weave::WEAVE_PATTERN_OFFSET,
    SlotRef::WeaveResult => weave::WEAVE_RESULT_OFFSET,
  }
}

/// The Wing Loom block entity behind a Wing Loom menu (R601).
///
/// # Panics
///
/// When the menu has no block or its block holds no loom.
fn loom_of<'e>(menu: &Menu, e: &'e BlockEntities) -> &'e WingLoom {
  let pos = menu
    .targets
    .first()
    .copied()
    .expect("a wing loom menu names its block");
  match e.get(pos) {
    Some(BlockEntity::WingLoom(loom)) => loom,
    _ => panic!("a wing loom menu needs its wing loom entity"),
  }
}

/// The brewing stand block entity behind a brewing stand menu (R402).
///
/// # Panics
///
/// When the menu has no block or its block holds no brewing stand.
fn brewing_of<'e>(menu: &Menu, e: &'e BlockEntities) -> &'e BrewingStand {
  let pos = menu
    .targets
    .first()
    .copied()
    .expect("a brewing stand menu names its block");
  match e.get(pos) {
    Some(BlockEntity::BrewingStand(stand)) => stand,
    _ => panic!("a brewing stand menu needs its brewing stand entity"),
  }
}

/// The furnace block entity behind a furnace menu.
///
/// # Panics
///
/// When the menu has no block or its block holds no furnace.
fn furnace_of<'e>(menu: &Menu, e: &'e BlockEntities) -> &'e Furnace {
  let pos = menu
    .targets
    .first()
    .copied()
    .expect("a furnace menu names its block");
  match e.get(pos) {
    Some(BlockEntity::Furnace(furnace)) => furnace,
    _ => panic!("a furnace menu needs its furnace block entity"),
  }
}

/// The title of an action in the key bind list: its name with each
/// word capitalised, such as "Walk Forward".
fn action_label(action: Action) -> String {
  action
    .name()
    .split('_')
    .map(capitalise)
    .collect::<Vec<String>>()
    .join(" ")
}

/// `word` with its first letter in upper case.
fn capitalise(word: &str) -> String {
  let mut chars = word.chars();
  match chars.next() {
    Some(first) => first.to_uppercase().chain(chars).collect(),
    None => String::new(),
  }
}

/// The name of a game mode as the screens show it.
pub(crate) fn mode_label(mode: GameMode) -> &'static str {
  match mode {
    GameMode::Survival => "Survival",
    GameMode::Creative => "Creative",
    GameMode::Adventure => "Adventure",
    GameMode::Spectator => "Spectator",
  }
}

/// The name of a main hand as the Skin menu shows it (R211).
fn hand_label(hand: MainHand) -> &'static str {
  match hand {
    MainHand::Right => "Right",
    MainHand::Left => "Left",
  }
}

/// The name of a difficulty as the screens show it.
pub(crate) fn difficulty_label(difficulty: Difficulty) -> &'static str {
  match difficulty {
    Difficulty::Peaceful => "Peaceful",
    Difficulty::Easy => "Easy",
    Difficulty::Normal => "Normal",
    Difficulty::Hard => "Hard",
  }
}

/// `ON` or `OFF` for a check.
fn on_off(flag: bool) -> &'static str {
  if flag {
    "ON"
  } else {
    "OFF"
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::chat::Chat;
  use crate::text_edit::MAX_FIELD_CHARS;

  /// An empty edit box.
  fn blank() -> TextEdit {
    TextEdit::new("", MAX_FIELD_CHARS)
  }

  /// The name and seed boxes of `options`, as the Create World screen
  /// builds them.
  fn boxes(options: &CreateWorldOptions) -> (TextEdit, TextEdit) {
    (
      TextEdit::new(&options.name, MAX_FIELD_CHARS),
      TextEdit::new(&options.seed_text, MAX_FIELD_CHARS),
    )
  }
  use haiku_content::{
    FoodKind, PotionBase, PotionTier, PotionType, Profession, Rarity,
    StatusEffect, TradeSwitches, VillagerType,
  };
  use haiku_core::EntityId;
  use haiku_content::{BlockKind, ItemKind, RockKind, ToolKind, ToolMaterial};
  use haiku_core::{BlockPos, Rng};
  use haiku_items::{ClickAction, Container, TradeTerms};

  #[test]
  fn loading_bar_fills_in_proportion_to_the_progress() {
    let fill_width = |share: f32| {
      let frame = layout().loading("Building terrain...", share, None);
      frame
        .prims
        .iter()
        .filter_map(|prim| match prim {
          UiPrim::Fill { rect, argb } if *argb == BAR_FILL_ARGB => {
            Some(rect.w)
          }
          _ => None,
        })
        .sum::<i32>()
    };
    assert_eq!(fill_width(0.0), 0);
    assert_eq!(fill_width(0.5), BAR_W / 2);
    assert_eq!(fill_width(1.0), BAR_W);
    assert_eq!(fill_width(2.0), BAR_W, "progress above one is one");
  }

  #[test]
  fn r618_the_cover_of_a_sleep_is_its_colour_and_a_line() {
    let whole = UiRect::new(0, 0, 320, 240);
    for (over, line) in [
      (Rgb::from_hex(0x000000), 0xFF1A_1A1A),
      (Rgb::from_hex(0xFFFFFF), 0xFFE6_E6E6),
    ] {
      let cover = UiPrim::Fill {
        rect: whole,
        argb: OPAQUE | over.to_u32(),
      };
      let prims =
        |share: f32| layout().loading("no words", share, Some(over)).prims;
      assert_eq!(prims(0.0), [cover.clone()]);
      let half = UiPrim::Fill {
        rect: UiRect::new(0, 239, 160, 1),
        argb: line,
      };
      assert_eq!(prims(0.5), [cover, half]);
    }
  }

  /// A layout for a 320 by 240 canvas, out of a world.
  fn layout() -> ScreenLayout {
    ScreenLayout::new((320, 240), (0, 0), false, 0.0)
  }

  /// The label and enabled flag of every button, in draw order.
  fn buttons(frame: &UiFrame) -> Vec<(String, bool)> {
    frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Button { label, enabled, .. } => {
          Some((label.clone(), *enabled))
        }
        _ => None,
      })
      .collect()
  }

  /// Whether the button called `name` is drawn enabled.
  fn enabled(frame: &UiFrame, name: &str) -> bool {
    let found = buttons(frame).into_iter().find(|(label, _)| label == name);
    match found {
      Some((_, enabled)) => enabled,
      None => panic!("no button called {name}"),
    }
  }

  /// The slot count of a frame.
  fn slots(frame: &UiFrame) -> usize {
    frame
      .prims
      .iter()
      .filter(|prim| matches!(prim, UiPrim::Slot { .. }))
      .count()
  }

  #[test]
  #[should_panic(expected = "below 320x240")]
  fn spec_12_1_1_a_canvas_below_320_by_240_panics() {
    ScreenLayout::new((319, 240), (0, 0), false, 0.0);
  }

  #[test]
  fn spec_12_2_2_title_has_a_panorama_and_three_buttons() {
    let frame = layout().title("Hello", "v1");
    assert_eq!(frame.prims[0], UiPrim::Panorama { seconds: 0.0 });
    let names: Vec<String> =
      buttons(&frame).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["Singleplayer", "Options...", "Quit Game"]);
  }

  #[test]
  fn spec_12_3_1_in_world_menus_dim_the_background() {
    let world = ScreenLayout::new((320, 240), (0, 0), true, 0.0);
    let frame = world.pause();
    assert_eq!(frame.prims[0], UiPrim::Dim);
  }

  #[test]
  fn r572_the_mode_button_of_world_options_needs_permission() {
    let options = |layout: ScreenLayout, may: bool| {
      layout.world_options(Difficulty::Easy, GameMode::Survival, may)
    };
    assert!(enabled(&options(layout(), true), "Game Mode: Survival"));
    let closed = options(layout(), false);
    assert!(!enabled(&closed, "Game Mode: Survival"));
    assert!(enabled(&closed, "Difficulty: Easy"));
    assert!(enabled(&closed, "Done"));
    // With the cursor on the button a tooltip says why it is disabled.
    let rect = closed
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Button { rect, .. } => Some(*rect),
        _ => None,
      })
      .nth(1)
      .expect("the Game Mode button is the second");
    let cursor = (rect.x + 1, rect.y + 1);
    let over = ScreenLayout::new((320, 240), cursor, true, 0.0);
    let tip = |frame: &UiFrame| {
      frame.prims.iter().any(|p| matches!(p, UiPrim::Tooltip { .. }))
    };
    assert!(tip(&options(over, false)));
    assert!(!tip(&options(over, true)));
    assert!(!tip(&closed), "the cursor is elsewhere");
  }

  /// The row of a world with the name `name`, in a folder of that name.
  fn world_row(name: &str) -> (String, Vec<String>) {
    (name.to_string(), vec![name.to_string()])
  }

  #[test]
  fn r606_a_half_black_ground_lies_behind_every_place_of_the_list() {
    let worlds: Vec<(String, Vec<String>)> =
      (0..40).map(|n| world_row(&format!("w{n}"))).collect();
    for canvas in [(320, 240), (427, 240), (480, 270), (1920, 1080)] {
      let screen = ScreenLayout::new(canvas, (0, 0), false, 0.0);
      let list = |count: usize| {
        screen.select_world(&blank(), Some(1), 0, &worlds[..count])
      };
      let (full, empty) = (list(40), list(0));
      let ground = |frame: &UiFrame| {
        let found = frame.prims.iter().position(|prim| {
          matches!(prim, UiPrim::Fill { argb: 0x8000_0000, .. })
        });
        let at = found.expect("a ground of half black");
        match &frame.prims[at] {
          UiPrim::Fill { rect, .. } => (at, *rect),
          other => panic!("a fill was found, not {other:?}"),
        }
      };
      let (at, area) = ground(&full);
      assert_eq!(ground(&empty).1, area, "also with no world");
      let visible = screen.world_rows_visible();
      assert!(visible >= 3, "three rows fit the smallest canvas");
      let mut below = area.y;
      let mut rows = 0;
      for (index, prim) in full.prims.iter().enumerate() {
        let UiPrim::ListRow { rect, picture, .. } = prim else {
          continue;
        };
        assert!(index > at, "the ground is under the rows");
        assert!(rect.y > below, "a gap lies above each row");
        below = rect.y + rect.h;
        assert!(rect.x > area.x && rect.x + rect.w < area.x + area.w);
        assert!(rect.x >= 0 && rect.x + rect.w <= canvas.0);
        assert_eq!(picture.w * 9, picture.h * 16, "16 to 9");
        for (x, y) in [
          (picture.x, picture.y),
          (picture.x + picture.w - 1, picture.y + picture.h - 1),
        ] {
          assert!(rect.contains(x, y), "the picture is in its row");
        }
        // The click finds the row by its new place.
        let middle = (rect.x + rect.w / 2, rect.y + rect.h / 2);
        assert_eq!(full.row_at(middle.0, middle.1), Some(rows));
        assert_eq!(full.row_at(rect.x, rect.y - 1), None, "the gap");
        rows += 1;
      }
      assert_eq!(rows, visible);
      assert!(below < area.y + area.h, "the last place is on it too");
      let clear = full.prims.iter().all(|prim| match prim {
        UiPrim::Button { rect, .. } => rect.y >= area.y + area.h,
        UiPrim::TextField { rect, .. } => rect.y + rect.h <= area.y,
        _ => true,
      });
      assert!(clear, "the search box and the buttons are clear of it");
    }
  }

  #[test]
  fn spec_12_2_3_edit_and_delete_need_a_selection() {
    let rows = vec![world_row("World")];
    let none = layout().select_world(&blank(), None, 0, &rows);
    assert!(!enabled(&none, "Edit"));
    assert!(!enabled(&none, "Delete"));
    assert!(enabled(&none, "Create New World"));
    let picked = layout().select_world(&blank(), Some(0), 0, &rows);
    assert!(enabled(&picked, "Edit"));
    assert!(enabled(&picked, "Play Selected World"));
  }

  #[test]
  fn spec_12_2_3_scroll_skips_the_rows_above_the_window() {
    let rows: Vec<(String, Vec<String>)> =
      (0..10).map(|n| world_row(&format!("row {n}"))).collect();
    let screen = layout();
    let frame = screen.select_world(&blank(), None, 4, &rows);
    let shown: Vec<String> = frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::ListRow { lines, .. } => Some(lines[0].clone()),
        _ => None,
      })
      .collect();
    assert_eq!(shown.len(), screen.world_rows_visible());
    assert_eq!(shown[0], "row 4");
  }

  #[test]
  fn r550_edit_world_shows_the_details_and_counts_what_does_not_fit() {
    let texts = |details: &[String]| -> Vec<String> {
      layout()
        .edit_world(&blank(), details)
        .prims
        .iter()
        .filter_map(|prim| match prim {
          UiPrim::Label { text, .. } => Some(text.clone()),
          _ => None,
        })
        .collect()
    };
    let few = vec!["Created: today".to_string()];
    assert!(texts(&few).contains(&few[0]));
    let many: Vec<String> = (0..100).map(|n| format!("line {n}")).collect();
    let shown = texts(&many);
    let kept = shown.iter().filter(|t| t.starts_with("line ")).count();
    let rest = format!("... and {} more", 100 - kept);
    assert!(kept > 0 && shown.contains(&rest), "{shown:?}");
  }

  #[test]
  fn spec_12_2_4_create_world_shows_the_game_tab_fields() {
    let options = CreateWorldOptions::defaults();
    let (name, seed) = boxes(&options);
    let frame = layout().create_world(&options, 0, &name, &seed);
    let names: Vec<String> =
      buttons(&frame).into_iter().map(|(name, _)| name).collect();
    assert!(names.contains(&"Game Mode: Survival".to_string()));
    assert!(names.contains(&"Difficulty: Normal".to_string()));
    assert!(names.contains(&"Allow Commands: OFF".to_string()));
  }

  #[test]
  fn r665_create_world_names_the_type_and_the_preset() {
    let names = |options: &CreateWorldOptions| -> Vec<String> {
      let (name, seed) = boxes(options);
      let frame = layout().create_world(options, 1, &name, &seed);
      buttons(&frame).into_iter().map(|(name, _)| name).collect()
    };
    let mut options = CreateWorldOptions::defaults();
    let ends = ["Create New World", "Cancel"];
    let normal = names(&options);
    assert_eq!(normal[2], "World Type: Normal");
    assert_eq!(normal[3..], ends);
    options.toggle_flat();
    let flat = names(&options);
    assert_eq!(flat[2], "World Type: Superflat");
    assert_eq!(flat[3], "Preset: Classic Flat");
    assert_eq!(flat[4..], ends);
  }

  #[test]
  #[should_panic(expected = "tabs 0 and 1")]
  fn spec_12_2_4_create_world_has_no_third_tab() {
    let options = CreateWorldOptions::defaults();
    let (name, seed) = boxes(&options);
    layout().create_world(&options, 2, &name, &seed);
  }

  #[test]
  fn spec_12_9_4_fov_slider_at_70_sits_at_half() {
    let frame = layout().options(&Settings::defaults(), None, 4);
    let found = frame.prims.iter().find_map(|prim| match prim {
      UiPrim::Slider {
        label, fraction, ..
      } if label == "FOV: 70" => Some(*fraction),
      _ => None,
    });
    assert_eq!(found, Some(0.5));
  }

  #[test]
  fn issue_fov_effects_slider_at_default_sits_at_the_right_end() {
    let frame = layout().options(&Settings::defaults(), None, 4);
    let found = frame.prims.iter().find_map(|prim| match prim {
      UiPrim::Slider {
        label, fraction, ..
      } if label == "FOV Effects: 100%" => Some(*fraction),
      _ => None,
    });
    assert_eq!(found, Some(1.0));
  }

  #[test]
  fn issue_simulation_distance_slider_sits_at_the_default() {
    let frame = layout().options(&Settings::defaults(), None, 4);
    let found = frame.prims.iter().find_map(|prim| match prim {
      UiPrim::Slider {
        label, fraction, ..
      } if label == "Simulation Distance: 12" => Some(*fraction),
      _ => None,
    });
    // (12 - 2) / (32 - 2) is a third of the width.
    let expected = 10.0_f32 / 30.0;
    let sits = found.is_some_and(|f| (f - expected).abs() < 1e-6);
    assert!(sits, "the slider sits at a third: {found:?}");
  }

  #[test]
  fn issue_simulation_distance_slider_is_the_fourth_slider() {
    // The slider index picks the handler in game.rs, so the order of the
    // sliders is part of the contract: GUI scale stays on the last arm.
    let frame = layout().options(&Settings::defaults(), None, 4);
    let labels: Vec<String> = frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Slider { label, .. } => Some(label.clone()),
        _ => None,
      })
      .collect();
    assert_eq!(labels[2], "Render Distance: 12");
    assert_eq!(labels[3], "Simulation Distance: 12");
    assert_eq!(labels[4], "GUI Scale: Auto");
  }

  #[test]
  fn spec_12_1_1_gui_scale_auto_sits_at_zero() {
    let frame = layout().options(&Settings::defaults(), None, 4);
    let found = frame.prims.iter().find_map(|prim| match prim {
      UiPrim::Slider {
        label, fraction, ..
      } if label == "GUI Scale: Auto" => Some(*fraction),
      _ => None,
    });
    assert_eq!(found, Some(0.0));
  }

  #[test]
  fn spec_12_9_difficulty_shows_only_in_a_world() {
    let title = layout().options(&Settings::defaults(), None, 4);
    let no_difficulty = buttons(&title)
      .iter()
      .all(|(name, _)| !name.starts_with("Difficulty"));
    assert!(no_difficulty);
    let world =
      layout().options(&Settings::defaults(), Some(Difficulty::Hard), 4);
    assert!(enabled(&world, "Difficulty: Hard"));
  }

  #[test]
  fn spec_12_3_2_death_buttons_wait_for_the_delay() {
    let early = layout().death(10, 0, "Slain");
    assert!(!enabled(&early, "Respawn"));
    let ready = layout().death(10, DEATH_DELAY_TICKS, "Slain");
    assert!(enabled(&ready, "Respawn"));
    assert!(enabled(&ready, "Title Screen"));
  }

  #[test]
  #[should_panic(expected = "past the suggestions")]
  fn spec_12_7_chat_highlight_must_be_a_suggestion() {
    let place = ChatPlace::new((320, 240), 1, 1);
    layout().chat(&place, Vec::new(), ("/t", 2, None), &[], Some(0));
  }

  #[test]
  fn r592_no_line_lies_under_the_suggestions() {
    let place = ChatPlace::new((320, 240), 1, 1);
    let mut chat = Chat::new();
    for i in 0..5 {
      chat.push_line(i.to_string(), true);
    }
    let names: Vec<(String, Rgb)> =
      ["/a ", "/b "].map(|name| (name.to_string(), TEXT)).to_vec();
    let lines = |suggestions: &[(String, Rgb)]| -> Vec<String> {
      let rows = place.rows(&chat, true);
      let input = ("/", 1, None);
      let frame = layout().chat(&place, rows, input, suggestions, None);
      let row_text = |prim: UiPrim| match prim {
        UiPrim::ChatRow(row) => Some(row.text),
        _ => None,
      };
      frame.prims.into_iter().filter_map(row_text).collect()
    };
    assert_eq!(lines(&[]), ["0", "1", "2", "3", "4"]);
    assert_eq!(lines(&names), ["0", "1", "2"], "two make room");
  }

  #[test]
  fn r592_the_highlighted_suggestion_is_among_those_that_fit() {
    // The input line begins at 240 - 62 - 12 = 166, so 16 rows fit.
    let place = ChatPlace::new((320, 240), 1, 1);
    let names: Vec<(String, Rgb)> =
      (0..19).map(|i| (format!("/{i}"), TEXT)).collect();
    let popup = |highlight: Option<usize>| {
      let input = ("/", 1, None);
      let frame =
        layout().chat(&place, Vec::new(), input, &names, highlight);
      let mut shown = Vec::new();
      for prim in &frame.prims {
        if let UiPrim::Label { text, y, .. } = prim {
          shown.push((text.clone(), *y));
        }
      }
      shown
    };
    let shown = popup(None);
    assert_eq!(shown.len(), 16);
    assert_eq!(shown[0], ("/0".to_string(), 7));
    assert_eq!(shown[15], ("/15".to_string(), 157), "over the input line");
    assert_eq!(popup(Some(3)), shown);
    let last = popup(Some(18));
    assert_eq!(last[0], ("/3".to_string(), 7));
    assert_eq!(last[15], ("/18".to_string(), 157));
  }

  #[test]
  fn spec_12_9_4_clashing_keys_are_drawn_red() {
    let mut bindings = KeyBindings::new();
    bindings.set(Action::SwapOffHand, Some(Key::Q));
    let settings = Settings::defaults();
    let frame = layout().controls(&settings, &bindings, 10, None);
    let red = frame.prims.iter().any(|prim| {
      matches!(prim, UiPrim::Label { text, color, .. }
        if text == "Q" && *color == CONFLICT)
    });
    assert!(red);
  }

  #[test]
  fn spec_12_4_inventory_draws_one_slot_per_menu_slot() {
    let content = Content::get();
    let menu = Menu::inventory();
    let inv = PlayerInventory::new();
    let e = BlockEntities::new();
    let frame = layout().container(&menu, &inv, &e, content);
    assert_eq!(slots(&frame), menu.slots().len());
    assert_eq!(menu.slots().len(), 47);
  }

  #[test]
  fn r569_a_container_screen_has_a_window_of_its_kind_before_its_slots() {
    let content = Content::get();
    let menu = Menu::inventory();
    let inv = PlayerInventory::new();
    let e = BlockEntities::new();
    let frame = layout().container(&menu, &inv, &e, content);
    let window = frame
      .prims
      .iter()
      .position(|prim| matches!(prim, UiPrim::Window { .. }))
      .expect("the screen has a window");
    // The window is centred on the 320 by 240 canvas, as the panel was.
    let rect = UiRect::new((320 - 176) / 2, (240 - 167) / 2, 176, 167);
    let expected = UiPrim::Window {
      rect,
      kind: MenuKind::Inventory,
    };
    assert_eq!(frame.prims[window], expected);
    let first_slot = frame
      .prims
      .iter()
      .position(|prim| matches!(prim, UiPrim::Slot { .. }))
      .expect("the screen has slots");
    assert!(window < first_slot, "the slots are laid into the window");
    // The window stands in the place of the panel of the screen.
    let panels = frame
      .prims
      .iter()
      .filter(|prim| matches!(prim, UiPrim::Panel { .. }))
      .count();
    assert_eq!(panels, 0);
  }

  #[test]
  fn spec_12_4_large_chest_draws_54_container_slots() {
    let content = Content::get();
    let left = BlockPos::new(0, 0, 0);
    let right = BlockPos::new(2, 0, 0);
    let mut e = BlockEntities::new();
    e.insert(left, BlockEntity::Chest(Container::new(27)));
    e.insert(right, BlockEntity::Chest(Container::new(27)));
    let menu = Menu::chest(vec![left, right]);
    assert_eq!(menu.kind, MenuKind::Chest { rows: 6 });
    let inv = PlayerInventory::new();
    let frame = layout().container(&menu, &inv, &e, content);
    assert_eq!(slots(&frame), 54 + 36);
    // The window names the rows of the chest, for its picture (R569).
    let named = frame.prims.iter().any(|prim| {
      matches!(prim, UiPrim::Window { kind, .. } if *kind == menu.kind)
    });
    assert!(named, "the window does not name the large chest");
  }

  #[test]
  fn spec_12_4_empty_furnace_has_empty_gauges() {
    let content = Content::get();
    let pos = BlockPos::new(0, 0, 0);
    let mut e = BlockEntities::new();
    let furnace = Furnace::new(CookingStation::Furnace);
    e.insert(pos, BlockEntity::Furnace(Box::new(furnace)));
    let menu = Menu::furnace(CookingStation::Furnace, pos);
    let inv = PlayerInventory::new();
    let frame = layout().container(&menu, &inv, &e, content);
    let arrow = frame.prims.iter().find_map(|prim| match prim {
      UiPrim::FurnaceArrow { fraction, .. } => Some(*fraction),
      _ => None,
    });
    let flame = frame.prims.iter().find_map(|prim| match prim {
      UiPrim::FurnaceFlame { fraction, .. } => Some(*fraction),
      _ => None,
    });
    assert_eq!(arrow, Some(0.0));
    assert_eq!(flame, Some(0.0));
  }

  #[test]
  fn spec_12_4_player_slots_follow_the_inventory_grid() {
    let inventory = MenuKind::Inventory;
    let hotbar_first = slot_offset(inventory, SlotRef::Player(0));
    assert_eq!(hotbar_first, (8, 142));
    let main_first = slot_offset(inventory, SlotRef::Player(9));
    assert_eq!(main_first, (8, 84));
    let head = slot_offset(inventory, SlotRef::Player(36));
    assert_eq!(head, (8, 8));
    let offhand = slot_offset(inventory, SlotRef::Player(40));
    assert_eq!(offhand, (77, 62));
    let pearl = slot_offset(inventory, SlotRef::Player(41));
    assert_eq!(pearl, (95, 62), "right beside it (R694)");
  }

  #[test]
  fn r694_the_place_of_the_pearl_is_told_before_its_slot() {
    let c = Content::get();
    let e = BlockEntities::new();
    let inv = PlayerInventory::new();
    let frame = layout().container(&Menu::inventory(), &inv, &e, c);
    let (x, y) = ((320 - 176) / 2 + 95, (240 - 167) / 2 + 62);
    let at = frame.prims.iter().position(|prim| {
      matches!(prim, UiPrim::PearlPlace { .. })
    });
    let at = at.expect("the inventory has it");
    assert_eq!(frame.prims[at], UiPrim::PearlPlace { x, y });
    let slot = UiPrim::Slot {
      x,
      y,
      stack: None,
      hovered: false,
    };
    assert_eq!(frame.prims[at + 1], slot);
    // The slot touches none of the others: each is 18 by 18 with its cell.
    let places: Vec<(i32, i32)> = frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Slot { x, y, .. } => Some((*x, *y)),
        _ => None,
      })
      .collect();
    for (a, b) in places.iter().filter(|place| **place != (x, y)) {
      let apart = (a - x).abs() >= SLOT_PITCH || (b - y).abs() >= SLOT_PITCH;
      assert!(apart, "the slot at ({a}, {b})");
    }
    // No other window has the place.
    let table = Menu::crafting_table();
    let frame = layout().container(&table, &inv, &e, c);
    let has = |prim: &UiPrim| matches!(prim, UiPrim::PearlPlace { .. });
    assert!(!frame.prims.iter().any(has));
  }

  #[test]
  fn r693_the_super_ender_pearl_says_infinity_under_its_name() {
    let c = Content::get();
    let pearl = ItemStack::of(ItemKind::SuperEnderPearl, 1, c);
    let name = "Super Ender Pearl".to_string();
    let wanted = vec![
      (name, haiku_content::Rarity::Epic.color()),
      ("Infinity".to_string(), MUTED),
    ];
    assert_eq!(tooltip_of(pearl), wanted);
    let plain = ItemStack::of(ItemKind::EnderPearl, 1, c);
    assert_eq!(tooltip_of(plain).len(), 1);
  }

  #[test]
  fn spec_12_4_large_chest_second_half_starts_at_row_three() {
    let kind = MenuKind::Chest { rows: 6 };
    let slot = SlotRef::Container {
      target: 1,
      index: 0,
    };
    assert_eq!(slot_offset(kind, slot), (8, 18 + 3 * 18));
    assert_eq!(window_height(kind), 221);
  }

  #[test]
  fn spec_12_4_inventory_window_is_176_by_167() {
    assert_eq!(window_height(MenuKind::Inventory), 167);
    assert_eq!(window_height(MenuKind::Crafting), 167);
  }

  /// The item of the stone that a Stonecutter input is tested with.
  fn stone() -> ItemKind {
    ItemKind::Block(BlockKind::Rock(RockKind::Stone))
  }

  /// A Stonecutter menu whose input holds one `item`, moved there from
  /// the player's first hotbar slot by two clicks.
  fn stonecutter_with(
    item: ItemKind,
  ) -> (Menu, PlayerInventory, BlockEntities) {
    let c = Content::get();
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(0) = Some(ItemStack::of(item, 1, c));
    let mut e = BlockEntities::new();
    let mut menu = Menu::stonecutter();
    let mut rng = Rng::new(0);
    let pick = ClickAction::Primary(SlotRef::Player(0));
    menu.click(pick, &mut inv, &mut e, c, &mut rng);
    let place = ClickAction::Primary(SlotRef::StonecutterInput);
    menu.click(place, &mut inv, &mut e, c, &mut rng);
    (menu, inv, e)
  }

  /// The rectangles of the buttons of `frame`, in draw order.
  fn button_rects(frame: &UiFrame) -> Vec<UiRect> {
    frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Button { rect, .. } => Some(*rect),
        _ => None,
      })
      .collect()
  }

  /// The top left corner of a Stonecutter window on a 320 by 240 canvas.
  fn stonecutter_origin() -> (i32, i32) {
    let x0 = (320 - WINDOW_W) / 2;
    let y0 = (240 - window_height(MenuKind::Stonecutter)) / 2;
    (x0, y0)
  }

  #[test]
  fn stonecutter_draws_one_button_per_option_in_table_order() {
    let c = Content::get();
    let (menu, inv, e) = stonecutter_with(stone());
    let frame = layout().container(&menu, &inv, &e, c);
    let stone_id = c.items.id(stone());
    let options = c.stonecutting_options(stone_id);
    assert_eq!(button_rects(&frame).len(), options.len());
    let icons: Vec<ItemStack> = frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Item { stack, .. } => Some(stack.clone()),
        _ => None,
      })
      .collect();
    assert_eq!(icons.len(), options.len());
    for (icon, option) in icons.iter().zip(options.iter()) {
      assert_eq!(icon.item, option.result);
      assert_eq!(icon.count, option.count);
    }
  }

  #[test]
  fn stonecutter_buttons_are_four_across_and_fill_rows_down() {
    let c = Content::get();
    let (menu, inv, e) = stonecutter_with(stone());
    let frame = layout().container(&menu, &inv, &e, c);
    let rects = button_rects(&frame);
    let (x0, y0) = stonecutter_origin();
    let first = (x0 + STONECUT_GRID_X, y0 + GRID_TOP);
    assert_eq!((rects[0].x, rects[0].y), first);
    let fourth = (first.0 + 3 * SLOT_PITCH, first.1);
    assert_eq!((rects[3].x, rects[3].y), fourth);
    let fifth = (first.0, first.1 + SLOT_PITCH);
    assert_eq!((rects[4].x, rects[4].y), fifth);
  }

  #[test]
  fn stonecutter_with_no_input_draws_no_button() {
    let c = Content::get();
    let menu = Menu::stonecutter();
    let inv = PlayerInventory::new();
    let e = BlockEntities::new();
    let frame = layout().container(&menu, &inv, &e, c);
    assert!(button_rects(&frame).is_empty());
  }

  #[test]
  fn stonecutter_window_holds_the_largest_option_list() {
    let c = Content::get();
    let largest = c
      .stonecutting
      .all()
      .iter()
      .map(|recipe| c.stonecutting_options(recipe.input).len())
      .max()
      .expect("the table lists conversions");
    let capacity = STONECUT_COLUMNS * STONECUT_ROWS;
    assert!(
      largest <= capacity,
      "the largest list has {largest} options, the window holds {capacity}"
    );
    assert_eq!(largest, 17, "the Deepslate list (L2882) has 17 options");
    let deepslate = ItemKind::Block(BlockKind::Rock(RockKind::Deepslate));
    let (menu, inv, e) = stonecutter_with(deepslate);
    let frame = layout().container(&menu, &inv, &e, c);
    assert_eq!(button_rects(&frame).len(), largest);
  }

  #[test]
  fn the_chosen_recipe_is_highlighted_and_only_it() {
    let c = Content::get();
    let (mut menu, mut inv, mut e) = stonecutter_with(stone());
    let mut rng = Rng::new(0);
    let choose = ClickAction::Choose { index: 1 };
    menu.click(choose, &mut inv, &mut e, c, &mut rng);
    let frame = layout().container(&menu, &inv, &e, c);
    let highlights: Vec<UiRect> = frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Fill { rect, argb } if *argb == HIGHLIGHT_ARGB => {
          Some(*rect)
        }
        _ => None,
      })
      .collect();
    assert_eq!(highlights.len(), 1);
    let (x0, y0) = stonecutter_origin();
    let inner = (x0 + STONECUT_GRID_X + SLOT_PITCH + 1, y0 + GRID_TOP + 1);
    assert_eq!((highlights[0].x, highlights[0].y), inner);
  }

  /// An Enchanting Table with an iron sword in its item slot, moved there
  /// from the player's first hotbar slot, and 15 shelves counted.
  fn enchanting_with_sword() -> (Menu, PlayerInventory, BlockEntities) {
    let c = Content::get();
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(0) = Some(ItemStack::of(sword, 1, c));
    let mut e = BlockEntities::new();
    let mut menu = Menu::enchanting(15, 1);
    let mut rng = Rng::new(0);
    let pick = ClickAction::Primary(SlotRef::Player(0));
    menu.click(pick, &mut inv, &mut e, c, &mut rng);
    let place = ClickAction::Primary(SlotRef::EnchantItem);
    menu.click(place, &mut inv, &mut e, c, &mut rng);
    (menu, inv, e)
  }

  /// The top left corner of an Enchanting Table window on a 320 by 240
  /// canvas.
  fn enchant_origin() -> (i32, i32) {
    let x0 = (320 - WINDOW_W) / 2;
    let y0 = (240 - window_height(MenuKind::EnchantingTable)) / 2;
    (x0, y0)
  }

  /// The text of every label of `frame`, in draw order.
  fn label_texts(frame: &UiFrame) -> Vec<String> {
    frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Label { text, .. } => Some(text.clone()),
        _ => None,
      })
      .collect()
  }

  #[test]
  fn r334_the_three_enchant_buttons_lie_inside_the_window() {
    let c = Content::get();
    let (menu, inv, e) = enchanting_with_sword();
    let frame = layout().container(&menu, &inv, &e, c);
    let rects = button_rects(&frame);
    assert_eq!(rects.len(), ENCHANT_OFFERS);
    let (x0, y0) = enchant_origin();
    let height = window_height(MenuKind::EnchantingTable);
    for rect in rects {
      assert!(
        rect.x >= x0 && rect.x + rect.w <= x0 + WINDOW_W,
        "a button lies across the window's edge"
      );
      assert!(
        rect.y >= y0 && rect.y + rect.h <= y0 + height,
        "a button lies past the window's top or bottom"
      );
    }
  }

  #[test]
  fn r334_enchant_buttons_stack_from_the_top_of_the_window() {
    let c = Content::get();
    let (menu, inv, e) = enchanting_with_sword();
    let frame = layout().container(&menu, &inv, &e, c);
    let rects = button_rects(&frame);
    let (x0, y0) = enchant_origin();
    let first = (x0 + LEFT, y0 + GRID_TOP);
    assert_eq!((rects[0].x, rects[0].y), first);
    let second = (first.0, first.1 + ENCHANT_BUTTON_PITCH);
    assert_eq!((rects[1].x, rects[1].y), second);
    let third = (first.0, first.1 + 2 * ENCHANT_BUTTON_PITCH);
    assert_eq!((rects[2].x, rects[2].y), third);
  }

  #[test]
  fn r334_the_item_and_lapis_slots_sit_under_the_buttons() {
    let c = Content::get();
    let (menu, inv, e) = enchanting_with_sword();
    let frame = layout().container(&menu, &inv, &e, c);
    let slots: Vec<(i32, i32)> = frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Slot { x, y, .. } => Some((*x, *y)),
        _ => None,
      })
      .collect();
    let (x0, y0) = enchant_origin();
    let item = (x0 + LEFT, y0 + ENCHANT_SLOT_Y);
    assert_eq!(slots[0], item, "the item slot is first");
    let lapis = (x0 + LEFT + SLOT_PITCH, y0 + ENCHANT_SLOT_Y);
    assert_eq!(slots[1], lapis, "the Lapis slot is second");
  }

  #[test]
  fn r334_the_enchanting_table_window_fits_the_smallest_canvas() {
    assert!(window_height(MenuKind::EnchantingTable) <= MIN_CANVAS_H);
  }

  #[test]
  fn r334_a_blank_table_draws_three_disabled_buttons_and_no_offer_text() {
    let c = Content::get();
    let menu = Menu::enchanting(15, 1);
    let inv = PlayerInventory::new();
    let e = BlockEntities::new();
    let frame = layout().container(&menu, &inv, &e, c);
    let drawn = buttons(&frame);
    assert_eq!(drawn.len(), ENCHANT_OFFERS);
    assert!(
      drawn.iter().all(|(_, enabled)| !enabled),
      "a blank offer is disabled"
    );
    let titles = vec!["Enchant".to_string()];
    assert_eq!(label_texts(&frame), titles, "only the title is drawn");
  }

  #[test]
  fn r334_each_offer_shows_its_clue_its_requirement_and_its_cost() {
    let c = Content::get();
    let (menu, inv, e) = enchanting_with_sword();
    let frame = layout().container(&menu, &inv, &e, c);
    let drawn = buttons(&frame);
    assert!(drawn.iter().all(|(_, enabled)| *enabled), "all are shown");
    let texts = label_texts(&frame);
    for slot in 1..=3_u8 {
      let plan = menu.enchant_offer(slot).expect("an offer is shown");
      let (name, level) = plan.clue();
      let clue = format!("{} {}", name.display_name(), level_text(level));
      assert!(texts.contains(&clue), "offer {slot} shows its clue");
      let level_line = format!("Level Requirement {}", plan.offered_level());
      assert!(texts.contains(&level_line), "offer {slot} shows its level");
      let cost = cost_text(slot);
      assert!(texts.contains(&cost), "offer {slot} shows its cost");
    }
  }

  #[test]
  fn r334_levels_read_as_numerals_and_the_cost_names_both_stacks() {
    assert_eq!(level_text(1), "I");
    assert_eq!(level_text(4), "IV");
    assert_eq!(level_text(10), "X");
    assert_eq!(level_text(11), "11");
    assert_eq!(cost_text(1), "1 level and 1 Lapis");
    assert_eq!(cost_text(3), "3 levels and 3 Lapis");
  }

  /// The Options screen opens the Skin menu, which names the default
  /// main hand (R211, own test).
  #[test]
  fn r211_options_has_skin_and_skin_names_the_right_hand() {
    let settings = Settings::defaults();
    let options = layout().options(&settings, None, 4);
    assert!(enabled(&options, "Skin..."));
    let skin = layout().skin(&settings);
    assert!(enabled(&skin, "Main Hand: Right"));
  }

  #[test]
  fn r586_the_video_settings_show_vsync_and_the_limit() {
    let mut settings = Settings::defaults();
    let options = layout().options(&settings, None, 4);
    assert!(enabled(&options, "Video Settings..."));
    let slider = |frame: &UiFrame| {
      frame.prims.iter().find_map(|prim| match prim {
        UiPrim::Slider {
          label, fraction, ..
        } => Some((label.clone(), *fraction)),
        _ => None,
      })
    };
    let video = layout().video(&settings);
    assert!(enabled(&video, "VSync: ON"));
    assert!(enabled(&video, "Done"));
    let (label, fraction) = slider(&video).expect("a slider");
    assert_eq!(label, "Max Framerate: 120 fps");
    assert!((fraction - 0.44).abs() < 1e-6, "110 of 250: {fraction}");
    settings.vsync = false;
    settings.max_framerate = 260;
    let video = layout().video(&settings);
    assert!(enabled(&video, "VSync: OFF"));
    let most = Some(("Max Framerate: Unlimited".to_string(), 1.0));
    assert_eq!(slider(&video), most);
  }

  #[test]
  fn r597_the_video_settings_have_the_switch_of_the_lingering_icons() {
    let mut settings = Settings::defaults();
    let label = "Lingering effect indicator";
    assert!(enabled(&layout().video(&settings), &format!("{label}: ON")));
    settings.lingering_effects = false;
    let off = layout().video(&settings);
    assert!(enabled(&off, &format!("{label}: OFF")));
    assert!(text_width(&format!("{label}: OFF")) <= BUTTON_W);
  }

  #[test]
  fn r308_a_hopper_window_puts_its_five_slots_in_one_row() {
    let row: Vec<(i32, i32)> = (0..5)
      .map(|index| {
        let slot = SlotRef::Container { target: 0, index };
        slot_offset(MenuKind::Hopper, slot)
      })
      .collect();
    let ys: Vec<i32> = row.iter().map(|&(_, y)| y).collect();
    assert!(ys.iter().all(|&y| y == ys[0]), "one row");
    for pair in row.windows(2) {
      assert_eq!(pair[1].0 - pair[0].0, SLOT_PITCH, "18 apart");
    }
    assert_eq!(row[0].0, HOPPER_X);
    let title = container_title(MenuKind::Hopper);
    assert_eq!(title, Some("Item Hopper"), "L5522");
    assert!(main_top(MenuKind::Hopper) < main_top(MenuKind::Crafter));
  }

  #[test]
  fn r402_the_brewing_stand_screen_is_titled_and_has_two_gauges() {
    // [L5516] The title is the block name; [L5520] lists the screen.
    let content = Content::get();
    let title = container_title(MenuKind::BrewingStand);
    assert_eq!(title, Some("Brewing Stand"));
    let pos = BlockPos::new(0, 0, 0);
    let mut e = BlockEntities::new();
    let mut stand = BrewingStand::new();
    stand.fuel_uses = FUEL_USES_PER_POWDER / 2;
    e.insert(pos, BlockEntity::BrewingStand(Box::new(stand)));
    let menu = Menu::brewing_stand(pos);
    let inv = PlayerInventory::new();
    let frame = layout().container(&menu, &inv, &e, content);
    let fuel = frame.prims.iter().find_map(|prim| match prim {
      UiPrim::BrewFuel { fraction, .. } => Some(*fraction),
      _ => None,
    });
    assert_eq!(fuel, Some(0.5), "half the fuel uses are left");
    let bar = frame.prims.iter().find_map(|prim| match prim {
      UiPrim::BrewProgress { fraction, .. } => Some(*fraction),
      _ => None,
    });
    assert_eq!(bar, Some(0.0), "no brew runs");
    let drawn = label_texts(&frame).iter().any(|t| t == "Brewing Stand");
    assert!(drawn, "the screen draws its title");
    let slots = frame
      .prims
      .iter()
      .filter(|p| matches!(p, UiPrim::Slot { .. }))
      .count();
    assert_eq!(slots, 5 + 36, "three bottles, reagent, fuel, and 36");
  }

  #[test]
  fn r601_the_loom_screen_counts_the_fruit_and_fills_its_arrow() {
    let content = Content::get();
    let pos = BlockPos::new(0, 0, 0);
    let kind = ItemKind::Food(haiku_content::FoodKind::ChorusFruit);
    for (count, work_left, short, done) in [
      (0, 0, Some("0 / 32"), 0.0),
      (12, 100, Some("12 / 32"), 0.75),
      (32, 0, None, 0.0),
    ] {
      let fruit = (count > 0).then(|| ItemStack::of(kind, count, content));
      let loom = WingLoom {
        fruit,
        wings: None,
        work_left,
      };
      let mut e = BlockEntities::new();
      e.insert(pos, BlockEntity::WingLoom(Box::new(loom)));
      let menu = Menu::wing_loom(pos);
      let inv = PlayerInventory::new();
      let frame = layout().container(&menu, &inv, &e, content);
      let texts = label_texts(&frame);
      assert_eq!(texts[0], "Wing Loom", "its title");
      let counted = texts.iter().find(|t| t.ends_with(" / 32"));
      assert_eq!(counted.map(String::as_str), short);
      let arrow = frame.prims.iter().find_map(|prim| match prim {
        UiPrim::FurnaceArrow { fraction, .. } => Some(*fraction),
        _ => None,
      });
      assert_eq!(arrow, Some(done), "{count} fruit");
      assert_eq!(slots(&frame), 2 + 36, "the fruit, the wings, and 36");
    }
  }

  #[test]
  fn r601_a_page_of_a_book_fits_the_smallest_canvas() {
    let line = "m".repeat(BookText::LINE_CHARS);
    let page = vec![line.clone(); BookText::PAGE_LINES].join("\n");
    let text = format!("A Book\n---\n{page}\n---\nlast\n");
    let book = BookText::parse(&text).expect("a full page fits");
    let frame = layout().book(&book, 0, true);
    let paper = fills(&frame)[0].0;
    let mut lines = 0;
    for prim in &frame.prims {
      match prim {
        UiPrim::Label { x, y, text, .. } if *text == line => {
          let right = x + text_width(text);
          assert!(*x >= paper.x && right <= paper.x + paper.w);
          assert!(*y >= paper.y && y + BOOK_LINE_H <= paper.y + paper.h);
          lines += 1;
        }
        UiPrim::Button { rect, .. } => {
          assert!(rect.y >= paper.y + paper.h, "under the page");
          // A notice of the game takes the last 24 units.
          assert!(rect.y + rect.h <= MIN_CANVAS_H - 24);
        }
        _ => {}
      }
    }
    assert_eq!(lines, BookText::PAGE_LINES);
  }

  #[test]
  fn r601_the_reading_screen_has_its_arrows_and_the_book_to_take() {
    let book = BookText::parse("A Book\n---\none\n---\ntwo\n---\nthree\n")
      .expect("the text fits");
    let shown = |page: usize, loose: bool| {
      let frame = layout().book(&book, page, loose);
      let on: Vec<String> = buttons(&frame)
        .into_iter()
        .filter(|(_, enabled)| *enabled)
        .map(|(label, _)| label)
        .collect();
      (label_texts(&frame), on)
    };
    let (texts, on) = shown(0, true);
    assert_eq!(texts, ["A Book", "Page 1 of 3", "one"]);
    assert_eq!(on, [">", "Done", "Take the book"]);
    let (texts, on) = shown(1, false);
    assert_eq!(texts, ["A Book", "Page 2 of 3", "two"]);
    assert_eq!(on, ["<", ">", "Done"]);
    let (texts, on) = shown(2, false);
    assert_eq!(texts, ["A Book", "Page 3 of 3", "three"]);
    assert_eq!(on, ["<", "Done"]);
  }

  #[test]
  fn r400_each_furnace_screen_is_titled_with_its_block_name() {
    // [L5516] Titles come from the block name; [L5520] lists the three.
    let content = Content::get();
    let stations = [
      (CookingStation::Furnace, "Furnace"),
      (CookingStation::BlastFurnace, "Blast Furnace"),
      (CookingStation::Smoker, "Smoker"),
    ];
    for (station, name) in stations {
      let title = container_title(MenuKind::Furnace(station));
      assert_eq!(title, Some(name), "{station:?} title");
      let pos = BlockPos::new(0, 0, 0);
      let mut e = BlockEntities::new();
      let furnace = Furnace::new(station);
      e.insert(pos, BlockEntity::Furnace(Box::new(furnace)));
      let menu = Menu::furnace(station, pos);
      let inv = PlayerInventory::new();
      let frame = layout().container(&menu, &inv, &e, content);
      let drawn = label_texts(&frame).iter().any(|t| t.as_str() == name);
      assert!(drawn, "{station:?} draws its title");
    }
  }

  /// A Trading window of a villager of `profession`, with its offers drawn.
  fn trading(
    profession: Profession,
  ) -> (Menu, PlayerInventory, BlockEntities) {
    let (home, switches) = (VillagerType::Plains, TradeSwitches::default());
    let c = Content::get();
    let list =
      TradeList::new(profession, home, switches, c, &mut Rng::new(5));
    let terms = TradeTerms::new(home, switches);
    let menu = Menu::trading(EntityId(1), list, terms);
    (menu, PlayerInventory::new(), BlockEntities::new())
  }

  #[test]
  fn r431_the_trading_window_fits_the_canvas() {
    // [L5539] The offer grid and the player rows fit the 240 canvas.
    assert!(window_height(MenuKind::Trading) <= MIN_CANVAS_H);
    assert!(main_top(MenuKind::Trading) > GRID_TOP, "rows under the grid");
  }

  #[test]
  fn r431_the_trading_title_names_the_profession_and_level() {
    // [L5539] "(profession) - (level name)".
    let (menu, ..) = trading(Profession::Armorer);
    let list = menu.trade_list().expect("a trading menu");
    assert_eq!(trade_title(list), "Armorer - Novice");
  }

  #[test]
  fn r573_the_tooltip_of_an_offer_names_the_enchantments() {
    let c = Content::get();
    let book = ItemStack::of(ItemKind::EnchantedBook, 1, c)
      .with_enchants(vec![(Enchantment::Unbreaking, 3)], c);
    let name = book.def(c).display_name.to_string();
    let texts = |goods: &ItemStack| -> Vec<String> {
      item_lines(goods, c).into_iter().map(|(text, _)| text).collect()
    };
    assert_eq!(texts(&book), [name, "Unbreaking III".to_string()]);
    let stick = ItemStack::of(ItemKind::Stick, 4, c);
    assert_eq!(texts(&stick).len(), 1, "a plain item has its name only");
  }

  /// The tooltip on top of the inventory screen while the cursor lies over
  /// `stack` in the first slot of the hotbar.
  fn tooltip_of(stack: ItemStack) -> Vec<(String, Rgb)> {
    let c = Content::get();
    let menu = Menu::inventory();
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(0) = Some(stack);
    let e = BlockEntities::new();
    let first = SlotRef::Player(0);
    let index = menu.slots().iter().position(|slot| *slot == first);
    let index = index.expect("the inventory has the hotbar");
    let at = |cursor: (i32, i32)| {
      let layout = ScreenLayout::new((320, 240), cursor, true, 0.0);
      layout.container(&menu, &inv, &e, c)
    };
    let place = at((0, 0))
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Slot { x, y, .. } => Some((*x + 1, *y + 1)),
        _ => None,
      })
      .nth(index)
      .expect("each slot is drawn");
    match at(place).prims.pop() {
      Some(UiPrim::Tooltip { lines, .. }) => lines,
      other => panic!("no tooltip is on top: {other:?}"),
    }
  }

  #[test]
  fn r590_a_tooltip_lists_the_enchantments_under_the_name() {
    let c = Content::get();
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Diamond);
    let sword = ItemStack::of(kind, 1, c);
    let name = ("Diamond Sword".to_string(), TEXT);
    assert_eq!(tooltip_of(sword.clone()), vec![name.clone()]);
    let enchants = vec![
      (Enchantment::Mending, 1),
      (Enchantment::Unbreaking, 3),
      (Enchantment::CurseOfVanishing, 1),
      (Enchantment::Sharpness, 5),
    ];
    // [L4890] The curse first, then Sharpness, Unbreaking and Mending; no
    // numeral for the two that have one level.
    let wanted = vec![
      name,
      ("Curse of Vanishing".to_string(), CURSE),
      ("Sharpness V".to_string(), MUTED),
      ("Unbreaking III".to_string(), MUTED),
      ("Mending".to_string(), MUTED),
    ];
    assert_eq!(tooltip_of(sword.with_enchants(enchants, c)), wanted);
  }

  #[test]
  fn r628_the_tooltip_of_a_potion_tells_what_is_in_it() {
    let c = Content::get();
    let of = |kind: ItemKind, base: PotionBase, tier: PotionTier| {
      let potion = PotionType::new(base, tier);
      tooltip_of(ItemStack::of(kind, 1, c).with_potion(potion, c))
    };
    let line = |text: &str, colour: Rgb| (text.to_string(), colour);
    let kind = ItemKind::Potion;
    let lines = of(kind, PotionBase::Swiftness, PotionTier::Strong);
    let wanted =
      [line("Potion of Swiftness", TEXT), line("Speed II (1:30)", MUTED)];
    assert_eq!(lines, wanted);
    let lines = of(kind, PotionBase::Healing, PotionTier::Normal);
    let wanted =
      [line("Potion of Healing", TEXT), line("Instant Health", MUTED)];
    assert_eq!(lines, wanted, "it acts at once");
    // An eighth of 900 ticks is 5 seconds.
    let arrow = ItemKind::TippedArrow;
    let lines = of(arrow, PotionBase::Poison, PotionTier::Normal);
    let wanted =
      [line("Tipped Arrow of Poison", TEXT), line("Poison (0:05)", CURSE)];
    assert_eq!(lines, wanted, "what harms is red");
    let lines = of(kind, PotionBase::Water, PotionTier::Normal);
    assert_eq!(lines, [line("Water Bottle", TEXT)]);
  }

  #[test]
  fn r590_the_tooltip_of_a_book_names_what_it_holds() {
    let c = Content::get();
    let book = ItemStack::of(ItemKind::EnchantedBook, 1, c)
      .with_enchants(vec![(Enchantment::Power, 4)], c);
    // [L2374] An Enchanted Book is Rare, which gives its name a colour.
    let wanted = vec![
      ("Enchanted Book".to_string(), Rarity::Rare.color()),
      ("Power IV".to_string(), MUTED),
    ];
    assert_eq!(tooltip_of(book), wanted);
  }

  #[test]
  fn r666_the_gear_of_a_kit_shows_its_curse_and_no_other_word() {
    let c = Content::get();
    let kit = haiku_items::kit(1, c);
    let bow = kit.iter().find(|s| s.def(c).kind == ItemKind::Bow);
    let wanted = vec![
      ("Bow".to_string(), TEXT),
      ("Curse of Vanishing".to_string(), CURSE),
    ];
    assert_eq!(tooltip_of(bow.expect("a bow").clone()), wanted);
    let arrows = kit.iter().find(|s| s.def(c).kind == ItemKind::Arrow);
    let lines = tooltip_of(arrows.expect("arrows").clone());
    assert_eq!(lines, [("Arrow".to_string(), TEXT)]);
  }

  #[test]
  fn r596_the_tooltip_of_an_offer_keeps_the_effect_of_a_stew_secret() {
    // Suspicious stew document, 4: in survival nothing on the item tells
    // it. That is newer than L2393, by which R573 had named it here.
    let c = Content::get();
    let kind = ItemKind::Food(FoodKind::SuspiciousStew);
    let mut stew = ItemStack::of(kind, 1, c);
    stew.stew_effects = vec![(StatusEffect::Poison, 280)];
    let lines = item_lines(&stew, c);
    assert_eq!(lines, [("Suspicious Stew".to_string(), TEXT)]);
  }

  #[test]
  fn r596_a_told_tooltip_lists_each_effect_with_its_seconds() {
    let c = Content::get();
    let kind = ItemKind::Food(FoodKind::SuspiciousStew);
    let mut stew = ItemStack::of(kind, 1, c);
    let name = || ("Suspicious Stew".to_string(), TEXT);
    let frame_of = |stack: ItemStack, hovered: bool| {
      let mut frame = UiFrame::new();
      frame.push(UiPrim::Slot {
        x: 0,
        y: 0,
        stack: Some(stack),
        hovered,
      });
      frame.push(UiPrim::Tooltip {
        x: 8,
        y: 0,
        lines: vec![name()],
      });
      tell_stews(&mut frame);
      match frame.prims.pop() {
        Some(UiPrim::Tooltip { lines, .. }) => lines,
        other => panic!("no tooltip is on top: {other:?}"),
      }
    };
    assert_eq!(frame_of(stew.clone(), true), [name()], "only food");
    stew.stew_effects = vec![
      (StatusEffect::NightVision, 100),
      (StatusEffect::Saturation, 7),
    ];
    assert_eq!(frame_of(stew.clone(), false), [name()], "another slot");
    let told = [
      name(),
      ("Night Vision (5 s)".to_string(), MUTED),
      ("Saturation (0.35 s)".to_string(), MUTED),
    ];
    assert_eq!(frame_of(stew, true), told);
  }

  #[test]
  fn r573_the_goods_under_the_cursor_have_a_tooltip() {
    let c = Content::get();
    let (menu, inv, e) = trading(Profession::Armorer);
    let x = (320 - WINDOW_W) / 2 + LEFT + 2;
    let y =
      (240 - window_height(MenuKind::Trading)) / 2 + GRID_TOP + 2;
    let tooltips = |cursor: (i32, i32)| {
      let layout = ScreenLayout::new((320, 240), cursor, false, 0.0);
      let frame = layout.container(&menu, &inv, &e, c);
      let is_tooltip = |p: &&UiPrim| matches!(p, UiPrim::Tooltip { .. });
      frame.prims.iter().filter(is_tooltip).count()
    };
    assert_eq!(tooltips((x, y)), 1, "over the first offer");
    assert_eq!(tooltips((0, 0)), 0, "beside the window");
  }

  #[test]
  fn r431_each_offer_has_one_button_in_the_villager_order() {
    // [L5539] One button per offer, so a click's index is the offer's.
    let (menu, inv, e) = trading(Profession::Armorer);
    let frame = layout().container(&menu, &inv, &e, Content::get());
    let offers = menu.trade_list().expect("a trading menu").offers();
    assert_eq!(buttons(&frame).len(), offers.len());
  }

  #[test]
  fn r431_a_trade_button_click_is_the_offers_index() {
    // [L5539] The first button of the grid is offer 0, and the one to its
    // right is offer 1, so a click there buys offer 1.
    let (menu, inv, e) = trading(Profession::Armorer);
    let frame = layout().container(&menu, &inv, &e, Content::get());
    let x0 = (320 - WINDOW_W) / 2;
    let y0 = (240 - window_height(MenuKind::Trading)) / 2;
    let top = y0 + GRID_TOP + 2;
    assert_eq!(frame.button_at(x0 + LEFT + 2, top), Some(0));
    let right = x0 + LEFT + TRADE_BUTTON_W + TRADE_GAP + 2;
    assert_eq!(frame.button_at(right, top), Some(1));
  }

  #[test]
  fn r545_the_debug_window_has_a_row_per_option_and_a_done_button() {
    let frame = layout().debug(&DebugOptions::default());
    let labels: Vec<String> =
      buttons(&frame).into_iter().map(|(label, _)| label).collect();
    assert_eq!(
      labels,
      [
        "[ ] Target readout",
        "[ ] State information",
        "[ ] Coordinates",
        "[ ] Creature health",
        "[ ] Classic overlay",
        "Done"
      ]
    );
    assert!(label_texts(&frame).contains(&"Debug".to_string()));
  }

  #[test]
  fn r545_a_ticked_row_shows_a_cross() {
    let mut options = DebugOptions::default();
    options.set(DebugOption::Coordinates, true);
    let labels: Vec<String> = buttons(&layout().debug(&options))
      .into_iter()
      .map(|(label, _)| label)
      .collect();
    assert_eq!(labels[2], "[x] Coordinates");
    assert_eq!(labels[1], "[ ] State information");
  }

  #[test]
  fn r545_the_debug_window_fits_every_canvas_and_leaves_the_top_free() {
    for canvas in [(320, 240), (427, 240), (640, 480), (960, 540)] {
      let layout = ScreenLayout::new(canvas, (0, 0), true, 0.0);
      let frame = layout.debug(&DebugOptions::default());
      let panel = frame
        .prims
        .iter()
        .find_map(|prim| match prim {
          UiPrim::Panel { rect } => Some(*rect),
          _ => None,
        })
        .expect("the window has a panel");
      assert!(panel.x >= 0 && panel.x + panel.w <= canvas.0, "{canvas:?}");
      assert!(panel.y >= 0 && panel.y + panel.h <= canvas.1, "{canvas:?}");
      assert_eq!(panel.x + panel.w / 2, canvas.0 / 2, "{canvas:?}");
      for rect in button_rects(&frame) {
        assert!(rect.y >= panel.y && rect.y + rect.h <= panel.y + panel.h);
      }
      // The world is not dimmed, so the readout stays in view.
      assert!(!frame.prims.iter().any(|p| matches!(p, UiPrim::Dim)));
    }
  }

  #[test]
  fn r545_a_click_on_a_row_finds_its_option_index() {
    let frame = layout().debug(&DebugOptions::default());
    for (index, rect) in button_rects(&frame).iter().enumerate() {
      let (x, y) = (rect.x + rect.w / 2, rect.y + rect.h / 2);
      assert_eq!(frame.button_at(x, y), Some(index));
    }
  }

  /// The Item Selection frame of `list` on a 320 by 240 canvas in a
  /// world, with the cursor at `cursor`, over `menu` and `inv` (R561).
  fn creative_with(
    list: &CreativeList,
    cursor: (i32, i32),
    menu: &Menu,
    inv: &PlayerInventory,
  ) -> UiFrame {
    let layout = ScreenLayout::new((320, 240), cursor, true, 0.0);
    layout.creative(menu, inv, Content::get(), list, &blank(), false)
  }

  /// As `creative_with`, with nothing carried and an empty hotbar.
  fn creative_frame(list: &CreativeList, cursor: (i32, i32)) -> UiFrame {
    creative_with(list, cursor, &Menu::creative(), &PlayerInventory::new())
  }

  /// The stacks that `frame` draws without a slot, in draw order.
  fn drawn_items(frame: &UiFrame) -> Vec<ItemStack> {
    frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Item { stack, .. } => Some(stack.clone()),
        _ => None,
      })
      .collect()
  }

  /// The solid rectangles of `frame` with their colours, in draw order.
  /// An Item Selection frame has two: the track of its scroll bar, then
  /// the scroller.
  fn fills(frame: &UiFrame) -> Vec<(UiRect, u32)> {
    frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Fill { rect, argb } => Some((*rect, *argb)),
        _ => None,
      })
      .collect()
  }

  /// The centre of `rect`.
  fn centre(rect: UiRect) -> (i32, i32) {
    (rect.x + rect.w / 2, rect.y + rect.h / 2)
  }

  #[test]
  fn r561_item_selection_draws_the_hotbar_slots_and_45_cells() {
    let c = Content::get();
    let list = CreativeList::new(c, "", 0);
    let frame = creative_frame(&list, (0, 0));
    assert_eq!(slots(&frame), 9, "the hotbar row only");
    let drawn = buttons(&frame);
    assert_eq!(drawn.len(), 48, "two tabs, Destroy Item, 45 cells");
    assert_eq!(drawn[0], ("Search Items".to_string(), false));
    assert_eq!(drawn[1], ("Survival Inventory".to_string(), true));
    assert_eq!(drawn[2], ("X".to_string(), true));
    for (label, on) in &drawn[3..] {
      assert!(label.is_empty() && *on, "a cell is a bare, enabled button");
    }
    let items = drawn_items(&frame);
    assert_eq!(items.len(), 45);
    for (cell, stack) in items.iter().enumerate() {
      assert_eq!(Some(stack.item), list.item_at(cell), "cell {cell}");
      assert_eq!(stack.count, 1);
    }
    assert!(label_texts(&frame).contains(&"Item Selection".to_string()));
    let fields: Vec<(bool, String)> = frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::TextField { focused, hint, .. } => {
          Some((*focused, hint.clone()))
        }
        _ => None,
      })
      .collect();
    assert_eq!(fields, vec![(false, "Search...".to_string())]);
    assert!(!matches!(frame.prims.last(), Some(UiPrim::Tooltip { .. })));
  }

  #[test]
  fn r561_the_search_box_shows_its_text_and_its_focus() {
    let c = Content::get();
    let layout = ScreenLayout::new((320, 240), (0, 0), true, 0.0);
    let list = CreativeList::new(c, "dia", 0);
    let typed = TextEdit::new("dia", MAX_FIELD_CHARS);
    let menu = Menu::creative();
    let inv = PlayerInventory::new();
    let frame = layout.creative(&menu, &inv, c, &list, &typed, true);
    let found = frame.prims.iter().find_map(|prim| match prim {
      UiPrim::TextField {
        text,
        focused,
        cursor,
        ..
      } => Some((text.clone(), *focused, *cursor)),
      _ => None,
    });
    assert_eq!(found, Some(("dia".to_string(), true, 3)));
  }

  #[test]
  fn r561_a_short_list_draws_its_empty_cells_disabled() {
    let c = Content::get();
    let list = CreativeList::new(c, "diamond", 0);
    let listed = list.shown().len();
    assert!(listed > 0 && listed < 45, "{listed} matches");
    let frame = creative_frame(&list, (0, 0));
    let drawn = buttons(&frame);
    assert_eq!(drawn.len(), 48, "the cells stay, so the indices hold");
    for (cell, (_, on)) in drawn[3..].iter().enumerate() {
      assert_eq!(*on, cell < listed, "cell {cell}");
    }
    assert_eq!(drawn_items(&frame).len(), listed);
  }

  #[test]
  fn r561_the_scroller_is_greyed_when_every_row_fits() {
    let c = Content::get();
    let short = creative_frame(&CreativeList::new(c, "diamond", 0), (0, 0));
    let bar = fills(&short);
    assert_eq!(bar.len(), 2, "the track and the scroller");
    let (track, track_argb) = bar[0];
    let (thumb, thumb_argb) = bar[1];
    assert_eq!(track_argb, BAR_TRACK_ARGB);
    assert_eq!((track.w, track.h), (12, 90));
    assert_eq!(thumb_argb, CREATIVE_THUMB_OFF_ARGB, "greyed (L5546)");
    assert_eq!((thumb.w, thumb.h), (12, 15), "the scroller of L5546");
    assert_eq!((thumb.x, thumb.y), (track.x, track.y));
    let full = creative_frame(&CreativeList::new(c, "", 0), (0, 0));
    assert_eq!(fills(&full)[1].1, CREATIVE_THUMB_ARGB);
  }

  #[test]
  fn r561_the_scroller_follows_the_scroll() {
    let c = Content::get();
    let top = CreativeList::new(c, "", 0);
    let end = CreativeList::new(c, "", usize::MAX);
    assert!(end.scroll() > 0, "the catalogue scrolls");
    let at_top = fills(&creative_frame(&top, (0, 0)));
    let at_end = fills(&creative_frame(&end, (0, 0)));
    let track = at_top[0].0;
    assert_eq!(at_top[1].0.y, track.y);
    assert_eq!(at_end[1].0.y, track.y + track.h - 15);
  }

  #[test]
  fn r561_a_press_on_the_scroll_bar_gives_its_row() {
    let c = Content::get();
    let frame = creative_frame(&CreativeList::new(c, "", 0), (0, 0));
    let track = fills(&frame)[0].0;
    assert_eq!((track.x, track.y), (61 + 174, 36 + 32));
    let at = |x: i32, y: i32| {
      ScreenLayout::new((320, 240), (x, y), true, 0.0)
        .creative_bar_scroll(10)
    };
    let x = track.x + 1;
    assert_eq!(at(x, track.y), Some(0), "the top of the bar");
    assert_eq!(at(x, track.y + track.h / 2), Some(5), "the middle");
    assert_eq!(at(x, track.y + track.h - 1), Some(10), "the bottom");
    assert_eq!(at(x, track.y + track.h), None, "under the bar");
    assert_eq!(at(track.x - 1, track.y), None, "beside the bar");
    assert_eq!(at(0, 0), None);
    let fits = ScreenLayout::new((320, 240), (x, track.y), true, 0.0);
    assert_eq!(fits.creative_bar_scroll(0), None, "every row fits");
  }

  #[test]
  fn r561_the_item_selection_window_fits_the_smallest_canvas() {
    let c = Content::get();
    let frame = creative_frame(&CreativeList::new(c, "", 0), (0, 0));
    let panel = frame
      .prims
      .iter()
      .find_map(|prim| match prim {
        UiPrim::SolidPanel { rect } => Some(*rect),
        _ => None,
      })
      .expect("the window has a panel");
    // Centred across; the top edge is the inventory window's.
    assert_eq!(panel, UiRect::new(61, 36, 198, 151));
    let rects = button_rects(&frame);
    for rect in &rects {
      assert!(rect.x >= 0 && rect.x + rect.w <= 320, "{rect:?}");
      assert!(rect.y >= 0 && rect.y + rect.h <= 240, "{rect:?}");
    }
    // The tabs sit above the window; everything else lies inside it.
    for rect in &rects[..2] {
      assert!(rect.y + rect.h <= panel.y, "{rect:?}");
    }
    let bar = fills(&frame);
    let inner = rects[2..].iter().copied().chain(bar.iter().map(|f| f.0));
    for rect in inner {
      assert!(rect.x >= panel.x && rect.y >= panel.y, "{rect:?}");
      assert!(rect.x + rect.w <= panel.x + panel.w, "{rect:?}");
      assert!(rect.y + rect.h <= panel.y + panel.h, "{rect:?}");
    }
  }

  #[test]
  fn r561_a_press_finds_the_cell_and_the_hotbar_slot_drawn_under_it() {
    let c = Content::get();
    let frame = creative_frame(&CreativeList::new(c, "", 0), (0, 0));
    let rects = button_rects(&frame);
    for (index, rect) in rects.iter().enumerate().skip(1) {
      let (x, y) = centre(*rect);
      assert_eq!(frame.button_at(x, y), Some(index), "button {index}");
      assert_eq!(frame.slot_at(x, y), None, "no slot lies under a button");
    }
    // The tab shown is drawn disabled, so a press does not find it.
    let (x, y) = centre(rects[0]);
    assert_eq!(frame.button_at(x, y), None);
    let places: Vec<(i32, i32)> = frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Slot { x, y, .. } => Some((*x, *y)),
        _ => None,
      })
      .collect();
    for (index, (x, y)) in places.into_iter().enumerate() {
      assert_eq!(frame.slot_at(x + 8, y + 8), Some(index));
      assert_eq!(frame.button_at(x + 8, y + 8), None);
    }
  }

  #[test]
  fn r561_the_hotbar_row_shows_the_stacks_of_the_inventory() {
    let c = Content::get();
    let list = CreativeList::new(c, "", 0);
    let mut inv = PlayerInventory::new();
    let sticks = ItemStack::of(ItemKind::Stick, 7, c);
    *inv.slot_mut(3) = Some(sticks.clone());
    // A main slot is not shown on this screen.
    *inv.slot_mut(9) = Some(ItemStack::of(ItemKind::Diamond, 1, c));
    let frame = creative_with(&list, (0, 0), &Menu::creative(), &inv);
    let shown: Vec<Option<ItemStack>> = frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Slot { stack, .. } => Some(stack.clone()),
        _ => None,
      })
      .collect();
    assert_eq!(shown.len(), 9);
    for (index, stack) in shown.iter().enumerate() {
      let want = (index == 3).then(|| sticks.clone());
      assert_eq!(*stack, want, "hotbar slot {index}");
    }
  }

  #[test]
  fn r561_the_survival_tab_adds_the_two_tabs_to_the_inventory_window() {
    let c = Content::get();
    let menu = Menu::inventory();
    let inv = PlayerInventory::new();
    let e = BlockEntities::new();
    let plain = layout().container(&menu, &inv, &e, c);
    let mut tabbed = layout().survival_tab(&menu, &inv, &e, c);
    let drawn = buttons(&tabbed);
    assert_eq!(drawn.len(), 2, "the tabs are the only buttons");
    assert_eq!(drawn[0], ("Search Items".to_string(), true));
    assert_eq!(drawn[1], ("Survival Inventory".to_string(), false));
    assert_eq!(slots(&tabbed), 47, "the slots are the inventory's");
    let top = (240 - window_height(MenuKind::Inventory)) / 2;
    for rect in button_rects(&tabbed) {
      assert!(rect.y >= 0 && rect.y + rect.h <= top, "{rect:?}");
      assert!(rect.x >= 0 && rect.x + rect.w <= 320, "{rect:?}");
    }
    // The tabs are in the same place on both screens.
    let list = CreativeList::new(c, "", 0);
    let selection = button_rects(&creative_frame(&list, (0, 0)));
    assert_eq!(button_rects(&tabbed)[..], selection[..2]);
    // Without the two tabs the frame is the inventory window's.
    tabbed.prims.remove(1);
    tabbed.prims.remove(1);
    assert_eq!(tabbed, plain);
  }

  #[test]
  fn r561_a_hovered_cell_names_its_item() {
    let c = Content::get();
    let list = CreativeList::new(c, "", 0);
    let cell = button_rects(&creative_frame(&list, (0, 0)))[3];
    let frame = creative_frame(&list, centre(cell));
    let first = list.item_at(0).expect("the catalogue has items");
    let name = c.items.def(first).display_name;
    match frame.prims.last() {
      Some(UiPrim::Tooltip { lines, .. }) => {
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].0, name);
      }
      other => panic!("no tooltip is on top: {other:?}"),
    }
  }

  #[test]
  fn r561_the_destroy_slot_names_itself_and_a_carried_stack_hides_names() {
    let c = Content::get();
    let list = CreativeList::new(c, "", 0);
    let destroy = button_rects(&creative_frame(&list, (0, 0)))[2];
    let frame = creative_frame(&list, centre(destroy));
    match frame.prims.last() {
      Some(UiPrim::Tooltip { lines, .. }) => {
        assert_eq!(lines[0].0, "Destroy Item");
      }
      other => panic!("no tooltip is on top: {other:?}"),
    }
    let mut menu = Menu::creative();
    let held = ItemStack::of(ItemKind::Stick, 5, c);
    menu.cursor = Some(held.clone());
    let inv = PlayerInventory::new();
    let carrying = creative_with(&list, centre(destroy), &menu, &inv);
    let (x, y) = centre(destroy);
    let on_cursor = UiPrim::Item {
      x: x - ITEM_SIZE / 2,
      y: y - ITEM_SIZE / 2,
      stack: held,
    };
    assert_eq!(carrying.prims.last(), Some(&on_cursor));
    assert_eq!(drawn_items(&carrying).len(), 46, "45 cells and the cursor");
  }

  #[test]
  #[should_panic(expected = "is no hotbar slot of the Item Selection")]
  fn r561_item_selection_draws_no_menu_but_the_creative_one() {
    let c = Content::get();
    let list = CreativeList::new(c, "", 0);
    let inv = PlayerInventory::new();
    creative_with(&list, (0, 0), &Menu::inventory(), &inv);
  }
}
