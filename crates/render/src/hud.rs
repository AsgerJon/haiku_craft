//! HUD drawing from player state: hotbar, vitals, experience, crosshair,
//! attack indicator, status effects, chat, and debug lines (Spec 12.5), and
//! the bars of the dragon at the top (R646).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ArmorMaterial, Content, EffectCategory, StatusEffect};
use haiku_core::Rgb;
use haiku_items::{Hand, ItemStack, PlayerInventory};
use haiku_player::{
  EffectInstance, GameMode, MainHand, Perspective, Player,
};

use crate::boss_bars;
use crate::chat_line_view::ChatLineView;
use crate::effect_icon::EffectIcon;
use crate::effect_look::EffectLook;
use crate::gui_painter::{text_span, veil_rows, GuiPainter, LINE_HEIGHT};
use crate::hud_state::HudState;
use crate::hud_view::HudView;
use crate::pack_image::PackImage;
use crate::render_settings::RenderSettings;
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

/// The attack delay above which the full attack icon shows, 5 ticks
/// (L5590).
const ATTACK_ICON_DELAY: f32 = 5.0;

/// The side of a status effect icon in canvas units, 24 (L5608, SS 8).
const EFFECT_SIDE: i32 = 24;

/// The pitch between status effect icons, 25 (L5608; SS 8, APPROX (V)).
const EFFECT_PITCH: i32 = 25;

/// The pitch between the rows of status effect icons, 26 (SS 8, APPROX
/// (V); R597).
const EFFECT_ROW_PITCH: i32 = 26;

/// The remaining ticks at or below which an effect blinks, 200 (L5608; SS
/// 8, APPROX (V)).
const BLINK_TICKS: u32 = 200;

/// The remaining ticks at or below which an effect blinks faster, 100
/// (L5608).
const BLINK_FAST_TICKS: u32 = 100;

/// The blink period of a slow blink in ticks (own art, R122).
const BLINK_PERIOD: u32 = 10;

/// The blink period of a fast blink in ticks (own art, R21).
const BLINK_FAST_PERIOD: u32 = 5;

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

/// The text colour of the HUD, white (own palette, R21).
const WHITE: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The black of the fade (own palette, R21).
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
/// is not drawn in Spectator, which shows its own menu. Of `settings` the
/// main hand sets the side of the off-hand slot (R211), and the lingering
/// indicator adds the effects that have just run out (SS 2; R597).
pub(crate) fn draw(
  gui: &mut GuiPainter<'_>,
  scene: &Scene<'_>,
  hud: &HudState,
  settings: &RenderSettings,
) {
  let view = view_of(scene, hud, settings);
  paint(gui, &view, hud, scene.world.content());
}

/// What the HUD shows of `scene` with the options `settings` (R586). It
/// has no effect icons while the screen that `hud` tells of lists the
/// effects (L5608; R597).
pub(crate) fn view_of(
  scene: &Scene<'_>,
  hud: &HudState,
  settings: &RenderSettings,
) -> HudView {
  let player = scene.player;
  let inv = &player.inventory;
  let mode = player.game_mode;
  let first_person = player.perspective == Perspective::FirstPerson;
  let time = scene.world.game_time;
  let progress = player.experience.progress.clamp(0.0, 1.0);
  let food = player.food.level;
  let starved = player.food.saturation <= 0.0 && food <= FOOD_SHAKE_LEVEL;
  let air = player.body.air;
  let bubbles = (player.body.eyes_in_water || air < AIR_MAX).then(|| {
    let per = AIR_PER_BUBBLE;
    ((air + per - 1) / per).clamp(0, ROW_ICONS)
  });
  let has = |effect| player.effects.get(effect).is_some();
  let content = scene.world.content();
  let veil = |stack: Option<&ItemStack>| {
    let kind = stack.map(|held| held.def(content).kind);
    veil_rows(kind.map_or(0.0, |kind| player.cooldown_share(kind)))
  };
  let (recharge, sword) = if first_person && mode != GameMode::Spectator {
    attack_of(scene, hud.arm)
  } else {
    (None, false)
  };
  HudView {
    main_hand: settings.main_hand,
    mode,
    first_person,
    on_block: mode == GameMode::Spectator && scene.target.is_some(),
    hotbar: PlayerInventory::HOTBAR
      .map(|slot| inv.slot(slot).cloned())
      .collect(),
    hotbar_veils: PlayerInventory::HOTBAR
      .map(|slot| veil(inv.slot(slot)))
      .collect(),
    selected: usize::from(inv.selected),
    off_hand: inv.hand(Hand::Off).cloned(),
    off_veil: veil(inv.hand(Hand::Off)),
    worn: PlayerInventory::ARMOR
      .map(|slot| inv.slot(slot).cloned())
      .collect(),
    pose: player.pose,
    height: player.body.params.height,
    experience: (HOTBAR_WIDTH as f32 * progress).round() as i32,
    level: player.experience.level,
    max_health: player.max_health(),
    health: player.health,
    absorption: player.absorption,
    poisoned: has(StatusEffect::Poison),
    frozen: player.body.frozen_ticks > 0,
    hearts_down: player.health <= 2.0 * HEALTH_PER_HEART
      && time.is_multiple_of(2),
    food,
    hungry: has(StatusEffect::Hunger),
    food_beat: starved.then_some(time % 3),
    bubbles,
    recharge,
    sword,
    effects: if hud.effects_listed {
      Default::default()
    } else {
      effect_rows(player, settings.lingering_effects)
    },
  }
}

