//! HUD drawing from player state: hotbar, vitals, experience, crosshair,
//! attack indicator, status effects, chat, and debug lines (Spec 12.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ArmorMaterial, Content, EffectCategory, StatusEffect};
use haiku_core::{Rgb, GLYPH_ADVANCE};
use haiku_items::{Hand, PlayerInventory};
use haiku_player::{
  EffectInstance, GameMode, MainHand, Perspective, Player,
};

use crate::chat_line_view::ChatLineView;
use crate::gui_painter::{text_span, GuiPainter, LINE_HEIGHT};
use crate::hud_state::HudState;
use crate::pack_image::PackImage;
use crate::scene::Scene;
use crate::target_readout;
use crate::ui_sprite::UiSprite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The hotbar width in canvas units, 182 (L5563).
const HOTBAR_WIDTH: i32 = 182;

/// The hotbar height in canvas units, 22 (L5563).
const HOTBAR_HEIGHT: i32 = 22;

/// The horizontal pitch of hotbar slots, 20 (L5563).
const SLOT_PITCH: i32 = 20;

/// The inset of the first slot's icon from the bar's left edge, 3
/// (architecture section 8, own layout).
const SLOT_INSET: i32 = 3;

/// The inset of a slot's icon from the bar's top edge, 3 (architecture
/// section 8, own layout).
const ICON_INSET: i32 = 3;

/// The side of the selected slot's highlight frame, 24 (L5563).
const SELECT_FRAME: i32 = 24;

/// The height of the selected slot's highlight picture, 23 (the vanilla
/// picture is 24 by 23; the pack's picture is drawn to this size, R206).
const SELECTION_HEIGHT: i32 = 23;

/// The side of the off-hand slot background, 22 (own layout, R122).
const OFFHAND_SIDE: i32 = 22;

/// The gap from the hotbar's left edge to the off-hand slot, 29 (L5563,
/// the off-hand slot sits to the left of the bar).
const OFFHAND_GAP: i32 = 29;

/// The side of a heart, hunger, armour, and bubble icon, 9 (L5573).
const ICON_SIDE: i32 = 9;

/// The horizontal pitch of icons in a row, 8 (L5573).
const ICON_PITCH: i32 = 8;

/// The number of icons in one row, 10 (L5573).
const ROW_ICONS: i32 = 10;

/// The width of a row of ten icons in canvas units (L5573).
const ROW_WIDTH: i32 = (ROW_ICONS - 1) * ICON_PITCH + ICON_SIDE;

/// The health points one heart stands for, 2 (L5573).
const HEALTH_PER_HEART: f32 = 2.0;

/// The food points one food icon stands for, 2 (L5575).
const FOOD_PER_ICON: i32 = 2;

/// The armour points one armour icon stands for, 2 (L5574).
const ARMOR_PER_ICON: i32 = 2;

/// The food level at or below which the food icons shake (own layout,
/// R21).
const FOOD_SHAKE_LEVEL: i32 = 6;

/// The air supply that fills all bubbles, 300 ticks (L1965).
const AIR_MAX: i32 = 300;

/// The air supply one bubble stands for (own layout, R4: 300 over 10).
const AIR_PER_BUBBLE: i32 = AIR_MAX / ROW_ICONS;

/// The vertical pitch of stacked heart rows, 10 (architecture section 8,
/// own layout).
const ROW_PITCH: i32 = 10;

/// The smallest vertical pitch of stacked heart rows, 3 (L5573).
const MIN_ROW_PITCH: i32 = 3;

/// The gap between the hotbar's top edge and the experience bar's
/// bottom edge, 2 (architecture section 8, own layout).
const BAR_TOP_GAP: i32 = 2;

/// The height of the experience bar in canvas units, 5 (L5583).
const XP_BAR_HEIGHT: i32 = 5;

/// The gap between the experience bar and the heart row, 1 (architecture
/// section 8, own layout).
const ROW_GAP: i32 = 1;

/// The side of the crosshair in canvas units, 15 (L5589).
const CROSSHAIR_SIDE: i32 = 15;

/// The attack indicator bar width in canvas units, 16 (L5590).
const ATTACK_BAR_WIDTH: i32 = 16;

/// The attack indicator bar height in canvas units, 4 (L5590).
const ATTACK_BAR_HEIGHT: i32 = 4;

/// The gap from the crosshair centre to the attack indicator, 9 (own
/// layout, R21).
const ATTACK_DROP: i32 = 9;

/// The attack cooldown delay of a bare hand in ticks, 5 (own art, R21).
const BARE_HAND_DELAY: f32 = 5.0;

/// The ticks per attack speed unit: a swing waits 20 over the speed
/// (own art, R21).
const SWING_TICKS: f32 = 20.0;

/// The attack delay above which the full attack icon shows, 5 ticks
/// (L5590).
const ATTACK_ICON_DELAY: f32 = 5.0;

/// The side of a status effect icon in canvas units, 24 (L5608).
const EFFECT_SIDE: i32 = 24;

/// The pitch between status effect icons, 25 (L5608).
const EFFECT_PITCH: i32 = 25;

/// The remaining ticks at or below which an effect blinks, 200 (L5608).
const BLINK_TICKS: u32 = 200;

/// The remaining ticks at or below which an effect blinks faster, 100
/// (L5608).
const BLINK_FAST_TICKS: u32 = 100;

/// The blink period of a slow blink in ticks (own art, R122).
const BLINK_PERIOD: u32 = 10;

/// The blink period of a fast blink in ticks (own art, R21).
const BLINK_FAST_PERIOD: u32 = 5;

/// The chat window width in canvas units, 320 (L5663).
const CHAT_WIDTH: i32 = 320;

/// The chat window height when unfocused, 70 canvas units (L5663).
const CHAT_HEIGHT: i32 = 70;

