//! The list of the status effects beside the inventory window (SS 8, 9.4;
//! L5518, L5608; R597).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{GLYPH_ADVANCE, TICKS_PER_SECOND};
use haiku_player::EffectInstance;

use super::*;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The space between the list and the window, and between the list and the
/// edges of the canvas (own layout, R597).
const LIST_MARGIN: i32 = 2;

/// The space between an icon and its text (own layout, R597).
const ICON_GAP: i32 = 2;

/// The side of an icon in the wide list, which is that of the corner of the
/// screen (SS 8).
const WIDE_ICON: i32 = 24;

/// The distance between two entries of the wide list (own layout, R597).
const WIDE_PITCH: i32 = 26;

/// The side of an icon in the narrow list (own layout, R597).
const NARROW_ICON: i32 = 16;

/// The largest distance between two entries of the narrow list (own
/// layout, R597).
const NARROW_PITCH: i32 = 17;

/// The height of a time in units: a glyph has 7 rows.
const TIME_ROWS: i32 = 7;

/// The most characters of a time (`time_text`): 999:59, or as many hours as
/// a count of ticks can hold.
const TIME_CHARS: i32 = 6;

/// The width of the narrow list, which the smallest canvas has beside
/// either window.
const NARROW_W: i32 = NARROW_ICON + ICON_GAP + TIME_CHARS * GLYPH_ADVANCE;

/// The minutes from which a time is told in hours (`time_text`).
const LONG_MINUTES: u32 = 1000;

/// The colour of the name of an effect that has run out, red (SS 9.1, 9.4).
const ENDED: Rgb = Rgb::from_hex(0xFF_55_55);

/// The time left of a permanent effect. APPROX: L4900 shows an infinity
/// sign, which neither font of the game has.
const PERMANENT: &str = "Always";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScreenLayout {
  /// Adds the list of `effects` to `frame`, the inventory screen of `menu`,
  /// on the left of its window (SS 8, 9.4; L5608; R597). `effects` is in
  /// the order of the list from the top (`Player::shown_effects`): the
  /// longest time left first, and those that have run out last.
  ///
  /// An entry has the icon, the name with its level, and the time left. An
  /// effect that has run out has its name in red and 0:00. Where the canvas
  /// has no room for the longest name beside the window, or none for every
  /// entry under the other, the list is narrow (APPROX, own layout): a
  /// smaller icon with the time, which is red then, and the name comes up
  /// under the pointer. The entries move closer together when there are
  /// more of them than fit, and each time stands in the part of its entry
  /// that the next one leaves free, so the pointer on it finds its name.
  ///
  /// The entries go in right after the background, so the carried stack and
  /// the tooltips stay on top of them.
  pub fn effect_list(
    &self,
    frame: &mut UiFrame,
    menu: &Menu,
    effects: &[&EffectInstance],
  ) {
    if effects.is_empty() {
      return;
    }
    // Both windows have the same top edge, under the tabs of Creative mode.
    let (creative_x, top) = self.creative_origin();
    let window_x = if menu.kind == MenuKind::Creative {
      creative_x
    } else {
      self.column_x(WINDOW_W)
    };
    let count = i32::try_from(effects.len()).expect("few effects exist");
    let height = self.canvas_h - LIST_MARGIN - top;
    let names: Vec<String> = effects.iter().map(|e| name_text(e)).collect();
    let longest = names.iter().map(|name| text_width(name)).max();
    let longest = longest.expect("the list has an entry");
    let text_w = longest.max(TIME_CHARS * GLYPH_ADVANCE);
    let wide_w = WIDE_ICON + ICON_GAP + text_w;
    let wide = wide_w <= window_x - 2 * LIST_MARGIN
      && count * WIDE_PITCH <= height;
    let (width, side, pitch) = if wide {
      (wide_w, WIDE_ICON, WIDE_PITCH)
    } else {
      let fit = (height - NARROW_ICON) / (count - 1).max(1);
      (NARROW_W, NARROW_ICON, fit.min(NARROW_PITCH))
    };
    let x = window_x - LIST_MARGIN - width;
    let text_x = x + side + ICON_GAP;
    let mut list = UiFrame::new();
    for ((effect, name), y) in
      effects.iter().zip(&names).zip((top..).step_by(pitch as usize))
    {
      let ended = effect.is_spent();
      list.push(UiPrim::EffectIcon {
        x,
        y,
        side,
        effect: effect.effect,
        ambient: effect.ambient,
        ended,
      });
      let color = if ended { ENDED } else { TEXT };
      let time = time_text(effect.duration);
      if wide {
        self.label(&mut list, text_x, y + 3, name, color, 1);
        self.label(&mut list, text_x, y + 14, &time, MUTED, 1);
        continue;
      }
      let time_y = y + (pitch.min(side) - TIME_ROWS + 1) / 2;
      self.label(&mut list, text_x, time_y, &time, color, 1);
      let entry = UiRect::new(x, y, width, pitch);
      if menu.cursor.is_none()
        && entry.contains(self.cursor_x, self.cursor_y)
      {
        frame.push(UiPrim::Tooltip {
          x: self.cursor_x + TOOLTIP_OFFSET,
          y: self.cursor_y - TOOLTIP_OFFSET,
          lines: vec![(name.clone(), color)],
        });
      }
    }
    for (offset, prim) in list.prims.into_iter().enumerate() {
      frame.prims.insert(1 + offset, prim);
    }
  }
}

