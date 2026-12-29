//! The Sounds screen and the Mob Sounds screen (12.9.2; R609).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{SoundGroup, SoundVolumes};
use haiku_content::{ItemKind, MobKind};

use super::*;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The sliders of the sound groups in one row, which the narrowest canvas
/// has room for (own layout, R609).
const GROUP_COLUMNS: usize = 2;

/// The least width of a column of creatures (own layout, R609).
const MOB_COLUMN_W: i32 = 220;

/// The gap between two columns of creatures (own layout, R609).
const MOB_COLUMN_GAP: i32 = 8;

/// The place of the name of a creature in its column, after the picture.
const NAME_X: i32 = ITEM_SIZE + BUTTON_GAP;

/// The top of the name of a creature in its row: 8 units high, it lies in
/// the middle.
const NAME_Y: i32 = (BUTTON_H - 8) / 2;

/// The characters of a name that there is room for, those of "Wither
/// Skeleton".
const NAME_CHARS: i32 = 15;

/// The place of the slider of a creature in its column, after the name.
const SLIDER_X: i32 = NAME_X + NAME_CHARS * GLYPH_ADVANCE + BUTTON_GAP;

/// The width of the bar that shows how far the list is scrolled. It lies in
/// the edge of the ground, beside the sliders (own layout, R609).
const SCROLL_BAR_W: i32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScreenLayout {
  /// The Sounds screen: a slider for each sound group, in the order of
  /// `SoundGroup::ALL`, then the buttons "Mobs..." and Done (12.9.2; R609).
  ///
  /// APPROX: the document has a slider for the jukebox, weather, voices and
  /// the interface too, which the game does not have, and none for a
  /// creature. That for music came with the music of the dragon (R647).
  pub fn sounds(&self, volumes: &SoundVolumes) -> UiFrame {
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    self.centered(&mut frame, HEADING_Y, "Sounds", TEXT, 1);
    for (index, group) in SoundGroup::ALL.into_iter().enumerate() {
      let y = OPTIONS_TOP + (index / GROUP_COLUMNS) as i32 * BUTTON_STEP;
      let row = self.button_row(y, WIDE_W, GROUP_COLUMNS as i32);
      let level = volumes.group_slider(group);
      let label = format!("{}: {}", group.label(), volume_text(level));
      let filled = level / SoundVolumes::GROUP_MOST;
      self.slider(&mut frame, row[index % GROUP_COLUMNS], label, filled);
    }
    let rows = SoundGroup::COUNT.div_ceil(GROUP_COLUMNS) as i32;
    let mobs = self.column_rect(OPTIONS_TOP, rows);
    self.button(&mut frame, mobs, "Mobs...", true);
    let done = self.button_row(self.canvas_h - FOOTER_Y, BUTTON_W, 1);
    self.button(&mut frame, done[0], "Done", true);
    frame
  }

  /// The Mob Sounds screen: a row for each creature of `mobs_in_view` with
  /// its spawn egg, its name and its slider, on a ground of half black as
  /// that of the list of worlds (R606), and the buttons Reset and Done
  /// (R609). The sliders are in the order of `mobs_in_view`.
  ///
  /// APPROX: the screen is the owner's wish, and no document describes it.
  /// A canvas that has room for them has two columns.
  pub fn mob_sounds(
    &self,
    volumes: &SoundVolumes,
    scroll: usize,
    c: &Content,
  ) -> UiFrame {
    let mut frame = UiFrame::new();
    self.background(&mut frame);
    self.centered(&mut frame, HEADING_Y, "Mob Sounds", TEXT, 1);
    let columns = self.mob_columns();
    let across = columns as i32;
    let gaps = (across - 1) * MOB_COLUMN_GAP;
    let room = self.canvas_w - 2 * LIST_SIDE - gaps;
    let width = (room / across).clamp(MOB_COLUMN_W, LIST_W);
    let whole = across * width + gaps;
    let left = self.column_x(whole);
    let mobs = self.mobs_in_view(scroll);
    let rows = mobs.len().div_ceil(columns) as i32;
    let ground = UiRect::new(
      left - LIST_GROUND_SIDE,
      OPTIONS_TOP - LIST_GROUND_END,
      whole + 2 * LIST_GROUND_SIDE,
      rows * BUTTON_STEP - BUTTON_GAP + 2 * LIST_GROUND_END,
    );
    frame.push(UiPrim::Fill {
      rect: ground,
      argb: LIST_GROUND_ARGB,
    });
    self.mob_scroll_bar(&mut frame, ground, scroll);
    for (place, kind) in mobs.into_iter().enumerate() {
      let x = left + (place % columns) as i32 * (width + MOB_COLUMN_GAP);
      let y = OPTIONS_TOP + (place / columns) as i32 * BUTTON_STEP;
      frame.push(UiPrim::Item {
        x,
        y: y + (BUTTON_H - ITEM_SIZE) / 2,
        stack: ItemStack::of(ItemKind::SpawnEgg(kind), 1, c),
      });
      let name = c.mob(kind).display_name;
      self.label(&mut frame, x + NAME_X, y + NAME_Y, name, TEXT, 1);
      let level = volumes.mob_slider(kind);
      let rect = UiRect::new(x + SLIDER_X, y, width - SLIDER_X, BUTTON_H);
      let filled = level / SoundVolumes::MOB_MOST;
      self.slider(&mut frame, rect, volume_text(level), filled);
    }
    let footer = self.button_row(self.canvas_h - FOOTER_Y, WIDE_W, 2);
    self.button(&mut frame, footer[0], "Reset", true);
    self.button(&mut frame, footer[1], "Done", true);
    frame
  }

  /// The creatures that the Mob Sounds screen shows when its list is
  /// scrolled by `scroll` rows, row after row, from the left in each (R609).
  /// The hostile ones come first. A scroll past the end is taken for the
  /// last one, as after the window has grown.
  pub fn mobs_in_view(&self, scroll: usize) -> Vec<MobKind> {
    let columns = self.mob_columns();
    let first = scroll.min(self.mob_scroll_most()) * columns;
    let count = self.mob_rows_visible() * columns;
    let (mut mobs, friendly): (Vec<MobKind>, Vec<MobKind>) =
      MobKind::ALL.into_iter().partition(|kind| {
        SoundGroup::of_mob(*kind) == SoundGroup::Hostile
      });
    mobs.extend(friendly);
    mobs.into_iter().skip(first).take(count).collect()
  }

  /// The rows that the list of the Mob Sounds screen can be scrolled by, 0
  /// when every creature is in view (R609).
  pub fn mob_scroll_most(&self) -> usize {
    let rows = MobKind::ALL.len().div_ceil(self.mob_columns());
    rows.saturating_sub(self.mob_rows_visible())
  }

  /// How many rows of creatures the Mob Sounds screen has room for.
  fn mob_rows_visible(&self) -> usize {
    let space = self.canvas_h - FOOTER_Y - OPTIONS_TOP - LIST_GROUND_END;
    // The last row has no gap under it.
    rows_in(space + BUTTON_GAP, BUTTON_STEP)
  }

  /// How many columns of creatures the canvas has room for, two at most.
  fn mob_columns(&self) -> usize {
    let two = 2 * MOB_COLUMN_W + MOB_COLUMN_GAP + 2 * LIST_SIDE;
    if self.canvas_w >= two {
      2
    } else {
      1
    }
  }

  /// Draws at the right edge of `ground` how far the list of creatures is
  /// scrolled, and how much of it is in view. A list that is in view as a
  /// whole has no bar.
  fn mob_scroll_bar(
    &self,
    frame: &mut UiFrame,
    ground: UiRect,
    scroll: usize,
  ) {
    let most = self.mob_scroll_most() as i32;
    if most == 0 {
      return;
    }
    let shown = self.mob_rows_visible() as i32;
    let height = ground.h * shown / (shown + most);
    let at = (scroll as i32).min(most);
    let y = ground.y + (ground.h - height) * at / most;
    let x = ground.x + ground.w - SCROLL_BAR_W;
    frame.push(UiPrim::Fill {
      rect: UiRect::new(x, y, SCROLL_BAR_W, height),
      argb: CREATIVE_THUMB_ARGB,
    });
  }
}