/// The chat background alpha, half of 255 (L5664, 50 percent).
const CHAT_BG_ALPHA: u32 = 0x80;

/// The gap from the hotbar's top edge to the chat's bottom edge, 30
/// (own layout, R122).
const CHAT_RISE: i32 = 30;

/// The gap from the hotbar's top edge to the selected item name, 40
/// (own layout, R21).
const NAME_RISE: i32 = 40;

/// The least gap from the topmost row over the hotbar up to the top of the
/// selected item name, 13 (own layout, R572): what `NAME_RISE` leaves over
/// one row above the hearts.
const NAME_GAP: i32 = 13;

/// The margin of the debug overlay from the screen edges, 2 (own
/// layout, R21).
const DEBUG_MARGIN: i32 = 2;

/// The background alpha of a debug overlay line (own art, R21).
const DEBUG_BG: u32 = 0x80_00_00_00;

/// The heart icon mask, 9 by 9 (own art, R21).
/// The empty, half, and full heart pictures of a resource pack (R195).
const HEART_PICTURES: [UiSprite; 3] = [
  UiSprite::HeartContainer,
  UiSprite::HeartHalf,
  UiSprite::HeartFull,
];

/// The empty, half, and full armour pictures of a resource pack (R195).
const ARMOUR_PICTURES: [UiSprite; 3] = [
  UiSprite::ArmourEmpty,
  UiSprite::ArmourHalf,
  UiSprite::ArmourFull,
];

/// The empty, half, and full hunger pictures of a resource pack (R195).
const FOOD_PICTURES: [UiSprite; 3] =
  [UiSprite::FoodEmpty, UiSprite::FoodHalf, UiSprite::FoodFull];

const HEART_MASK: [&str; 9] = [
  " ##   ## ",
  "#### ####",
  "#########",
  "#########",
  "#########",
  " ####### ",
  "  #####  ",
  "   ###   ",
  "    #    ",
];

/// The armour icon mask, 9 by 9 (own art, R21).
const ARMOUR_MASK: [&str; 9] = [
  "#########",
  "#########",
  "#########",
  "#########",
  " ####### ",
  " ####### ",
  "  #####  ",
  "   ###   ",
  "    #    ",
];

/// The food icon mask, 9 by 9 (own art, R21).
const FOOD_MASK: [&str; 9] = [
  "   ###   ",
  "  #####  ",
  " ####### ",
  " ####### ",
  " ####### ",
  "  #####  ",
  "   ###   ",
  "         ",
  "         ",
];

/// The air bubble mask, 9 by 9 (own art, R21).
const BUBBLE_MASK: [&str; 9] = [
  "  #####  ",
  " #     # ",
  "#       #",
  "#       #",
  "#       #",
  "#       #",
  "#       #",
  " #     # ",
  "  #####  ",
];

/// The colour of a normal heart (own palette, R21).
const HEART_RGB: u32 = 0xDC_2A_2A;

/// The colour of a poisoned heart (own palette, R21).
const HEART_POISON_RGB: u32 = 0x5A_A8_3A;

/// The colour of a frozen heart (own palette, R21).
const HEART_FROZEN_RGB: u32 = 0xA8_E4_FF;

/// The colour of an absorption heart (own palette, R21).
const HEART_ABSORB_RGB: u32 = 0xE8_C0_40;

/// The colour of an empty heart container (own palette, R21).
const CONTAINER_RGB: u32 = 0x3A_1A_1A;

/// The colour of a full food icon (own palette, R21).
const FOOD_RGB: u32 = 0xB0_6A_2A;

/// The colour of a food icon under the Hunger effect (own palette,
/// R21).
const FOOD_HUNGER_RGB: u32 = 0x6A_8A_2A;

/// The colour of an armour icon (own palette, R21).
const ARMOUR_RGB: u32 = 0xB8_B8_B8;

/// The colour of an empty food or armour container (own palette, R21).
const EMPTY_ICON_RGB: u32 = 0x3A_3A_3A;

/// The colour of an air bubble (own palette, R21).
const BUBBLE_RGB: u32 = 0x9A_DC_FF;

/// The colour of the hotbar background (own palette, R21).
const HOTBAR_FILL: u32 = 0xA0_10_10_10;

/// The colour of the selected slot frame (own palette, R21).
/// The alpha byte of an opaque colour, for the RGB icon colours (R165).
const OPAQUE: u32 = 0xFF_00_00_00;

const SELECT_RGB: u32 = 0xFF_FF_FF_FF;

/// The colour of the experience bar track (own palette, R21).
const XP_TRACK_RGB: u32 = 0xFF_20_20_20;

/// The colour of the experience bar fill and level (L5583, green).
const XP_RGB: u32 = 0x80_FF_20;

/// The colour of the crosshair (own palette, R21).
const CROSSHAIR_RGB: u32 = 0xFF_FF_FF_FF;

/// The colour of the attack indicator track (own palette, R21).
const ATTACK_TRACK_RGB: u32 = 0xFF_40_40_40;

/// The colour of the attack indicator fill and icon (own palette, R21).
const ATTACK_FILL_RGB: u32 = 0xFF_E0_E0_E0;