/// The name of the effect `effect` with its level in Roman numerals, or
/// without one at level I.
fn name_text(effect: &EffectInstance) -> String {
  let name = effect.effect.display_name();
  match u16::from(effect.amplifier) + 1 {
    1 => name.to_string(),
    level => format!("{name} {}", roman(level)),
  }
}

/// `number` in Roman numerals. A level runs from 1 to 256.
fn roman(number: u16) -> String {
  const SIGNS: [(u16, &str); 9] = [
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
  ];
  let mut left = number;
  let mut text = String::new();
  for (value, sign) in SIGNS {
    while left >= value {
      text.push_str(sign);
      left -= value;
    }
  }
  text
}

/// The time left of an effect of `duration` ticks as minutes and seconds.
///
/// APPROX: a second that has begun counts whole, so that 0:00 is left to an
/// effect that has run out. From `LONG_MINUTES` on, which only a command
/// gives, the time is told in whole hours, as 17h, for want of room.
fn time_text(duration: Option<u32>) -> String {
  let Some(ticks) = duration else {
    return PERMANENT.to_string();
  };
  let seconds = ticks.div_ceil(TICKS_PER_SECOND);
  let minutes = seconds / 60;
  if minutes < LONG_MINUTES {
    format!("{minutes}:{:02}", seconds % 60)
  } else {
    format!("{}h", minutes / 60)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::text_edit::MAX_FIELD_CHARS;
  use haiku_content::StatusEffect;

  /// An icon or a line of a list: its left and top, and what it shows.
  type Placed = (i32, i32, String);

  /// The effect `effect` at `amplifier` with `ticks` left.
  fn timed(
    effect: StatusEffect,
    amplifier: u8,
    ticks: u32,
  ) -> EffectInstance {
    EffectInstance::timed(effect, amplifier, ticks)
  }

  /// The inventory screen, or that of Creative mode, on a canvas of
  /// `canvas` units with the pointer at `cursor`, and the list of
  /// `effects` in it.
  fn listed(
    canvas: (i32, i32),
    cursor: (i32, i32),
    creative: bool,
    effects: &[EffectInstance],
  ) -> UiFrame {
    let c = Content::get();
    let layout = ScreenLayout::new(canvas, cursor, true, 0.0);
    let inv = PlayerInventory::new();
    let (menu, mut frame) = if creative {
      let menu = Menu::creative();
      let list = CreativeList::new(c, "", 0);
      let search = TextEdit::new("", MAX_FIELD_CHARS);
      let frame = layout.creative(&menu, &inv, c, &list, &search, false);
      (menu, frame)
    } else {
      let menu = Menu::inventory();
      let frame = layout.container(&menu, &inv, &BlockEntities::new(), c);
      (menu, frame)
    };
    let shown: Vec<&EffectInstance> = effects.iter().collect();
    layout.effect_list(&mut frame, &menu, &shown);
    frame
  }

  /// The icons of the list in `frame`: left, top, side, and whether the
  /// effect has run out.
  fn icons(frame: &UiFrame) -> Vec<(i32, i32, i32, bool)> {
    let icon = |prim: &UiPrim| match prim {
      UiPrim::EffectIcon {
        x, y, side, ended, ..
      } => Some((*x, *y, *side, *ended)),
      _ => None,
    };
    frame.prims.iter().filter_map(icon).collect()
  }

  /// The lines of text in `frame` left of the window at `window_x`, each
  /// with its colour.
  fn lines(frame: &UiFrame, window_x: i32) -> Vec<(Placed, Rgb)> {
    let line = |prim: &UiPrim| match prim {
      UiPrim::Label {
        x, y, text, color, ..
      } if *x < window_x => Some(((*x, *y, text.clone()), *color)),
      _ => None,
    };
    frame.prims.iter().filter_map(line).collect()
  }

  /// The texts and colours of `lines`.
  fn texts(frame: &UiFrame, window_x: i32) -> Vec<(String, Rgb)> {
    let all = lines(frame, window_x);
    all.into_iter().map(|((_, _, text), rgb)| (text, rgb)).collect()
  }

  #[test]
  fn r597_l9_the_wide_list_names_each_effect_and_its_time() {
    let effects = [
      EffectInstance {
        duration: None,
        ..timed(StatusEffect::Luck, 0, 1)
      },
      timed(StatusEffect::NightVision, 1, 3600),
      timed(StatusEffect::JumpBoost, 0, 0),
    ];
    let frame = listed((480, 270), (0, 0), false, &effects);
    let window_x = (480 - WINDOW_W) / 2;
    let line = |text: &str, rgb: Rgb| (text.to_string(), rgb);
    let want = [
      line("Luck", TEXT),
      line("Always", MUTED),
      line("Night Vision II", TEXT),
      line("3:00", MUTED),
      line("Jump Boost", ENDED),
      line("0:00", MUTED),
    ];
    assert_eq!(texts(&frame, window_x), want);
    let drawn = icons(&frame);
    // The longest name is 15 characters, so the list is 116 units wide.
    let (x, top) = (window_x - 118, (270 - 167) / 2);
    let icon = |row: i32, ended| (x, top + row * 26, 24, ended);
    assert_eq!(drawn, [icon(0, false), icon(1, false), icon(2, true)]);
    // The carried stack and the tooltips are drawn after the list.
    assert_eq!(frame.prims[0], UiPrim::Dim);
    assert!(matches!(frame.prims[1], UiPrim::EffectIcon { .. }));
  }

  #[test]
  fn r597_the_smallest_canvas_has_a_narrow_list_beside_each_window() {
    let effects = [
      timed(StatusEffect::FireResistance, 0, 19_999 * 60),
      timed(StatusEffect::JumpBoost, 0, 0),
    ];
    for (creative, width) in [(false, WINDOW_W), (true, CREATIVE_W)] {
      let frame = listed((320, 240), (0, 0), creative, &effects);
      let window_x = (320 - width) / 2;
      let drawn = icons(&frame);
      assert_eq!(drawn.len(), 2);
      assert!(drawn.iter().all(|&(x, _, side, _)| x >= 0 && side == 16));
      let shown = lines(&frame, window_x);
      for ((x, _, text), _) in &shown {
        assert!(x + text_width(text) <= window_x, "{text} at {x}");
      }
      let want = [("999:57".to_string(), TEXT), ("0:00".to_string(), ENDED)];
      assert_eq!(texts(&frame, window_x), want);
      let tip = |p: &UiPrim| matches!(p, UiPrim::Tooltip { .. });
      assert!(!frame.prims.iter().any(tip), "the pointer is elsewhere");
      // The name comes up under the pointer.
      let (x, y, ..) = drawn[1];
      let over = listed((320, 240), (x + 20, y + 3), creative, &effects);
      match over.prims.last() {
        Some(UiPrim::Tooltip { lines, .. }) => {
          assert_eq!(lines[..], [("Jump Boost".to_string(), ENDED)]);
        }
        other => panic!("no tooltip is on top: {other:?}"),
      }
    }
  }

  /// Every effect that a player can have at once.
  fn every_effect() -> Vec<EffectInstance> {
    StatusEffect::ALL
      .into_iter()
      .filter(|effect| !effect.is_instant())
      .map(|effect| timed(effect, 0, 400))
      .collect()
  }

  #[test]
  fn r597_every_effect_at_once_fits_the_smallest_canvas() {
    let effects = every_effect();
    for canvas in [(320, 240), (480, 270), (960, 540)] {
      for creative in [false, true] {
        let frame = listed(canvas, (0, 0), creative, &effects);
        let drawn = icons(&frame);
        assert_eq!(drawn.len(), effects.len(), "{canvas:?}");
        for pair in drawn.windows(2) {
          assert!(pair[1].1 - pair[0].1 >= 7, "{canvas:?}: the lines meet");
        }
        let (x, y, side, _) = drawn[effects.len() - 1];
        assert!(x >= 0 && y + side <= canvas.1, "{canvas:?}: {x}, {y}");
      }
    }
  }

  #[test]
  fn r597_the_pointer_on_a_time_names_its_own_effect() {
    // From a list with room for all to one whose entries stand close.
    let every = every_effect();
    for count in [2, 14, 17, 20, every.len()] {
      let effects = &every[..count];
      let frame = listed((320, 240), (0, 0), false, effects);
      let times = lines(&frame, (320 - WINDOW_W) / 2);
      assert_eq!(times.len(), count);
      for (effect, ((x, y, _), _)) in effects.iter().zip(times) {
        for row in [0, TIME_ROWS - 1] {
          let over = listed((320, 240), (x, y + row), false, effects);
          let Some(UiPrim::Tooltip { lines, .. }) = over.prims.last() else {
            panic!("no tooltip at row {row} of a time, {count} effects");
          };
          assert_eq!(lines[..], [(name_text(effect), TEXT)], "{count}");
        }
      }
    }
  }

  #[test]
  fn r597_no_effect_changes_nothing() {
    let layout = ScreenLayout::new((320, 240), (0, 0), true, 0.0);
    let (menu, inv) = (Menu::inventory(), PlayerInventory::new());
    let e = BlockEntities::new();
    let plain = layout.container(&menu, &inv, &e, Content::get());
    assert_eq!(listed((320, 240), (0, 0), false, &[]), plain);
  }

  #[test]
  fn r597_a_time_changes_once_a_second_and_only_the_ended_have_none() {
    let time = |ticks: u32| time_text(Some(ticks));
    assert_eq!(time(0), "0:00");
    for ticks in 1..=20 {
      assert_eq!(time(ticks), "0:01", "{ticks} ticks");
    }
    assert_eq!(time(21), "0:02");
    assert_eq!(time(1200), "1:00");
    assert_eq!(time(1200 * 1000 - 20), "999:59");
    assert_eq!(time(1200 * 1000), "16h");
    let most = time(u32::MAX);
    assert_eq!(most, "59652h");
    assert_eq!(most.len() as i32, TIME_CHARS);
    assert_eq!(PERMANENT.len() as i32, TIME_CHARS);
  }

  #[test]
  fn r597_levels_are_roman_from_the_second_on() {
    let name = |amplifier: u8| {
      name_text(&timed(StatusEffect::Speed, amplifier, 20))
    };
    assert_eq!(name(0), "Speed");
    assert_eq!(name(3), "Speed IV");
    assert_eq!(name(13), "Speed XIV");
    assert_eq!(name(98), "Speed XCIX");
    assert_eq!(name(255), "Speed CCLVI");
  }
}