/// Paints the HUD that shows `view` and `hud`. It reads nothing else but
/// the pictures and the needle of the painter, so equal values give an
/// equal picture (R586).
fn paint(
  gui: &mut GuiPainter<'_>,
  view: &HudView,
  hud: &HudState,
  content: &'static Content,
) {
  let (cw, ch) = gui.canvas();
  let mode = view.mode;
  let survival_like =
    matches!(mode, GameMode::Survival | GameMode::Adventure);
  let hb_x = (cw - HOTBAR_WIDTH) / 2;
  let hb_y = ch - HOTBAR_HEIGHT;
  if mode != GameMode::Spectator {
    hotbar(gui, hb_x, hb_y, view);
  }
  let mut name_y = hb_y - NAME_RISE;
  if survival_like {
    experience(gui, hb_x, hb_y, view);
    let top = vitals(gui, hb_x, hb_y, view, content);
    name_y = name_y.min(top - NAME_GAP);
  }
  if let Some((name, alpha)) = &hud.held_name {
    if mode != GameMode::Spectator {
      held_name(gui, cw, name_y, name, *alpha);
    }
  }
  if view.first_person {
    if mode != GameMode::Spectator || view.on_block {
      crosshair(gui, cw, ch);
    }
    attack_indicator(gui, cw, ch, view);
  }
  effects(gui, cw, &view.effects);
  if !hud.chat.is_empty() {
    // The chat may have finer letters than the rest (R592).
    let scale = gui.set_scale(hud.chat_scale);
    chat(gui, &hud.chat);
    gui.set_scale(scale);
  }
  debug_lines(gui, cw, &hud.debug_left, &hud.debug_right);
  let top = bars(gui, hud);
  // R545: what the crosshair is on, at the top centre, in every mode.
  target_readout::draw(gui, &hud.target_lines, top);
}

/// Draws the bars of the dragon and of a crystal at the top centre, in units
/// of their own size, which may be larger than those of the rest (R646).
/// Returns how many units of the rest they take, from the top down.
fn bars(gui: &mut GuiPainter<'_>, hud: &HudState) -> i32 {
  if hud.boss_bars.is_empty() {
    return 0;
  }
  let own = gui.set_scale(hud.boss_scale);
  let taken = boss_bars::draw(gui, &hud.boss_bars);
  gui.set_scale(own);
  let (large, own) = (hud.boss_scale as i32, own as i32);
  // A unit that they take in part is not free.
  (taken * large + own - 1) / own
}