/// The colour of a system chat line (own palette, R21). White, as the
/// player's lines are: the grey was too dim to read (APPROX, issue
/// chat_font).
const CHAT_SYSTEM: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The colour of a player chat line (own palette, R21).
const CHAT_PLAYER: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The text colour of the HUD, white (own palette, R21).
const WHITE: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The black of the fade and the chat background (own palette, R21).
const BLACK: Rgb = Rgb::from_hex(0x00_00_00);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// The HUD is drawn by free functions: it holds no state of its own.

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Draws the whole HUD for one frame, unless it is hidden.
///
/// Elements that depend on the game mode follow 12.5.3: vitals and the
/// experience bar show in Survival and Adventure only, and the hotbar
/// is not drawn in Spectator, which shows its own menu. `main_hand` sets
/// the side of the off-hand slot (R211).
pub(crate) fn draw(
  gui: &mut GuiPainter<'_>,
  scene: &Scene<'_>,
  hud: &HudState,
  main_hand: MainHand,
) {
  let (cw, ch) = gui.canvas();
  let player = scene.player;
  let content = scene.world.content();
  let mode = player.game_mode;
  let survival_like =
    matches!(mode, GameMode::Survival | GameMode::Adventure);
  let hb_x = (cw - HOTBAR_WIDTH) / 2;
  let hb_y = ch - HOTBAR_HEIGHT;
  if mode != GameMode::Spectator {
    hotbar(gui, hb_x, hb_y, player, main_hand);
  }
  let mut name_y = hb_y - NAME_RISE;
  if survival_like {
    experience(gui, hb_x, hb_y, player);
    let top = vitals(gui, hb_x, hb_y, scene, content);
    name_y = name_y.min(top - NAME_GAP);
  }
  if let Some((name, alpha)) = &hud.held_name {
    if mode != GameMode::Spectator {
      held_name(gui, cw, name_y, name, *alpha);
    }
  }
  if player.perspective == Perspective::FirstPerson {
    if mode != GameMode::Spectator || scene.target.is_some() {
      crosshair(gui, cw, ch);
    }
    if mode != GameMode::Spectator {
      attack_indicator(gui, cw, ch, scene, content);
    }
  }
  effects(gui, cw, player);
  chat(gui, &hud.chat, hb_y);
  debug_lines(gui, cw, &hud.debug_left, &hud.debug_right);
  // R545: what the crosshair is on, at the top centre, in every mode.
  target_readout::draw(gui, &hud.target_lines);
}

/// The hotbar: background, nine slots with their items, the selected
/// frame, and the off-hand slot when it holds an item. The off-hand slot
/// sits on the side opposite `main_hand` (R211).
fn hotbar(
  gui: &mut GuiPainter<'_>,
  hb_x: i32,
  hb_y: i32,
  player: &Player,
  main_hand: MainHand,
) {
  match gui.ui_sprite(UiSprite::Hotbar) {
    Some(image) => {
      gui.blit_fit(hb_x, hb_y, image, HOTBAR_WIDTH, HOTBAR_HEIGHT)
    }
    None => gui.fill((hb_x, hb_y, HOTBAR_WIDTH, HOTBAR_HEIGHT), HOTBAR_FILL),
  }
  let inv = &player.inventory;
  let selected = usize::from(inv.selected);
  for (i, slot) in PlayerInventory::HOTBAR.enumerate() {
    let sx = hb_x + SLOT_INSET + i as i32 * SLOT_PITCH;
    let sy = hb_y + ICON_INSET;
    if let Some(stack) = inv.slot(slot) {
      gui.item(sx, sy, stack);
    }
    if i == selected {
      let fx = sx + 8 - SELECT_FRAME / 2;
      let fy = hb_y + ICON_INSET + 8 - SELECT_FRAME / 2;
      match gui.ui_sprite(UiSprite::HotbarSelection) {
        Some(image) => {
          let (w, h) = (SELECT_FRAME, SELECTION_HEIGHT);
          let (x, y) = (sx + 8 - w / 2, hb_y + ICON_INSET + 8 - h / 2);
          gui.blit_fit(x, y, image, w, h);
        }
        None => {
          frame_outline(
            gui,
            (fx, fy, SELECT_FRAME, SELECT_FRAME),
            SELECT_RGB,
          );
        }
      }
    }
  }
  if let Some(stack) = inv.hand(Hand::Off) {
    // Own placement (R211): with the main hand on the left, the off-hand
    // slot mirrors its right-hand place about the centre of the hotbar.
    let ox = match main_hand {
      MainHand::Right => hb_x - OFFHAND_GAP,
      MainHand::Left => hb_x + HOTBAR_WIDTH + OFFHAND_GAP - OFFHAND_SIDE,
    };
    gui.fill((ox, hb_y, OFFHAND_SIDE, OFFHAND_SIDE), HOTBAR_FILL);
    gui.item(ox + 3, hb_y + 3, stack);
  }
}

/// A one-unit outline of a rectangle.
fn frame_outline(
  gui: &mut GuiPainter<'_>,
  r: (i32, i32, i32, i32),
  argb: u32,
) {
  let (x, y, w, h) = r;
  gui.fill((x, y, w, 1), argb);
  gui.fill((x, y + h - 1, w, 1), argb);
  gui.fill((x, y, 1, h), argb);
  gui.fill((x + w - 1, y, 1, h), argb);
}

/// The experience bar above the hotbar, with the level above it in
/// green when the level is above zero (12.5.4).
fn experience(
  gui: &mut GuiPainter<'_>,
  hb_x: i32,
  hb_y: i32,
  player: &Player,
) {
  let y = hb_y - BAR_TOP_GAP - XP_BAR_HEIGHT;
  match gui.ui_sprite(UiSprite::ExperienceBack) {
    Some(image) => {
      gui.blit_fit(hb_x, y, image, HOTBAR_WIDTH, XP_BAR_HEIGHT)
    }
    None => gui.fill((hb_x, y, HOTBAR_WIDTH, XP_BAR_HEIGHT), XP_TRACK_RGB),
  }
  let progress = player.experience.progress.clamp(0.0, 1.0);
  let filled = (HOTBAR_WIDTH as f32 * progress).round() as i32;
  match gui.ui_sprite(UiSprite::ExperienceFront) {
    Some(image) => {
      let (w, h) = (HOTBAR_WIDTH, XP_BAR_HEIGHT);
      gui.blit_fit_columns(hb_x, y, image, w, h, filled);
    }
    None => gui.fill((hb_x, y, filled, XP_BAR_HEIGHT), XP_RGB),
  }
  let level = player.experience.level;
  if level > 0 {
    let text = level.to_string();
    let tx = (hb_x + HOTBAR_WIDTH / 2) - text_span(&text, 1) / 2;
    gui.text(tx, y - LINE_HEIGHT, &text, Rgb::from_hex(XP_RGB), true, 1);
  }
}