/// What a volume slider says at `level`: the percent, or "Off" at 0.
fn volume_text(level: f32) -> String {
  let percent = (level * 100.0).round();
  if percent <= 0.0 {
    "Off".to_string()
  } else {
    format!("{percent}%")
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The canvases the screens are tried on: the least one, the last one
  /// with a single column, the first with two, and two larger ones.
  const CANVASES: [(i32, i32); 5] =
    [(320, 240), (467, 240), (468, 240), (480, 270), (1920, 1080)];

  /// The layout of `canvas` outside a world.
  fn layout(canvas: (i32, i32)) -> ScreenLayout {
    ScreenLayout::new(canvas, (0, 0), false, 0.0)
  }

  /// The areas and the labels of the sliders of `frame`.
  fn sliders(frame: &UiFrame) -> Vec<(UiRect, String)> {
    let prims = frame.prims.iter();
    prims
      .filter_map(|prim| match prim {
        UiPrim::Slider { rect, label, .. } => Some((*rect, label.clone())),
        _ => None,
      })
      .collect()
  }

  /// The areas of the sliders and the buttons of `frame`, which must lie on
  /// `canvas` and clear of each other.
  fn assert_clear(frame: &UiFrame, canvas: (i32, i32)) {
    let prims = frame.prims.iter();
    let areas: Vec<UiRect> = prims
      .filter_map(|prim| match prim {
        UiPrim::Slider { rect, .. } | UiPrim::Button { rect, .. } => {
          Some(*rect)
        }
        _ => None,
      })
      .collect();
    for (index, a) in areas.iter().enumerate() {
      assert!(a.x >= 0 && a.x + a.w <= canvas.0, "{a:?} on {canvas:?}");
      assert!(a.y >= 0 && a.y + a.h <= canvas.1, "{a:?} on {canvas:?}");
      for b in &areas[index + 1..] {
        let beside = a.x + a.w <= b.x || b.x + b.w <= a.x;
        let above = a.y + a.h <= b.y || b.y + b.h <= a.y;
        assert!(beside || above, "{a:?} and {b:?} on {canvas:?}");
      }
    }
  }

  #[test]
  fn r609_a_slider_says_its_percent_or_off() {
    assert_eq!(volume_text(0.0), "Off");
    assert_eq!(volume_text(0.05), "5%");
    assert_eq!(volume_text(0.35), "35%");
    assert_eq!(volume_text(1.0), "100%");
    assert_eq!(volume_text(2.0), "200%");
  }

  #[test]
  fn r609_the_sounds_screen_has_a_slider_for_each_group_two_in_a_row() {
    let mut volumes = SoundVolumes::default();
    volumes.set_group(SoundGroup::Hostile, 0.35);
    volumes.set_group(SoundGroup::Ambient, 0.0);
    for canvas in CANVASES {
      let frame = layout(canvas).sounds(&volumes);
      assert_clear(&frame, canvas);
      let found = sliders(&frame);
      let labels: Vec<&str> =
        found.iter().map(|(_, label)| label.as_str()).collect();
      let want = [
        "Master Volume: 100%",
        "Music: 100%",
        "Hostile Mobs: 35%",
        "Friendly Mobs: 100%",
        "Blocks: 100%",
        "Players: 100%",
        "Ambient: Off",
      ];
      assert_eq!(labels, want);
      assert_eq!(found[0].0.y, found[1].0.y, "two in a row");
      for (rect, label) in &found {
        assert!(text_width(label) < rect.w, "{label}");
      }
    }
  }

  #[test]
  fn r609_every_creature_has_its_egg_its_name_and_its_slider() {
    let c = Content::get();
    let mut volumes = SoundVolumes::default();
    volumes.set_mob(MobKind::Zombie, 0.0);
    volumes.set_mob(MobKind::Skeleton, 2.0);
    for canvas in CANVASES {
      let screen = layout(canvas);
      let mut seen: Vec<MobKind> = Vec::new();
      for scroll in 0..=screen.mob_scroll_most() {
        let frame = screen.mob_sounds(&volumes, scroll, c);
        assert_clear(&frame, canvas);
        let mobs = screen.mobs_in_view(scroll);
        let eggs: Vec<ItemKind> = frame
          .prims
          .iter()
          .filter_map(|prim| match prim {
            UiPrim::Item { stack, .. } => Some(stack.def(c).kind),
            _ => None,
          })
          .collect();
        let want: Vec<ItemKind> =
          mobs.iter().map(|kind| ItemKind::SpawnEgg(*kind)).collect();
        assert_eq!(eggs, want, "the picture of each");
        let found = sliders(&frame);
        assert_eq!(found.len(), mobs.len());
        for (kind, (rect, label)) in mobs.iter().zip(&found) {
          assert_eq!(*label, volume_text(volumes.mob_slider(*kind)));
          let name = c.mob(*kind).display_name;
          let at = frame.prims.iter().find_map(|prim| match prim {
            UiPrim::Label { x, y, text, .. } if text == name => {
              Some((*x, *y))
            }
            _ => None,
          });
          let (x, y) = at.expect("the name is drawn");
          assert!(x + text_width(name) < rect.x, "{name} has room");
          assert!(y > rect.y && y < rect.y + rect.h, "{name} is beside");
        }
        seen.extend(mobs);
      }
      for kind in MobKind::ALL {
        assert!(seen.contains(&kind), "{kind:?} on {canvas:?}");
      }
    }
  }

  #[test]
  fn r609_the_hostile_ones_come_first_and_a_wide_canvas_has_two_columns() {
    let small = layout((320, 240));
    let first = small.mobs_in_view(0);
    let hostile = [
      MobKind::Zombie,
      MobKind::Skeleton,
      MobKind::Creeper,
      MobKind::WitherSkeleton,
      MobKind::Vex,
      MobKind::ZombieVillager,
      MobKind::Witch,
    ];
    assert_eq!(first, hostile, "seven rows of one column");
    assert_eq!(small.mob_scroll_most(), MobKind::ALL.len() - 7);
    assert_eq!(small.mobs_in_view(1)[0], MobKind::Skeleton);
    let last = small.mobs_in_view(99);
    assert_eq!(last.len(), 7, "the last places are taken");
    assert_eq!(last.last(), Some(&MobKind::Mooshroom));
    let wide = layout((468, 240));
    let two = wide.mobs_in_view(1);
    assert_eq!(two.len(), 14);
    assert_eq!(two[0], MobKind::Creeper, "a row has two of them");
    assert_eq!(layout((467, 240)).mobs_in_view(0).len(), 7);
    let large = layout((1920, 1080));
    assert_eq!(large.mob_scroll_most(), 0);
    assert_eq!(large.mobs_in_view(0).len(), MobKind::ALL.len());
  }

  #[test]
  fn r609_a_ground_of_half_black_lies_behind_the_list() {
    let volumes = SoundVolumes::default();
    for canvas in CANVASES {
      let screen = layout(canvas);
      let frame = screen.mob_sounds(&volumes, 0, Content::get());
      let fills: Vec<(UiRect, u32)> = frame
        .prims
        .iter()
        .filter_map(|prim| match prim {
          UiPrim::Fill { rect, argb } => Some((*rect, *argb)),
          _ => None,
        })
        .collect();
      let (ground, argb) = fills[0];
      assert_eq!(argb, 0x8000_0000);
      assert!(ground.x >= 0 && ground.x + ground.w <= canvas.0);
      for prim in &frame.prims {
        match prim {
          UiPrim::Slider { rect, .. } => {
            assert!(rect.x > ground.x && rect.y > ground.y);
            assert!(rect.x + rect.w < ground.x + ground.w);
            assert!(rect.y + rect.h < ground.y + ground.h);
          }
          UiPrim::Button { rect, .. } => {
            assert!(rect.y >= ground.y + ground.h, "it is clear of it");
          }
          _ => {}
        }
      }
      // The bar beside the list goes from its top to its end.
      let most = screen.mob_scroll_most();
      assert_eq!(fills.len(), if most == 0 { 1 } else { 2 });
      if most > 0 {
        let bar = fills[1].0;
        assert_eq!(bar.y, ground.y);
        let end = screen.mob_sounds(&volumes, most, Content::get());
        let low = end.prims.iter().any(|prim| {
          matches!(prim, UiPrim::Fill { rect, .. }
            if rect.w == SCROLL_BAR_W
              && rect.y + rect.h == ground.y + ground.h)
        });
        assert!(low, "the bar is at the end on {canvas:?}");
      }
    }
  }
}