/// The hotbar: background, nine slots with their items, the selected
/// frame, and the off-hand slot when it holds an item. The off-hand slot
/// sits on the side opposite the main hand (R211). A pale veil lies over an
/// item that cannot be used yet (L5563; R650).
fn hotbar(gui: &mut GuiPainter<'_>, hb_x: i32, hb_y: i32, view: &HudView) {
  match gui.ui_sprite(UiSprite::Hotbar) {
    Some(image) => {
      gui.blit_fit(hb_x, hb_y, image, HOTBAR_WIDTH, HOTBAR_HEIGHT)
    }
    None => gui.fill((hb_x, hb_y, HOTBAR_WIDTH, HOTBAR_HEIGHT), HOTBAR_FILL),
  }
  for (i, stack) in view.hotbar.iter().enumerate() {
    let sx = hb_x + SLOT_INSET + i as i32 * SLOT_PITCH;
    let sy = hb_y + ICON_INSET;
    if let Some(stack) = stack {
      gui.item(sx, sy, stack);
      gui.veil(sx, sy, view.hotbar_veils[i]);
    }
    if i == view.selected {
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
  if let Some(stack) = &view.off_hand {
    // Own placement (R211): with the main hand on the left, the off-hand
    // slot mirrors its right-hand place about the centre of the hotbar.
    let ox = match view.main_hand {
      MainHand::Right => hb_x - OFFHAND_GAP,
      MainHand::Left => hb_x + HOTBAR_WIDTH + OFFHAND_GAP - OFFHAND_SIDE,
    };
    gui.fill((ox, hb_y, OFFHAND_SIDE, OFFHAND_SIDE), HOTBAR_FILL);
    gui.item(ox + 3, hb_y + 3, stack);
    gui.veil(ox + 3, hb_y + 3, view.off_veil);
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
  view: &HudView,
) {
  let y = hb_y - BAR_TOP_GAP - XP_BAR_HEIGHT;
  match gui.ui_sprite(UiSprite::ExperienceBack) {
    Some(image) => {
      gui.blit_fit(hb_x, y, image, HOTBAR_WIDTH, XP_BAR_HEIGHT)
    }
    None => gui.fill((hb_x, y, HOTBAR_WIDTH, XP_BAR_HEIGHT), XP_TRACK_RGB),
  }
  let filled = view.experience;
  match gui.ui_sprite(UiSprite::ExperienceFront) {
    Some(image) => {
      let (w, h) = (HOTBAR_WIDTH, XP_BAR_HEIGHT);
      gui.blit_fit_columns(hb_x, y, image, w, h, filled);
    }
    None => gui.fill((hb_x, y, filled, XP_BAR_HEIGHT), XP_RGB),
  }
  let level = view.level;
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
  view: &HudView,
  content: &'static Content,
) -> i32 {
  let hearts_y = hb_y - BAR_TOP_GAP - XP_BAR_HEIGHT - ROW_GAP - ICON_SIDE;
  let left_x = hb_x;
  let right_x = hb_x + HOTBAR_WIDTH - ROW_WIDTH;
  let mut top = hearts(gui, left_x, hearts_y, view);
  let armour = armour_points(&view.worn, content);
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
  food(gui, right_x, hearts_y, view);
  if let Some(bubbles) = view.bubbles {
    let air_y = hearts_y - ROW_PITCH;
    for i in 0..bubbles {
      let x = right_x + i * ICON_PITCH;
      let lit = ICON_SIDE as usize;
      sprite(gui, x, air_y, &BUBBLE_MASK, BUBBLE_RGB, BUBBLE_RGB, lit);
    }
  }
  top
}

/// The armour points of the pieces `worn`, summed (each piece's defense).
fn armour_points(
  worn: &[Option<ItemStack>],
  content: &'static Content,
) -> i32 {
  let mut total = 0;
  for stack in worn.iter().flatten() {
    let def = stack.def(content);
    if let Some((piece, material)) = def.armor {
      total += i32::from(ArmorMaterial::defense(material, piece));
    }
  }
  total
}

/// The hearts of the health and absorption, stacked upward by row. Returns
/// the top of the topmost row, that of the absorption hearts included.
fn hearts(gui: &mut GuiPainter<'_>, x: i32, y: i32, view: &HudView) -> i32 {
  let heart_count = (view.max_health / HEALTH_PER_HEART).ceil() as i32;
  let rows = ((heart_count + ROW_ICONS - 1) / ROW_ICONS).max(1);
  let pitch = if rows > 2 {
    (ROW_PITCH - (rows - 2)).max(MIN_ROW_PITCH)
  } else {
    ROW_PITCH
  };
  let health = view.health;
  let (poisoned, frozen) = (view.poisoned, view.frozen);
  let full_rgb = if poisoned {
    HEART_POISON_RGB
  } else if frozen {
    HEART_FROZEN_RGB
  } else {
    HEART_RGB
  };
  for row in 0..rows {
    let row_y = y - row * pitch + if view.hearts_down { 1 } else { 0 };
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
  let absorb = view.absorption;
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
fn food(gui: &mut GuiPainter<'_>, x: i32, y: i32, view: &HudView) {
  let level = view.food;
  let hunger = view.hungry;
  let colour = if hunger { FOOD_HUNGER_RGB } else { FOOD_RGB };
  for i in 0..ROW_ICONS {
    let icon_x = x + (ROW_ICONS - 1 - i) * ICON_PITCH;
    let jitter = match view.food_beat {
      Some(beat) if (beat + i as u64).is_multiple_of(3) => 1,
      _ => 0,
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
  view: &HudView,
) {
  let x0 = (cw - ATTACK_BAR_WIDTH) / 2;
  let y = ch / 2 + ATTACK_DROP;
  if let Some(filled) = view.recharge {
    gui.fill(
      (x0, y, ATTACK_BAR_WIDTH, ATTACK_BAR_HEIGHT),
      ATTACK_TRACK_RGB,
    );
    gui.fill((x0, y, filled, ATTACK_BAR_HEIGHT), ATTACK_FILL_RGB);
    return;
  }
  if view.sword {
    for i in 0..ATTACK_BAR_WIDTH - 2 {
      gui.fill((x0 + i, y + i - 4, 2, 2), ATTACK_FILL_RGB);
    }
    gui.fill((x0 + 2, y + 6, 6, 2), ATTACK_FILL_RGB);
  }
}

/// What the attack indicator shows of `scene`: the filled units of the bar
/// while the attack recharges, and whether the full attack has its sword
/// (12.5.5).
///
/// `arm` is how far the arm has rested while the dragon passes
/// (`HudState::arm`). The bar shows the smaller of the two then, since both
/// have to be full for the one blow (docs/dragon_design.md, 6.6; R646).
fn attack_of(scene: &Scene<'_>, arm: Option<f32>) -> (Option<i32>, bool) {
  let player = scene.player;
  let own = player.attack_strength(scene.partial_tick).clamp(0.0, 1.0);
  let strength = arm.map_or(own, |arm| own.min(arm.clamp(0.0, 1.0)));
  if strength < 1.0 {
    let filled = (ATTACK_BAR_WIDTH as f32 * strength).round() as i32;
    return (Some(filled), false);
  }
  // The delay of the player himself, so with Haste (R678). It was worked out
  // here from the modifier of the weapon alone, which is below 0, and so no
  // weapon ever showed its sword.
  if player.attack_delay() <= ATTACK_ICON_DELAY {
    return (None, false);
  }
  let eye = player.eye_pos();
  let to = eye + player.look() * player.entity_reach();
  let living = scene.entities.raycast(eye, to).is_some_and(|t| t.living);
  (None, living)
}

/// The icons of the effects of `player`, for the upper and the lower row
/// at the top right, each from the right edge to the left (SS 8; R597).
///
/// Helpful effects are in the upper row and harmful ones in the lower. The
/// neutral ones of the catalog are in the lower row too: SS 3 knows the two
/// classes alone, and the table of 10.9.2 calls each of the ones we have
/// (Wind Charged, Weaving, Oozing and Infested) harmful.
fn effect_rows(player: &Player, lingering: bool) -> [Vec<EffectIcon>; 2] {
  let mut rows = [Vec::new(), Vec::new()];
  for instance in player.shown_effects(lingering) {
    let helpful = instance.effect.category() == EffectCategory::Beneficial;
    rows[usize::from(!helpful)].push(icon_of(instance));
  }
  rows
}

/// The icon of the effect `instance`: red when it has run out, and flashing
/// when it is about to (SS 8, 9.1).
fn icon_of(instance: &EffectInstance) -> EffectIcon {
  let look = if instance.is_spent() {
    EffectLook::Ended
  } else if effect_lit(instance) {
    EffectLook::Lit
  } else {
    EffectLook::Dark
  };
  EffectIcon {
    effect: instance.effect,
    ambient: instance.ambient,
    look,
  }
}

/// Whether the icon of `effect` is lit: one that ends soon blinks (L5608).
fn effect_lit(effect: &EffectInstance) -> bool {
  match effect.duration {
    Some(remaining) if remaining <= BLINK_TICKS => {
      let period = if remaining <= BLINK_FAST_TICKS {
        BLINK_FAST_PERIOD
      } else {
        BLINK_PERIOD
      };
      (remaining / period).is_multiple_of(2)
    }
    _ => true,
  }
}

/// The status effect icons along the top right (12.5.9, SS 8), of the rows
/// that `effect_rows` gives.
///
/// The lower row keeps its place while the upper one is empty. APPROX: a
/// row that is wider than the screen goes on in a line of its own under
/// it, from the right edge again (L5608: "further effects wrap into more
/// rows"), and the lower row then starts further down. The smallest canvas
/// has room for 12 icons across.
fn effects(
  gui: &mut GuiPainter<'_>,
  cw: i32,
  rows: &[Vec<EffectIcon>; 2],
) {
  let across = ((cw - 2 * DEBUG_MARGIN) / EFFECT_PITCH).max(1) as usize;
  let mut top = DEBUG_MARGIN;
  for row in rows {
    for (index, icon) in row.iter().enumerate() {
      let column = (index % across) as i32;
      let line = (index / across) as i32;
      let x = cw - DEBUG_MARGIN - EFFECT_SIDE - column * EFFECT_PITCH;
      let y = top + line * EFFECT_ROW_PITCH;
      gui.effect_icon(x, y, EFFECT_SIDE, *icon);
    }
    let lines = row.len().div_ceil(across).max(1);
    top += lines as i32 * EFFECT_ROW_PITCH;
  }
}

/// The rows of the closed chat over the hotbar and the hearts, at the
/// places that the game gives them (12.7.2; R592).
fn chat(gui: &mut GuiPainter<'_>, rows: &[ChatLineView]) {
  for row in rows {
    gui.chat_row(row.rect, &row.stamp, &row.text, row.indent, row.alpha);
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
  use haiku_items::BlockEntities;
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

  /// The overlay of 340 by 100 pixels that the chat leaves with the rows
  /// `rows` at `scale`.
  fn chat_cover(rows: &[ChatLineView], scale: u32) -> Overlay {
    let content = Content::get();
    let (sky, models) = (SkyRenderer::new(false), EntityModel::new(content));
    let atlas = TextureAtlas::build(content);
    let mut overlay = Overlay::new(340, 100);
    let mut sky_frame = Framebuffer::new(0, 0);
    let mut gui = GuiPainter::new(
      &mut overlay,
      &mut sky_frame,
      scale,
      content,
      &sky,
      &models,
      &atlas,
    );
    chat(&mut gui, rows);
    overlay
  }

  /// A row of the chat that says "H" at 14:07, at the opacity `alpha`.
  fn chat_line(alpha: f32) -> ChatLineView {
    ChatLineView {
      rect: (2, 20, 100, 10),
      stamp: "[14:07]".to_string(),
      text: "H".to_string(),
      indent: 48,
      alpha,
    }
  }

  #[test]
  fn r552_a_faded_chat_line_leaves_no_box() {
    // The owner (issue chat_fade): "The chat box needs to fade away after
    // a short period of time". The text went black and the box stayed.
    let cover = |alpha: f32| -> Vec<u32> {
      let overlay = chat_cover(&[chat_line(alpha)], 1);
      (0..340 * 100).map(|i| overlay.texel(i) >> 24).collect()
    };
    let boxed = |cover: &[u32]| cover.iter().filter(|&&a| a > 0).count();
    let full = cover(1.0);
    assert_eq!(boxed(&full), 100 * 10, "one row of background");
    let half = cover(0.5);
    assert!(half.iter().max() < full.iter().max(), "it is see-through");
    assert_eq!(boxed(&cover(0.0)), 0, "nothing is left");
  }

  #[test]
  fn r592_a_row_of_the_chat_has_a_grey_time_and_white_text() {
    for scale in [1, 2] {
      let overlay = chat_cover(&[chat_line(1.0)], scale);
      let unit = scale as usize;
      // The colour of the unit at (`x`, `y`) of the canvas, taken from the
      // last of its pixels.
      let at = |x: usize, y: usize| {
        let last = unit - 1;
        overlay.texel((y * unit + last) * 340 + x * unit + last)
      };
      // The left edge of the letter H is a column of its own ink. It
      // stands 2 units of space and 48 of the time into the strip.
      assert_eq!(at(2 + 2 + 48, 21), 0xFF_FF_FF_FF, "scale {scale}");
      let inks = |from: usize, to: usize, ink: u32| {
        (from..to).any(|x| (20..30).any(|y| at(x, y) == ink))
      };
      let grey = 0xFF_A0_A0_A0;
      assert!(inks(4, 46, grey), "the time is grey, scale {scale}");
      assert!(!inks(4, 46, 0xFF_FF_FF_FF), "and nothing of it is white");
      assert!(!inks(46, 102, grey), "the text is not grey");
      assert_eq!(at(1, 25), 0, "nothing lies beside the strip");
      assert_eq!(at(2, 25) >> 24, 0x80, "the strip is half black");
    }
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
      look: None,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: false,
      seconds: 0.0,
      portal: 0.0,
      ships: &[],
      gates: &[],
      tallies: &[],
      eye_drift: haiku_core::Drift::NONE,
      veil: None,
      sight: None,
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
    let (hud, settings) = (HudState::default(), RenderSettings::default());
    let view = view_of(&scene, &hud, &settings);
    let top = vitals(&mut gui, 0, HOTBAR_TOP, &view, content);
    (overlay, top)
  }

  #[test]
  fn r676_a_mended_item_shows_on_the_hud_at_once() {
    use haiku_content::{Enchantment, ToolKind, ToolMaterial};
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    let entities = EntityStore::new(content);
    let block_entities = BlockEntities::new();
    let view = |player: &Player| {
      let scene = Scene {
        world: &world,
        player,
        entities: &entities,
        block_entities: &block_entities,
        partial_tick: 0.0,
        look: None,
        target: None,
        show_hitboxes: false,
        show_chunk_borders: false,
        hide_hand: false,
        seconds: 0.0,
        portal: 0.0,
        ships: &[],
        gates: &[],
        tallies: &[],
        eye_drift: haiku_core::Drift::NONE,
        veil: None,
        sight: None,
      };
      view_of(&scene, &HudState::default(), &RenderSettings::default())
    };
    let worn = |kind: ItemKind| {
      let mending = vec![(Enchantment::Mending, 1)];
      let mut stack =
        ItemStack::of(kind, 1, content).with_enchants(mending, content);
      stack.damage = 40;
      Some(stack)
    };
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let helmet = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron);
    let head = PlayerInventory::ARMOR.start;
    for (slot, kind) in
      [(0, sword), (PlayerInventory::OFFHAND, sword), (head, helmet)]
    {
      let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
      *player.inventory.slot_mut(slot) = worn(kind);
      let before = view(&player);
      player.collect_orb(5, &mut Rng::new(1));
      // The experience bar has not moved, so the mended stack alone makes
      // the overlay be painted anew (`PaintKey`).
      assert_eq!(player.experience.total, 0);
      assert_ne!(view(&player), before, "slot {slot}");
    }
  }

  #[test]
  fn r586_the_view_of_the_hud_changes_with_what_it_shows_alone() {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let entities = EntityStore::new(content);
    let block_entities = BlockEntities::new();
    let view = |world: &World, player: &Player, partial_tick: f32| {
      let scene = Scene {
        world,
        player,
        entities: &entities,
        block_entities: &block_entities,
        partial_tick,
        look: None,
        target: None,
        show_hitboxes: false,
        show_chunk_borders: false,
        hide_hand: false,
        seconds: 0.0,
        portal: 0.0,
        ships: &[],
        gates: &[],
        tallies: &[],
        eye_drift: haiku_core::Drift::NONE,
        veil: None,
        sight: None,
      };
      view_of(&scene, &HudState::default(), &RenderSettings::default())
    };
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    player.ticks_since_swing = 100;
    let rest = view(&world, &player, 0.0);
    // Flying on and looking round is nothing that the HUD shows.
    world.game_time += 1;
    player.body.pos = Vec3::new(33.0, 80.0, -7.0);
    player.body.yaw = 120.0;
    assert_eq!(view(&world, &player, 0.7), rest);
    // The bar of a fresh swing fills, also between two ticks.
    player.ticks_since_swing = 2;
    let bar = view(&world, &player, 0.0);
    assert!(bar.recharge.is_some());
    assert_ne!(view(&world, &player, 0.9), bar);
    // Low hearts shake with the time.
    player.ticks_since_swing = 100;
    player.health = 3.0;
    let low = view(&world, &player, 0.0);
    world.game_time += 1;
    assert_ne!(view(&world, &player, 0.0), low);
    // An effect with a long way to go stands, and one that ends blinks.
    player.health = 20.0;
    let speed = |ticks: u32| {
      EffectInstance::timed(StatusEffect::Speed, 0, ticks)
    };
    player.effects.add(speed(5_000));
    let long = view(&world, &player, 0.0);
    let icon = EffectIcon {
      effect: StatusEffect::Speed,
      ambient: false,
      look: EffectLook::Lit,
    };
    assert_eq!(long.effects, [vec![icon], Vec::new()]);
    assert!(!effect_lit(&speed(15)), "it is dark for five ticks");
    assert!(effect_lit(&speed(12)), "and lit for the next five");
  }

  #[test]
  fn r650_a_veil_lies_over_every_shield_that_an_axe_has_put_out_of_use() {
    use haiku_content::{DamageSource, DamageType, ItemUse};
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let shield = ItemStack::of(ItemKind::Shield, 1, content);
    player.using = Some(haiku_player::ItemUseState {
      hand: Hand::Off,
      item: shield.item,
      ticks: 5,
      kind: ItemUse::Block,
    });
    *player.inventory.slot_mut(2) = Some(shield.clone());
    *player.inventory.slot_mut(3) =
      Some(ItemStack::of(ItemKind::Bow, 1, content));
    *player.inventory.hand_mut(Hand::Off) = Some(shield);
    let entities = EntityStore::new(content);
    let block_entities = BlockEntities::new();
    let veils = |world: &World, player: &Player| {
      let scene = Scene {
        world,
        player,
        entities: &entities,
        block_entities: &block_entities,
        partial_tick: 0.0,
        look: None,
        target: None,
        show_hitboxes: false,
        show_chunk_borders: false,
        hide_hand: false,
        seconds: 0.0,
        portal: 0.0,
        ships: &[],
        gates: &[],
        tallies: &[],
        eye_drift: haiku_core::Drift::NONE,
        veil: None,
        sight: None,
      };
      let settings = RenderSettings::default();
      let view = view_of(&scene, &HudState::default(), &settings);
      (view.hotbar_veils, view.off_veil)
    };
    assert_eq!(veils(&world, &player), (vec![0; 9], 0));
    let ahead = Vec3::from_angles(player.body.yaw, 0.0);
    let axe = DamageSource::new(DamageType::MobAttack).at(ahead);
    let mut rng = Rng::new(2);
    let hit = player.take_blow(&axe, 4.0, true, &mut world, &mut rng);
    assert!(hit.blocked);
    let want = vec![0, 0, 16, 0, 0, 0, 0, 0, 0];
    assert_eq!(veils(&world, &player), (want, 16));
  }

  /// The effects of the icons of `player` with their looks, in the upper
  /// and in the lower row, from the right edge to the left (R597).
  fn icons(
    player: &Player,
    lingering: bool,
  ) -> [Vec<(StatusEffect, EffectLook)>; 2] {
    let rows = effect_rows(player, lingering);
    rows.map(|row| row.iter().map(|i| (i.effect, i.look)).collect())
  }

  /// A player who has just got each of `effects` for its ticks (R597).
  fn affected(effects: &[(StatusEffect, u32)]) -> Player {
    let content = Content::get();
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    for &(effect, ticks) in effects {
      player.effects.add(EffectInstance::timed(effect, 0, ticks));
    }
    player
  }

  #[test]
  fn r597_l6_an_icon_that_turns_red_keeps_its_place() {
    let (night, jump) = (StatusEffect::NightVision, StatusEffect::JumpBoost);
    let mut player = affected(&[(night, 3600), (jump, 100)]);
    let row = |look| [vec![(night, EffectLook::Lit), (jump, look)], vec![]];
    assert_eq!(icons(&player, true), row(EffectLook::Lit));
    for _ in 0..99 {
      player.effects.tick(false);
      assert_eq!(icons(&player, true)[0][1].0, jump, "left of the other");
    }
    // The red icon stands still, so nothing has to be painted anew for the
    // 100 ticks that it is there.
    for _ in 0..100 {
      player.effects.tick(false);
      assert_eq!(icons(&player, true), row(EffectLook::Ended));
      let off = [vec![(night, EffectLook::Lit)], vec![]];
      assert_eq!(icons(&player, false), off, "the switch is off");
    }
    player.effects.tick(false);
    let gone = [vec![(night, EffectLook::Lit)], vec![]];
    assert_eq!(icons(&player, true), gone);
  }

  #[test]
  fn r597_harmful_and_neutral_effects_are_in_the_lower_row() {
    let player = affected(&[
      (StatusEffect::Weakness, 400),
      (StatusEffect::Speed, 300),
      (StatusEffect::Oozing, 500),
    ]);
    let lit = EffectLook::Lit;
    let lower =
      vec![(StatusEffect::Oozing, lit), (StatusEffect::Weakness, lit)];
    let upper = vec![(StatusEffect::Speed, lit)];
    assert_eq!(icons(&player, true), [upper, lower]);
  }

  #[test]
  fn r678_haste_has_its_icon_in_the_upper_row() {
    let player = affected(&[(StatusEffect::Haste, 400)]);
    let upper = vec![(StatusEffect::Haste, EffectLook::Lit)];
    assert_eq!(icons(&player, true), [upper, vec![]]);
  }

  #[test]
  fn r597_an_icon_flashes_in_its_last_ten_seconds_alone() {
    let speed = StatusEffect::Speed;
    let looks = |from: u32, to: u32| -> Vec<EffectLook> {
      (from..=to)
        .map(|left| icons(&affected(&[(speed, left)]), true)[0][0].1)
        .collect()
    };
    let calm = looks(201, 400);
    assert!(calm.iter().all(|&look| look == EffectLook::Lit));
    let last = looks(1, 200);
    assert!(last.contains(&EffectLook::Dark));
    assert!(last.contains(&EffectLook::Lit));
    assert!(!last.contains(&EffectLook::Ended));
  }

  #[test]
  fn r597_a_screen_that_lists_the_effects_leaves_the_corner_free() {
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    let entities = EntityStore::new(content);
    let block_entities = BlockEntities::new();
    let player = affected(&[(StatusEffect::Speed, 400)]);
    let scene = Scene {
      world: &world,
      player: &player,
      entities: &entities,
      block_entities: &block_entities,
      partial_tick: 0.0,
      look: None,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: false,
      seconds: 0.0,
      portal: 0.0,
      ships: &[],
      gates: &[],
      tallies: &[],
      eye_drift: haiku_core::Drift::NONE,
      veil: None,
      sight: None,
    };
    for listed in [false, true] {
      let hud = HudState {
        effects_listed: listed,
        ..HudState::default()
      };
      let view = view_of(&scene, &hud, &RenderSettings::default());
      assert_eq!(view.effects[0].is_empty(), listed);
    }
  }

  /// The width of the overlay of `corner` in canvas units (R597).
  const CORNER_WIDTH: i32 = 320;

  /// The overlay, at scale 1, that a corner with `upper` and `lower` icons
  /// in its rows leaves (R597).
  fn corner(upper: usize, lower: usize) -> Overlay {
    let content = Content::get();
    let (sky, models) = (SkyRenderer::new(false), EntityModel::new(content));
    let atlas = TextureAtlas::build(content);
    let mut overlay = Overlay::new(CORNER_WIDTH as u32, 100);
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
    let icon = EffectIcon {
      effect: StatusEffect::Speed,
      ambient: false,
      look: EffectLook::Lit,
    };
    let rows = [vec![icon; upper], vec![icon; lower]];
    effects(&mut gui, CORNER_WIDTH, &rows);
    overlay
  }

  #[test]
  fn r597_the_rows_lie_26_units_apart_and_fill_from_the_right_edge() {
    let is_at = |overlay: &Overlay, x: i32, y: i32| {
      let cover = |x: i32, y: i32| {
        overlay.texel((y * CORNER_WIDTH + x) as usize) >> 24 != 0
      };
      cover(x, y)
        && cover(x + EFFECT_SIDE - 1, y + EFFECT_SIDE - 1)
        && !cover(x + EFFECT_SIDE, y)
        && !cover(x, y - 1)
        && !cover(x, y + EFFECT_SIDE)
    };
    let covered = |overlay: &Overlay| {
      let texels = (CORNER_WIDTH * 100) as usize;
      (0..texels).filter(|&i| overlay.texel(i) >> 24 != 0).count()
    };
    let one = (EFFECT_SIDE * EFFECT_SIDE) as usize;
    let both = corner(2, 1);
    for (x, y) in [(294, 2), (269, 2), (294, 28)] {
      assert!(is_at(&both, x, y), "an icon at {x}, {y}");
    }
    assert_eq!(covered(&both), 3 * one);
    // A harmful effect alone is in the lower row all the same.
    let alone = corner(0, 1);
    assert!(is_at(&alone, 294, 28));
    assert_eq!(covered(&alone), one);
    // Twelve fit across, and the thirteenth starts a line of its own.
    let many = corner(13, 1);
    for (x, y) in [(294, 2), (19, 2), (294, 28), (294, 54)] {
      assert!(is_at(&many, x, y), "an icon at {x}, {y}");
    }
    assert_eq!(covered(&many), 14 * one);
  }

  #[test]
  fn r586_a_block_under_the_cross_is_news_for_a_spectator_alone() {
    // The crosshair of the other modes shows with and without a block, so
    // a walk along a wall must not have the HUD painted in every frame.
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    let entities = EntityStore::new(content);
    let block_entities = BlockEntities::new();
    let hit = haiku_world::BlockHit {
      pos: haiku_core::BlockPos::new(0, 1, 3),
      face: haiku_core::Direction::North,
      point: Vec3::new(0.5, 1.5, 3.0),
    };
    let view = |mode: GameMode, on_block: bool| {
      let mut player = Player::new(Vec3::ZERO, mode, content);
      player.ticks_since_swing = 100;
      let scene = Scene {
        world: &world,
        player: &player,
        entities: &entities,
        block_entities: &block_entities,
        partial_tick: 0.0,
        look: None,
        target: on_block.then_some(hit),
        show_hitboxes: false,
        show_chunk_borders: false,
        hide_hand: false,
        seconds: 0.0,
        portal: 0.0,
        ships: &[],
        gates: &[],
        tallies: &[],
        eye_drift: haiku_core::Drift::NONE,
        veil: None,
        sight: None,
      };
      view_of(&scene, &HudState::default(), &RenderSettings::default())
    };
    for mode in
      [GameMode::Survival, GameMode::Creative, GameMode::Adventure]
    {
      assert_eq!(view(mode, true), view(mode, false), "{mode:?}");
    }
    let mode = GameMode::Spectator;
    assert_ne!(view(mode, true), view(mode, false), "his cross goes");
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

  #[test]
  fn r592_the_vitals_stay_under_the_place_of_the_chat() {
    // The chat of haiku_game leaves 62 units over the lower edge of the
    // window free (`HUD_RISE` of chat_place.rs). A taller HUD has to have
    // that number raised with it.
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let helmet = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron);
    *player.inventory.slot_mut(PlayerInventory::ARMOR.start) =
      Some(ItemStack::of(helmet, 1, content));
    player.absorption = 16.0;
    player.body.air = 10;
    let (overlay, top) = vitals_of(&player, &atlas);
    let highest = (0..100 * HOTBAR_WIDTH)
      .find(|i| overlay.texel(*i as usize) >> 24 != 0)
      .expect("the vitals are drawn")
      / HOTBAR_WIDTH;
    assert_eq!(highest, top, "nothing lies over the armour");
    assert_eq!(100 - top, 59);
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

  #[test]
  fn r646_the_attack_bar_shows_the_smaller_share_while_she_passes() {
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    let entities = EntityStore::new(content);
    let block_entities = BlockEntities::new();
    let bar = |since_swing: u32, arm: Option<f32>| {
      let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
      player.ticks_since_swing = since_swing;
      let scene = Scene {
        world: &world,
        player: &player,
        entities: &entities,
        block_entities: &block_entities,
        partial_tick: 0.0,
        look: None,
        target: None,
        show_hitboxes: false,
        show_chunk_borders: false,
        hide_hand: false,
        seconds: 0.0,
        portal: 0.0,
        ships: &[],
        gates: &[],
        tallies: &[],
        eye_drift: haiku_core::Drift::NONE,
        veil: None,
        sight: None,
      };
      let hud = HudState {
        arm,
        ..HudState::default()
      };
      view_of(&scene, &hud, &RenderSettings::default()).recharge
    };
    assert_eq!(bar(100, None), None, "the attack is ready, as ever");
    assert_eq!(bar(100, Some(1.0)), None, "and the arm has rested");
    assert_eq!(bar(100, Some(0.25)), Some(4), "a quarter of 16 units");
    let own = bar(2, None).expect("it recharges");
    assert!(own > 0 && own < ATTACK_BAR_WIDTH, "{own}");
    assert_eq!(bar(2, Some(1.0)), Some(own), "the attack is the smaller");
    assert_eq!(bar(2, Some(0.0)), Some(0), "the arm is the smaller");
  }

  #[test]
  fn r678_the_indicator_goes_by_the_delay_of_weapon_and_haste() {
    use haiku_content::{MobKind, ToolKind, ToolMaterial};
    use haiku_mobs::{EntityKind, Mob, SpawnReason};
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    // A creature that stands within the reach of an attack.
    let mut entities = EntityStore::new(content);
    let creeper = Mob::new(MobKind::Creeper, content, &mut Rng::new(3));
    let params = Mob::body_params(content.mob(creeper.kind), false);
    let there = haiku_player::Body::new(Vec3::new(0.0, 0.0, 2.0), params);
    entities.spawn(EntityKind::Mob(creeper), there, SpawnReason::Command);
    let block_entities = BlockEntities::new();
    // Whether the bar fills, and whether the sword is there.
    let shown = |held: Option<ItemKind>, haste: u8, since_swing: u32| {
      let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
      player.body.pitch = 20.0;
      player.ticks_since_swing = since_swing;
      *player.inventory.hand_mut(Hand::Main) =
        held.map(|kind| ItemStack::of(kind, 1, content));
      if haste > 0 {
        let effect = StatusEffect::Haste;
        player.effects.add(EffectInstance::timed(effect, haste - 1, 200));
      }
      let scene = Scene {
        world: &world,
        player: &player,
        entities: &entities,
        block_entities: &block_entities,
        partial_tick: 0.0,
        look: None,
        target: None,
        show_hitboxes: false,
        show_chunk_borders: false,
        hide_hand: false,
        seconds: 0.0,
        portal: 0.0,
        ships: &[],
        gates: &[],
        tallies: &[],
        eye_drift: haiku_core::Drift::NONE,
        veil: None,
        sight: None,
      };
      let (hud, settings) = (HudState::default(), RenderSettings::default());
      let view = view_of(&scene, &hud, &settings);
      (view.recharge.is_some(), view.sword)
    };
    let sword = Some(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron));
    let hoe = Some(ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Diamond));
    // A sword takes 12.5 ticks, and 10.4 with Haste II.
    assert_eq!(shown(sword, 0, 11), (true, false), "it recharges");
    assert_eq!(shown(sword, 2, 11), (false, true), "with Haste it is full");
    assert_eq!(shown(sword, 0, 13), (false, true));
    // A delay of 5 ticks or less has no sword (L5590). Haste XVI leaves
    // 4.8 of the 12.5.
    for (held, haste) in [(None, 0), (hoe, 0), (sword, 16)] {
      let what = format!("{held:?} with Haste {haste}");
      assert_eq!(shown(held, haste, 13), (false, false), "{what}");
    }
  }

  #[test]
  fn r646_bars_and_readout_never_overlap_at_any_scale() {
    use haiku_mobs::{BossBar, BossBarLook};
    let content = Content::get();
    let (sky, models) = (SkyRenderer::new(false), EntityModel::new(content));
    let atlas = TextureAtlas::build(content);
    let (wide, high) = (820_u32, 400_u32);
    // The first and the last row of pixels that `paint` leaves.
    let rows = |scale: u32, paint: &dyn Fn(&mut GuiPainter<'_>)| {
      let mut overlay = Overlay::new(wide, high);
      let mut sky_frame = Framebuffer::new(0, 0);
      let mut gui = GuiPainter::new(
        &mut overlay,
        &mut sky_frame,
        scale,
        content,
        &sky,
        &models,
        &atlas,
      );
      paint(&mut gui);
      let inked = |i: &u32| overlay.texel(*i as usize) >> 24 != 0;
      let first = (0..wide * high).find(inked).expect("it paints");
      let last = (0..wide * high).rev().find(inked).expect("it paints");
      (first / wide, last / wide)
    };
    let bar = |look: BossBarLook| BossBar {
      name: "End Crystal".to_owned(),
      look,
      filled: 182,
      flash: 3,
    };
    // One that falls off its bar as far as it is drawn, and two bars.
    let falling = bar(BossBarLook::Pieces { left: 5, falls: 7 });
    let steel = bar(BossBarLook::Locked { studs: 15, lock: 8 });
    let lines = vec!["Purpur Block".to_owned()];
    for bars_shown in [vec![falling], vec![steel, bar(BossBarLook::Crystal)]]
    {
      for (own, large) in [(1, 3), (2, 3), (3, 3), (4, 4), (1, 4), (3, 4)] {
        let hud = HudState {
          boss_bars: bars_shown.clone(),
          boss_scale: large,
          ..HudState::default()
        };
        let top = std::cell::Cell::new(0);
        let (_, end) = rows(own, &|gui| top.set(bars(gui, &hud)));
        let (start, _) = rows(own, &|gui| {
          target_readout::draw(gui, &lines, top.get());
        });
        assert!(end < start, "{own}, {large}: {end} and {start}");
        assert!(start - end < 8 * large, "{own}, {large}: a wide gap");
      }
    }
  }
}