/// The heart, armour, food, and air rows above the hotbar (12.5.3).
/// Returns the top of the topmost row on the left.
fn vitals(
  gui: &mut GuiPainter<'_>,
  hb_x: i32,
  hb_y: i32,
  scene: &Scene<'_>,
  content: &'static Content,
) -> i32 {
  let player = scene.player;
  let hearts_y = hb_y - BAR_TOP_GAP - XP_BAR_HEIGHT - ROW_GAP - ICON_SIDE;
  let left_x = hb_x;
  let right_x = hb_x + HOTBAR_WIDTH - ROW_WIDTH;
  let mut top = hearts(gui, left_x, hearts_y, player, scene.world.game_time);
  let armour = armour_points(player, content);
  if armour > 0 {
    // Over every row of hearts, the gold one too (L5573, L5574, R572).
    let armour_y = top - ROW_PITCH;
    top = armour_y;
    for i in 0..ROW_ICONS {
      let x = left_x + i * ICON_PITCH;
      let points = armour - i * ARMOR_PER_ICON;
      let (on, colour) = if points >= ARMOR_PER_ICON {
        (ICON_SIDE as usize, ARMOUR_RGB)
      } else if points == 1 {
        (ICON_SIDE as usize / 2, ARMOUR_RGB)
      } else {
        (0, EMPTY_ICON_RGB)
      };
      match icon_picture(gui, ARMOUR_PICTURES, on) {
        Some(image) => {
          gui.blit_fit(x, armour_y, image, ICON_SIDE, ICON_SIDE);
        }
        None => {
          sprite(gui, x, armour_y, &ARMOUR_MASK, colour, EMPTY_ICON_RGB, on);
        }
      }
    }
  }
  food(gui, right_x, hearts_y, player, scene.world.game_time);
  let air = player.body.air;
  if player.body.eyes_in_water || air < AIR_MAX {
    let per = AIR_PER_BUBBLE;
    let bubbles = ((air + per - 1) / per).clamp(0, ROW_ICONS);
    let air_y = hearts_y - ROW_PITCH;
    for i in 0..bubbles {
      let x = right_x + i * ICON_PITCH;
      let lit = ICON_SIDE as usize;
      sprite(gui, x, air_y, &BUBBLE_MASK, BUBBLE_RGB, BUBBLE_RGB, lit);
    }
  }
  top
}

/// The armour points of the worn pieces, summed (each piece's defense).
fn armour_points(player: &Player, content: &'static Content) -> i32 {
  let mut total = 0;
  for i in PlayerInventory::ARMOR {
    let Some(stack) = player.inventory.slot(i) else {
      continue;
    };
    let def = stack.def(content);
    if let Some((piece, material)) = def.armor {
      total += i32::from(ArmorMaterial::defense(material, piece));
    }
  }
  total
}

/// The hearts of the health and absorption, stacked upward by row. Returns
/// the top of the topmost row, that of the absorption hearts included.
fn hearts(
  gui: &mut GuiPainter<'_>,
  x: i32,
  y: i32,
  player: &Player,
  game_time: u64,
) -> i32 {
  let max_points = player.max_health();
  let heart_count = (max_points / HEALTH_PER_HEART).ceil() as i32;
  let rows = ((heart_count + ROW_ICONS - 1) / ROW_ICONS).max(1);
  let pitch = if rows > 2 {
    (ROW_PITCH - (rows - 2)).max(MIN_ROW_PITCH)
  } else {
    ROW_PITCH
  };
  let health = player.health;
  let poisoned = player.effects.get(StatusEffect::Poison).is_some();
  let frozen = player.body.frozen_ticks > 0;
  let full_rgb = if poisoned {
    HEART_POISON_RGB
  } else if frozen {
    HEART_FROZEN_RGB
  } else {
    HEART_RGB
  };
  let low = health <= 2.0 * HEALTH_PER_HEART;
  let shake = low && game_time.is_multiple_of(2);
  for row in 0..rows {
    let row_y = y - row * pitch + if shake { 1 } else { 0 };
    for i in 0..ROW_ICONS {
      let index = row * ROW_ICONS + i;
      if index >= heart_count {
        break;
      }
      let heart_x = x + i * ICON_PITCH;
      let points = health - index as f32 * HEALTH_PER_HEART;
      let (on, colour) = if points >= HEALTH_PER_HEART {
        (ICON_SIDE as usize, full_rgb)
      } else if points >= 1.0 {
        (ICON_SIDE as usize / 2, full_rgb)
      } else {
        (0, CONTAINER_RGB)
      };
      layered_icon(
        gui,
        (heart_x, row_y),
        (HEART_PICTURES, &HEART_MASK),
        (colour, CONTAINER_RGB),
        on,
        poisoned || frozen,
      );
    }
  }
  let mut top = y - (rows - 1) * pitch;
  let absorb = player.absorption;
  if absorb > 0.0 {
    let absorb_hearts = (absorb / HEALTH_PER_HEART).ceil() as i32;
    top -= ROW_PITCH;
    for i in 0..absorb_hearts.min(ROW_ICONS) {
      let points = absorb - i as f32 * HEALTH_PER_HEART;
      let on = if points >= HEALTH_PER_HEART {
        ICON_SIDE as usize
      } else {
        ICON_SIDE as usize / 2
      };
      let heart_x = x + i * ICON_PITCH;
      let (fill, empty) = (HEART_ABSORB_RGB, CONTAINER_RGB);
      sprite(gui, heart_x, top, &HEART_MASK, fill, empty, on);
    }
  }
  top
}

