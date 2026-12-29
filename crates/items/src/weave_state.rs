//! WeaveState: the three slots of the Loom, the pattern that is chosen, and
//! the banner that comes of them (6.10.1, L2740, L5529; R652).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BannerArms, BannerLayer, BannerPattern, Content, DyeColor, ItemKind,
  PatternItem, FREE_PATTERNS,
};

use crate::{ItemStack, SlotRef};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The buttons with a pattern in one row of the Loom's window.
pub const WEAVE_COLUMNS: usize = 4;

/// The rows of them that are seen at a time.
pub const WEAVE_ROWS: usize = 4;

/// Every pattern, in one place, of which the Loom offers a part.
static PATTERNS: [BannerPattern; 42] = BannerPattern::ALL;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The inputs of the Loom: a banner, a dye, and a pattern item, which only
/// the ten patterns of L2742 need. One use takes one banner and one dye and
/// gives the banner with one layer more; the pattern item stays (APPROX,
/// R652: the document leaves the rules of the Loom to a section that has
/// none, L2780).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WeaveState {
  banner: Option<ItemStack>,
  dye: Option<ItemStack>,
  pattern: Option<ItemStack>,
  /// The pattern that was clicked last. It counts while it is offered.
  picked: Option<BannerPattern>,
  /// The first row of the patterns that the window shows. It lies here since
  /// the window of a menu has no state of its own.
  row: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WeaveState {
  /// The stack in input slot `s`, or `None` when it is empty.
  ///
  /// # Panics
  ///
  /// When `s` is not one of the three inputs.
  pub fn slot(&self, s: SlotRef) -> Option<&ItemStack> {
    match s {
      SlotRef::WeaveBanner => self.banner.as_ref(),
      SlotRef::WeaveDye => self.dye.as_ref(),
      SlotRef::WeavePattern => self.pattern.as_ref(),
      other => panic!("{other:?} is not an input of the Loom"),
    }
  }

  /// The input slot `s`, for writing.
  ///
  /// # Panics
  ///
  /// When `s` is not one of the three inputs.
  pub(crate) fn slot_mut(&mut self, s: SlotRef) -> &mut Option<ItemStack> {
    match s {
      SlotRef::WeaveBanner => &mut self.banner,
      SlotRef::WeaveDye => &mut self.dye,
      SlotRef::WeavePattern => &mut self.pattern,
      other => panic!("{other:?} is not an input of the Loom"),
    }
  }

  /// Whether the banner in the Loom has no room for a further layer (L2740).
  pub fn is_full(&self, c: &Content) -> bool {
    self.arms(c).is_some_and(|arms| arms.is_full())
  }

  /// The patterns that the Loom offers for what lies in it, in the order of
  /// its buttons: with a banner that has room and a dye the 32 that need no
  /// item, or with a pattern item in its slot only that one; else none.
  pub fn offers(&self, c: &Content) -> &'static [BannerPattern] {
    let ready = self.arms(c).is_some_and(|arms| !arms.is_full())
      && self.dye_color(c).is_some();
    if !ready {
      return &[];
    }
    let Some(item) = self.pattern_item(c) else {
      return &PATTERNS[..FREE_PATTERNS];
    };
    let at = usize::from(item.pattern().code());
    &PATTERNS[at..=at]
  }

  /// The pattern in effect: the one that was clicked, while it is offered,
  /// or the only one there is, which needs no click (APPROX, R652).
  pub fn choice(&self, c: &Content) -> Option<BannerPattern> {
    match self.offers(c) {
      [only] => Some(*only),
      offers => self.picked.filter(|p| offers.contains(p)),
    }
  }

  /// Picks the offer `index`. One past the offers picks nothing.
  pub(crate) fn pick(&mut self, index: usize, c: &Content) {
    if let Some(pattern) = self.offers(c).get(index) {
      self.picked = Some(*pattern);
    }
  }

  /// The last row that the window can begin with, 0 when it shows all.
  pub fn last_row(&self, c: &Content) -> usize {
    let rows = self.offers(c).len().div_ceil(WEAVE_COLUMNS);
    rows.saturating_sub(WEAVE_ROWS)
  }

  /// The row that the window begins with.
  pub fn first_row(&self, c: &Content) -> usize {
    self.row.min(self.last_row(c))
  }

  /// Has the window begin with `row`, or with the last that it can.
  pub(crate) fn scroll_to(&mut self, row: usize, c: &Content) {
    self.row = row.min(self.last_row(c));
  }

  /// The colours of the field and of the dye, or None without both.
  pub fn colours(&self, c: &Content) -> Option<(DyeColor, DyeColor)> {
    Some((self.arms(c)?.field, self.dye_color(c)?))
  }

  /// What the large preview shows: the banner as it would come out, or as
  /// it lies in the Loom while no pattern is in effect, or None without one.
  pub fn preview(&self, c: &Content) -> Option<BannerArms> {
    let arms = self.arms(c)?;
    Some(match (self.choice(c), self.dye_color(c)) {
      (Some(pattern), Some(dye)) => {
        arms.with_layer(BannerLayer { pattern, dye })
      }
      _ => arms,
    })
  }

  /// One use of the Loom: one banner with the chosen pattern over the layers
  /// it had, or None while there is nothing to weave. It keeps its name.
  pub fn result(&self, c: &Content) -> Option<ItemStack> {
    let banner = self.banner.as_ref()?;
    self.choice(c)?;
    let one = ItemStack {
      count: 1,
      ..banner.clone()
    };
    Some(one.with_arms(self.preview(c)?, c))
  }

  /// Uses one banner and one dye. The pattern item stays.
  pub(crate) fn consume(&mut self) {
    for slot in [&mut self.banner, &mut self.dye] {
      if let Some(stack) = slot.as_mut() {
        stack.count -= 1;
        if stack.count == 0 {
          *slot = None;
        }
      }
    }
  }

  /// Empties the three inputs, for closing the menu.
  pub(crate) fn take_inputs(&mut self) -> Vec<ItemStack> {
    let slots = [&mut self.banner, &mut self.dye, &mut self.pattern];
    slots.into_iter().filter_map(Option::take).collect()
  }

  /// What the banner in the Loom shows, or None without one.
  fn arms(&self, c: &Content) -> Option<BannerArms> {
    self.banner.as_ref().and_then(|s| s.shown_arms(c))
  }

  /// The colour of the dye in the Loom, or None without one.
  fn dye_color(&self, c: &Content) -> Option<DyeColor> {
    match self.dye.as_ref()?.def(c).kind {
      ItemKind::Dye(dye) => Some(dye),
      _ => None,
    }
  }

  /// The pattern item in the Loom, or None without one.
  fn pattern_item(&self, c: &Content) -> Option<PatternItem> {
    match self.pattern.as_ref()?.def(c).kind {
      ItemKind::BannerPattern(item) => Some(item),
      _ => None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, MAX_BANNER_LAYERS};

  /// The shared catalog.
  fn content() -> &'static Content {
    Content::get()
  }

  /// `n` banners of `field`.
  fn banner(field: DyeColor, n: u8) -> ItemStack {
    ItemStack::of(ItemKind::Block(BlockKind::Banner(field)), n, content())
  }

  /// A Loom with `banner`, `dyes` white dyes and the sheet of `item`.
  fn loom(
    banner: Option<ItemStack>,
    dyes: u8,
    item: Option<PatternItem>,
  ) -> WeaveState {
    let c = content();
    let white = ItemKind::Dye(DyeColor::White);
    WeaveState {
      banner,
      dye: (dyes > 0).then(|| ItemStack::of(white, dyes, c)),
      pattern: item
        .map(|i| ItemStack::of(ItemKind::BannerPattern(i), 1, c)),
      picked: None,
      row: 0,
    }
  }

  #[test]
  fn r652_a_banner_and_a_dye_bring_the_32_patterns_that_need_no_item() {
    let c = content();
    let red = Some(banner(DyeColor::Red, 1));
    let state = loom(red.clone(), 1, None);
    assert_eq!(state.offers(c), &BannerPattern::ALL[..32], "L2741");
    assert_eq!((state.choice(c), state.result(c)), (None, None));
    assert!(loom(red, 0, None).offers(c).is_empty(), "no dye");
    assert!(loom(None, 1, None).offers(c).is_empty(), "no banner");
  }

  #[test]
  fn r652_a_pattern_item_brings_its_own_pattern_alone() {
    let c = content();
    for item in PatternItem::ALL {
      let state = loom(Some(banner(DyeColor::Red, 1)), 1, Some(item));
      assert_eq!(state.offers(c), &[item.pattern()], "{item:?}");
      let made = state.result(c).expect("the only one needs no click");
      let arms = made.arms.expect("a layer");
      let layers: Vec<BannerLayer> = arms.layers().collect();
      let want = BannerLayer {
        pattern: item.pattern(),
        dye: DyeColor::White,
      };
      assert_eq!(layers, [want]);
    }
  }

  #[test]
  fn r652_one_use_takes_a_banner_and_a_dye_and_adds_a_layer_on_top() {
    let c = content();
    let mut state = loom(Some(banner(DyeColor::Red, 2)), 3, None);
    let chevron = BannerPattern::ALL
      .iter()
      .position(|p| *p == BannerPattern::Chevron)
      .expect("a pattern");
    state.pick(chevron, c);
    let first = state.result(c).expect("a banner with a layer");
    assert_eq!((first.count, first.arms), (1, state.preview(c)));
    state.consume();
    let left = |s| state.slot(s).map(|s: &ItemStack| s.count);
    assert_eq!(left(SlotRef::WeaveBanner), Some(1));
    assert_eq!(left(SlotRef::WeaveDye), Some(2));
    // Put in again, it takes the same pattern as a second layer.
    *state.slot_mut(SlotRef::WeaveBanner) = Some(first);
    let second = state.result(c).expect("a second layer");
    assert_eq!(second.arms.map(|a| a.count()), Some(2));
    state.consume();
    assert_eq!(state.slot(SlotRef::WeaveBanner), None, "used up");
    assert_eq!(state.result(c), None);
  }

  #[test]
  fn r652_a_pick_past_the_offers_picks_nothing() {
    let c = content();
    let mut state = loom(Some(banner(DyeColor::Red, 1)), 1, None);
    state.pick(32, c);
    assert_eq!(state.choice(c), None, "the 33rd needs an item");
  }

  #[test]
  fn r652_the_window_scrolls_as_far_as_there_are_patterns() {
    let c = content();
    let red = || Some(banner(DyeColor::Red, 1));
    let mut state = loom(red(), 1, None);
    assert_eq!((state.first_row(c), state.last_row(c)), (0, 4));
    state.scroll_to(9, c);
    assert_eq!(state.first_row(c), 4);
    // The one pattern of an item is seen at once.
    let sheet = ItemKind::BannerPattern(PatternItem::Flow);
    *state.slot_mut(SlotRef::WeavePattern) =
      Some(ItemStack::of(sheet, 1, c));
    assert_eq!((state.first_row(c), state.last_row(c)), (0, 0));
  }

  #[test]
  fn r652_a_banner_with_six_layers_is_offered_nothing() {
    let c = content();
    let mut arms = BannerArms::plain(DyeColor::Red);
    for pattern in &BannerPattern::ALL[..MAX_BANNER_LAYERS] {
      assert!(!arms.is_full());
      let dye = DyeColor::White;
      arms = arms.with_layer(BannerLayer {
        pattern: *pattern,
        dye,
      });
    }
    let full = banner(DyeColor::Red, 1).with_arms(arms, c);
    let state = loom(Some(full), 1, Some(PatternItem::Globe));
    assert!(state.is_full(c), "L2740");
    assert!(state.offers(c).is_empty());
    assert_eq!(state.result(c), None);
    assert_eq!(state.preview(c), Some(arms), "it still shows the banner");
  }
}