/// The food icons on the right, shaking when food is low (12.5.3).
fn food(
  gui: &mut GuiPainter<'_>,
  x: i32,
  y: i32,
  player: &Player,
  game_time: u64,
) {
  let level = player.food.level;
  let hunger = player.effects.get(StatusEffect::Hunger).is_some();
  let colour = if hunger { FOOD_HUNGER_RGB } else { FOOD_RGB };
  let shaking = player.food.saturation <= 0.0 && level <= FOOD_SHAKE_LEVEL;
  for i in 0..ROW_ICONS {
    let icon_x = x + (ROW_ICONS - 1 - i) * ICON_PITCH;
    let jitter = if shaking && (game_time + i as u64).is_multiple_of(3) {
      1
    } else {
      0
    };
    let points = level - i * FOOD_PER_ICON;
    let (on, fill) = if points >= FOOD_PER_ICON {
      (ICON_SIDE as usize, colour)
    } else if points == 1 {
      (ICON_SIDE as usize / 2, colour)
    } else {
      (0, EMPTY_ICON_RGB)
    };
    layered_icon(
      gui,
      (icon_x, y + jitter),
      (FOOD_PICTURES, &FOOD_MASK),
      (fill, EMPTY_ICON_RGB),
      on,
      hunger,
    );
  }
}

/// Draws a heart or a food icon at `at` with `lit` columns of its 9 lit
/// (12.5.3, R572).
///
/// The full and half pictures of a pack hold the lit part alone, so its
/// empty picture is drawn under them. They show the normal style only, so
/// a lit icon that is `styled` (poisoned, frozen, or under the Hunger
/// effect) is the mask of `look` in the first of `colours`. So is any icon
/// without a pack picture, with its unlit columns in the second.
fn layered_icon(
  gui: &mut GuiPainter<'_>,
  at: (i32, i32),
  look: ([UiSprite; 3], &[&str; 9]),
  colours: (u32, u32),
  lit: usize,
  styled: bool,
) {
  let (x, y) = at;
  let (pictures, mask) = look;
  if lit > 0 {
    if let Some(under) = icon_picture(gui, pictures, 0) {
      gui.blit_fit(x, y, under, ICON_SIDE, ICON_SIDE);
    }
  }
  let picture = if styled && lit > 0 {
    None
  } else {
    icon_picture(gui, pictures, lit)
  };
  match picture {
    Some(image) => gui.blit_fit(x, y, image, ICON_SIDE, ICON_SIDE),
    None => sprite(gui, x, y, mask, colours.0, colours.1, lit),
  }
}

/// The pack picture of an icon with `lit` columns of its 9 lit: the full,
/// half, or empty picture of `pictures`, which are in that order of
/// empty, half, and full. None when the pack gives that picture (R195).
fn icon_picture<'a>(
  gui: &GuiPainter<'a>,
  pictures: [UiSprite; 3],
  lit: usize,
) -> Option<&'a PackImage> {
  let [empty, half, full] = pictures;
  let sprite = if lit >= ICON_SIDE as usize {
    full
  } else if lit >= ICON_SIDE as usize / 2 {
    half
  } else {
    empty
  };
  gui.ui_sprite(sprite)
}

/// Draws a 9 by 9 mask with its first `lit` columns in `on` and the
/// rest in `off`. Clear mask pixels are not drawn.
fn sprite(
  gui: &mut GuiPainter<'_>,
  x: i32,
  y: i32,
  mask: &[&str; 9],
  on: u32,
  off: u32,
  lit: usize,
) {
  for (row, line) in mask.iter().enumerate() {
    for (col, ch) in line.chars().enumerate() {
      if ch != '#' {
        continue;
      }
      // The icon colours are RGB, so the texel is made opaque here; a
      // zero alpha byte would leave the texel as it was (blend, R165).
      let rgb = if col < lit { on } else { off };
      gui.fill((x + col as i32, y + row as i32, 1, 1), OPAQUE | rgb);
    }
  }
}

/// The selected item's name above the hotbar, with its top at `y`, faded by
/// `alpha` (12.5.2).
fn held_name(
  gui: &mut GuiPainter<'_>,
  cw: i32,
  y: i32,
  name: &str,
  alpha: f32,
) {
  if alpha <= 0.0 {
    return;
  }
  let colour = BLACK.lerp(WHITE, alpha.clamp(0.0, 1.0));
  let x = (cw - text_span(name, 1)) / 2;
  gui.text(x, y, name, colour, true, 1);
}

/// The crosshair at the screen centre (12.5.5), the pack's picture when it
/// gives one.
fn crosshair(gui: &mut GuiPainter<'_>, cw: i32, ch: i32) {
  if let Some(image) = gui.ui_sprite(UiSprite::Crosshair) {
    let x0 = (cw - CROSSHAIR_SIDE) / 2;
    let y0 = (ch - CROSSHAIR_SIDE) / 2;
    gui.blit_fit(x0, y0, image, CROSSHAIR_SIDE, CROSSHAIR_SIDE);
    return;
  }
  let x0 = (cw - CROSSHAIR_SIDE) / 2;
  let y0 = (ch - CROSSHAIR_SIDE) / 2;
  let half = CROSSHAIR_SIDE / 2;
  gui.fill((x0, y0 + half, CROSSHAIR_SIDE, 1), CROSSHAIR_RGB);
  gui.fill((x0 + half, y0, 1, CROSSHAIR_SIDE), CROSSHAIR_RGB);
}

/// The attack indicator under the crosshair: a bar while the attack
/// recharges, and a sword once it is full, a living target is in reach,
/// and the held item's delay exceeds 5 ticks (12.5.5).
fn attack_indicator(
  gui: &mut GuiPainter<'_>,
  cw: i32,
  ch: i32,
  scene: &Scene<'_>,
  content: &'static Content,
) {
  let player = scene.player;
  let strength = player.attack_strength(scene.partial_tick).clamp(0.0, 1.0);
  let x0 = (cw - ATTACK_BAR_WIDTH) / 2;
  let y = ch / 2 + ATTACK_DROP;
  if strength < 1.0 {
    gui.fill(
      (x0, y, ATTACK_BAR_WIDTH, ATTACK_BAR_HEIGHT),
      ATTACK_TRACK_RGB,
    );
    let filled = (ATTACK_BAR_WIDTH as f32 * strength).round() as i32;
    gui.fill((x0, y, filled, ATTACK_BAR_HEIGHT), ATTACK_FILL_RGB);
    return;
  }
  let reach = player.entity_reach();
  let eye = player.eye_pos();
  let to = eye + player.look() * reach;
  let living = scene.entities.raycast(eye, to).is_some_and(|t| t.living);
  let delay = held_delay(player, content);
  if living && delay > ATTACK_ICON_DELAY {
    for i in 0..ATTACK_BAR_WIDTH - 2 {
      gui.fill((x0 + i, y + i - 4, 2, 2), ATTACK_FILL_RGB);
    }
    gui.fill((x0 + 2, y + 6, 6, 2), ATTACK_FILL_RGB);
  }
}

/// The attack delay of the held item in ticks: a tool's swing period,
/// or the bare hand's.
fn held_delay(player: &Player, content: &'static Content) -> f32 {
  match player.inventory.hand(Hand::Main) {
    Some(stack) => match stack.def(content).tool {
      Some(tool) => SWING_TICKS / tool.attack_speed,
      None => BARE_HAND_DELAY,
    },
    None => BARE_HAND_DELAY,
  }
}

/// The status effect icons along the top right (12.5.9).
///
/// Beneficial effects fill the first rows, harmful and neutral ones the
/// rows after them. An effect with 200 ticks or fewer left blinks, and
/// faster in its last 100 ticks; permanent effects do not.
fn effects(gui: &mut GuiPainter<'_>, cw: i32, player: &Player) {
  let all: Vec<&EffectInstance> = player.effects.all();
  let good: Vec<&EffectInstance> = all
    .iter()
    .copied()
    .filter(|e| e.effect.category() == EffectCategory::Beneficial)
    .collect();
  let rest: Vec<&EffectInstance> = all
    .iter()
    .copied()
    .filter(|e| e.effect.category() != EffectCategory::Beneficial)
    .collect();
  let per_row = ((cw - 2 * DEBUG_MARGIN) / EFFECT_PITCH).max(1) as usize;
  let good_rows = good.len().div_ceil(per_row);
  for (k, effect) in good.iter().enumerate() {
    let row = k / per_row;
    let col = k % per_row;
    place_effect(gui, cw, effect, row, col);
  }
  for (k, effect) in rest.iter().enumerate() {
    let row = good_rows + k / per_row;
    let col = k % per_row;
    place_effect(gui, cw, effect, row, col);
  }
}

/// Draws one status effect icon at a grid cell of the top right corner.
fn place_effect(
  gui: &mut GuiPainter<'_>,
  cw: i32,
  effect: &EffectInstance,
  row: usize,
  col: usize,
) {
  let x = cw - DEBUG_MARGIN - EFFECT_SIDE - col as i32 * EFFECT_PITCH;
  let y = DEBUG_MARGIN + row as i32 * EFFECT_PITCH;
  let base = effect.effect.color();
  let lit = match effect.duration {
    Some(remaining) if remaining <= BLINK_TICKS => {
      let period = if remaining <= BLINK_FAST_TICKS {
        BLINK_FAST_PERIOD
      } else {
        BLINK_PERIOD
      };
      (remaining / period).is_multiple_of(2)
    }
    _ => true,
  };
  let fill = if lit { base } else { base.scale(0.5) };
  gui.fill(
    (x, y, EFFECT_SIDE, EFFECT_SIDE),
    0xFF_00_00_00 | fill.to_u32(),
  );
  frame_outline(
    gui,
    (x, y, EFFECT_SIDE, EFFECT_SIDE),
    0xFF_00_00_00 | base.scale(0.4).to_u32(),
  );
  let initial: String = effect_initial(effect.effect);
  let tx = x + (EFFECT_SIDE - GLYPH_ADVANCE) / 2;
  let ty = y + (EFFECT_SIDE - 7) / 2;
  gui.text(tx, ty, &initial, WHITE, true, 1);
}

/// The capital initial of an effect's display name.
fn effect_initial(effect: StatusEffect) -> String {
  match effect.display_name().chars().next() {
    Some(c) => c.to_uppercase().collect(),
    None => String::new(),
  }
}

/// The chat lines above the hotbar, wrapped to the chat width and
/// showing the newest lines that fit the unfocused height (12.7.2).
///
/// A line fades with its strip of background, and a line that has faded
/// out takes no room, so the box is gone once every line is (R552).
fn chat(gui: &mut GuiPainter<'_>, lines: &[ChatLineView], hb_y: i32) {
  let (cw, _) = gui.canvas();
  let width = CHAT_WIDTH.min(cw - 2 * DEBUG_MARGIN);
  let per_line = (width / GLYPH_ADVANCE).max(1) as usize;
  let fit = (CHAT_HEIGHT / LINE_HEIGHT) as usize;
  let mut rows: Vec<(String, Rgb, f32)> = Vec::new();
  for line in lines.iter().filter(|line| line.alpha > 0.0) {
    let colour = if line.system {
      CHAT_SYSTEM
    } else {
      CHAT_PLAYER
    };
    let chars: Vec<char> = line.text.chars().collect();
    if chars.is_empty() {
      rows.push((String::new(), colour, line.alpha));
    }
    for piece in chars.chunks(per_line) {
      rows.push((piece.iter().collect(), colour, line.alpha));
    }
  }
  let start = rows.len().saturating_sub(fit);
  let shown = &rows[start..];
  if shown.is_empty() {
    return;
  }
  let bottom = hb_y - CHAT_RISE;
  let top = bottom - shown.len() as i32 * LINE_HEIGHT;
  for (i, (text, colour, alpha)) in shown.iter().enumerate() {
    let alpha = alpha.clamp(0.0, 1.0);
    let y = top + i as i32 * LINE_HEIGHT;
    let strip = (DEBUG_MARGIN, y, width, LINE_HEIGHT);
    gui.fill(strip, ((CHAT_BG_ALPHA as f32 * alpha).round() as u32) << 24);
    gui.faded_text(DEBUG_MARGIN + 1, y + 1, text, *colour, alpha);
  }
}

/// The debug overlay: left lines from the top left, right lines from the
/// top right, each on a translucent strip (12.11.1).
fn debug_lines(
  gui: &mut GuiPainter<'_>,
  cw: i32,
  left: &[String],
  right: &[String],
) {
  for (i, line) in left.iter().enumerate() {
    let y = DEBUG_MARGIN + i as i32 * LINE_HEIGHT;
    debug_strip(gui, DEBUG_MARGIN, y, line);
  }
  for (i, line) in right.iter().enumerate() {
    let y = DEBUG_MARGIN + i as i32 * LINE_HEIGHT;
    let x = cw - DEBUG_MARGIN - text_span(line, 1);
    debug_strip(gui, x, y, line);
  }
}

/// One debug line on a translucent strip.
fn debug_strip(gui: &mut GuiPainter<'_>, x: i32, y: i32, line: &str) {
  let span = text_span(line, 1);
  gui.fill((x - 1, y - 1, span + 2, LINE_HEIGHT), DEBUG_BG);
  gui.text(x, y, line, WHITE, true, 1);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_model::EntityModel;
  use crate::framebuffer::Framebuffer;
  use crate::overlay::Overlay;
  use crate::resource_pack_stack::ResourcePackStack;
  use crate::sky_renderer::SkyRenderer;
  use crate::texture_atlas::TextureAtlas;
  use crate::texture_pack::TexturePack;
  use crate::texture_pack_image::encode_png;
  use haiku_content::{ArmorPiece, ItemKind};
  use haiku_core::{Rng, Vec3};
  use haiku_items::{BlockEntities, ItemStack};
  use haiku_mobs::EntityStore;
  use haiku_world::World;
  use std::fs;

  #[test]
  fn ten_icons_fill_the_row_width() {
    assert_eq!(ROW_WIDTH, 81);
  }

  #[test]
  fn masks_are_nine_by_nine() {
    for mask in [&HEART_MASK, &ARMOUR_MASK, &FOOD_MASK, &BUBBLE_MASK] {
      assert_eq!(mask.len(), 9);
      for row in mask.iter() {
        assert_eq!(row.len(), 9, "row {row:?}");
      }
    }
  }

  #[test]
  fn air_bubbles_split_the_full_supply() {
    assert_eq!(AIR_PER_BUBBLE, 30);
  }

  #[test]
  fn stacked_rows_shrink_to_the_minimum() {
    let pitch = (ROW_PITCH - (12 - 2)).max(MIN_ROW_PITCH);
    assert_eq!(pitch, MIN_ROW_PITCH);
  }

  /// The alpha of each texel after the HUD chat draws `lines` in an empty
  /// overlay of 340 by 100 canvas units, at scale 1.
  fn chat_cover(lines: &[ChatLineView]) -> Vec<u32> {
    let content = Content::get();
    let (sky, models) = (SkyRenderer::new(false), EntityModel::new(content));
    let atlas = TextureAtlas::build(content);
    let mut overlay = Overlay::new(340, 100);
    let mut sky_frame = Framebuffer::new(0, 0);
    let mut gui = GuiPainter::new(
      &mut overlay,
      &mut sky_frame,
      1,
      content,
      &sky,
      &models,
      &atlas,
    );
    chat(&mut gui, lines, 100);
    (0..340 * 100).map(|i| overlay.texel(i) >> 24).collect()
  }

  #[test]
  fn r552_a_faded_chat_line_leaves_no_box() {
    // The owner (issue chat_fade): "The chat box needs to fade away after
    // a short period of time". The text went black and the box stayed.
    let line = |alpha: f32| ChatLineView {
      text: "hi".to_string(),
      alpha,
      system: true,
    };
    let boxed = |cover: &[u32]| cover.iter().filter(|&&a| a > 0).count();
    let full = chat_cover(&[line(1.0)]);
    let row = (CHAT_WIDTH * LINE_HEIGHT) as usize;
    assert_eq!(boxed(&full), row, "one row of background");
    let half = chat_cover(&[line(0.5)]);
    assert!(half.iter().max() < full.iter().max(), "it is see-through");
    let gone = chat_cover(&[line(0.0), line(0.0)]);
    assert_eq!(boxed(&gone), 0, "nothing is left");
    let mixed = chat_cover(&[line(0.0), line(1.0)]);
    assert_eq!(mixed, full, "an old line takes no room");
  }

  /// The top of the hotbar that `vitals_of` draws over (R572).
  const HOTBAR_TOP: i32 = 78;

  /// The top of the heart row that `vitals_of` draws (R572).
  const HEARTS_Y: i32 =
    HOTBAR_TOP - BAR_TOP_GAP - XP_BAR_HEIGHT - ROW_GAP - ICON_SIDE;

  /// The overlay that the vitals of `player` leave with the pictures of
  /// `atlas`, as wide as the hotbar, and the top of the topmost row on the
  /// left (R572).
  fn vitals_of(player: &Player, atlas: &TextureAtlas) -> (Overlay, i32) {
    let content = Content::get();
    let (sky, models) = (SkyRenderer::new(false), EntityModel::new(content));
    let world = World::new(1, Rng::new(1), content);
    let entities = EntityStore::new(content);
    let block_entities = BlockEntities::new();
    let scene = Scene {
      world: &world,
      player,
      entities: &entities,
      block_entities: &block_entities,
      partial_tick: 0.0,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: false,
      seconds: 0.0,
      portal: 0.0,
    };
    let mut overlay = Overlay::new(HOTBAR_WIDTH as u32, 100);
    let mut sky_frame = Framebuffer::new(0, 0);
    let mut gui = GuiPainter::new(
      &mut overlay,
      &mut sky_frame,
      1,
      content,
      &sky,
      &models,
      atlas,
    );
    let top = vitals(&mut gui, 0, HOTBAR_TOP, &scene, content);
    (overlay, top)
  }

  /// The colour of the texel at (`x`, `y`) of an overlay of `vitals_of`, or
  /// None when nothing is painted there (R572).
  fn painted(overlay: &Overlay, x: i32, y: i32) -> Option<u32> {
    let texel = overlay.texel((y * HOTBAR_WIDTH + x) as usize);
    (texel >> 24 != 0).then_some(texel & 0xFF_FF_FF)
  }

  #[test]
  fn r572_the_armour_row_stands_over_the_absorption_hearts() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let helmet = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron);
    *player.inventory.slot_mut(PlayerInventory::ARMOR.start) =
      Some(ItemStack::of(helmet, 1, content));
    // The middle of the first icon of a row is solid in every mask.
    let first = |overlay: &Overlay, row: i32| {
      painted(overlay, 4, HEARTS_Y - row * ROW_PITCH + 4)
    };
    let (overlay, top) = vitals_of(&player, &atlas);
    assert_eq!(first(&overlay, 0), Some(HEART_RGB));
    assert_eq!(first(&overlay, 1), Some(ARMOUR_RGB));
    assert_eq!(top, HEARTS_Y - ROW_PITCH);
    // The gold hearts of a Golden Apple take the row over the hearts.
    player.absorption = 4.0;
    let (overlay, top) = vitals_of(&player, &atlas);
    assert_eq!(first(&overlay, 0), Some(HEART_RGB));
    assert_eq!(first(&overlay, 1), Some(HEART_ABSORB_RGB));
    assert_eq!(first(&overlay, 2), Some(ARMOUR_RGB));
    assert_eq!(top, HEARTS_Y - 2 * ROW_PITCH);
  }

  /// The colour of the empty pictures of `icon_atlas` (R572).
  const EMPTY: u32 = 0x40_40_40;

  /// The colour of the lit parts of the pictures of `icon_atlas` (R572).
  const LIT: u32 = 0xFF_00_00;

  /// The sheet of a pack with heart and food pictures of 9 by 9 texels. The
  /// half ones hold the left five columns alone, as the half pictures of
  /// Faithful hold one half alone (R572).
  fn icon_atlas(content: &Content) -> TextureAtlas {
    let dir = std::env::temp_dir()
      .join(format!("haiku_hud_icons_{}", std::process::id()));
    fs::create_dir_all(dir.join("assets/minecraft/textures"))
      .expect("make the textures folder");
    for (sprite, rgb, columns) in [
      (UiSprite::HeartContainer, EMPTY, 9),
      (UiSprite::HeartHalf, LIT, 5),
      (UiSprite::HeartFull, LIT, 9),
      (UiSprite::FoodEmpty, EMPTY, 9),
      (UiSprite::FoodHalf, LIT, 5),
      (UiSprite::FoodFull, LIT, 9),
    ] {
      let [_, r, g, b] = u32::to_be_bytes(rgb);
      let mut data = Vec::new();
      for texel in 0..81 {
        let alpha = if texel % 9 < columns { 0xFF } else { 0 };
        data.extend_from_slice(&[r, g, b, alpha]);
      }
      let file = dir.join(sprite.path());
      fs::create_dir_all(file.parent().expect("a folder"))
        .expect("make the picture folder");
      let png = encode_png(9, 9, png::ColorType::Rgba, &data);
      fs::write(&file, png).expect("write the picture");
    }
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, content);
    fs::remove_dir_all(&dir).expect("remove the pack");
    TextureAtlas::with_pack(content, &loaded.expect("the pack loads"))
  }

  #[test]
  fn r572_pack_icons_keep_their_container_and_their_style() {
    let content = Content::get();
    let atlas = icon_atlas(content);
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    player.health = 19.0;
    player.food.level = 19;
    // The last heart and the last food icon are half lit. A column of the
    // lit half and one of the other half are read from each.
    let last = |overlay: &Overlay| {
      let heart = (ROW_ICONS - 1) * ICON_PITCH;
      let food = HOTBAR_WIDTH - ROW_WIDTH;
      [heart + 1, heart + 7, food + 1, food + 7]
        .map(|x| painted(overlay, x, HEARTS_Y + 4))
    };
    let (overlay, _) = vitals_of(&player, &atlas);
    let halves = [Some(LIT), Some(EMPTY), Some(LIT), Some(EMPTY)];
    assert_eq!(last(&overlay), halves, "the empty picture lies under");
    // The styles show, though the pack pictures have the normal one only.
    for effect in [StatusEffect::Poison, StatusEffect::Hunger] {
      player.effects.add(EffectInstance::timed(effect, 0, 200));
    }
    let (overlay, _) = vitals_of(&player, &atlas);
    let [heart, _, food, _] = last(&overlay);
    assert_eq!(heart, Some(HEART_POISON_RGB));
    assert_eq!(food, Some(FOOD_HUNGER_RGB));
  }
}
