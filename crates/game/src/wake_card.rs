//! WakeCard: what the screen of the bath says of a place where he can wake
//! (docs/aether_design.md, 11.2; R620). All words are plain ASCII and our
//! own (APPROX).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::FRAC_PI_4;

use haiku_content::{Content, PropertyKey};
use haiku_core::{text_width, BlockPos, DimensionId, GLYPH_ADVANCE};
use haiku_player::RespawnKind;
use haiku_world::LandMap;

use crate::point_state::PointState;
use crate::wake_at::WakeAt;
use crate::wake_point::WakePoint;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The light at a bed (APPROX, R620).
const BED_LIGHT: u32 = 0xFF_E7A0;

/// The light at an anchor (APPROX, R620).
const ANCHOR_LIGHT: u32 = 0xE7_A6FF;

/// The light at an anchor without a charge: that of `ANCHOR_LIGHT`, pale as
/// the mist (APPROX, R620).
const WEAK_LIGHT: u32 = 0xEE_DAFE;

/// The light at the spawn of the world (APPROX, R620).
const SPAWN_LIGHT: u32 = 0xC9_F4FF;

/// The light where nothing is left: the mist, so that it is hardly seen
/// (APPROX, R620).
const NO_LIGHT: u32 = 0xF1_F4FD;

/// The name of the spawn of the world.
const SPAWN_NAME: &str = "Where you began";

/// The name of a place whose map is not there yet.
const NO_NAME: &str = "Somewhere";

/// What a sentence calls land that no map names.
const NO_LAND: &str = "wide land";

/// The end of a direction in a sentence, which goes first after the night
/// when the sentence is too wide.
const OF_THE_SPAWN: &str = " of where you began";

/// In the place of a direction for all that lies near the spawn.
const BESIDE: &str = "beside where you began";

/// The beginning of the part of a sentence that tells the night.
const LAY_HERE: &str = " You last lay here ";

/// What stands at the end of words that have no room.
const DOTS: &str = "...";

/// Nearer than so many blocks a place lies beside the spawn (APPROX, R620).
const BESIDE_BLOCKS: f64 = 24.0;

/// The eight directions, from the north by the east.
const DIRECTIONS: [&str; 8] = [
  "north",
  "north-east",
  "east",
  "south-east",
  "south",
  "south-west",
  "west",
  "north-west",
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the screen of the bath shows of one place where he can wake (R620).
#[derive(Clone, Debug, PartialEq)]
pub struct WakeCard {
  /// The place.
  pub at: WakeAt,
  /// The name under the island: the biome, for most of them.
  pub name: String,
  /// The line under the name.
  pub line: String,
  /// The sentence at the foot of the screen. `told_in` shortens it.
  pub told: String,
  /// The colour of the light at the place, `0xRRGGBB`.
  pub light: u32,
  /// Whether he can wake there. It is false only where the map says that
  /// the bed or the anchor is gone.
  pub open: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WakeCard {
  /// The card of the place `p`, of which `map` is there or not and says
  /// `state`. `spawn` is the spawn of the world, from which the way is told,
  /// and `today` the day of the clock.
  pub(crate) fn of(
    p: &WakePoint,
    map: Option<&LandMap>,
    state: PointState,
    spawn: BlockPos,
    today: u64,
    c: &Content,
  ) -> WakeCard {
    let biome = map
      .and_then(LandMap::biome)
      .map(|biome| c.biome(biome).display_name);
    let named = biome.unwrap_or(NO_NAME);
    let land = biome.unwrap_or(NO_LAND);
    let Some(kind) = p.kind else {
      let told = if state == PointState::Coming {
        coming()
      } else {
        "Here you first opened your eyes in this world.".to_owned()
      };
      return WakeCard {
        at: p.at,
        name: SPAWN_NAME.to_owned(),
        line: named.to_owned(),
        told,
        light: SPAWN_LIGHT,
        open: true,
      };
    };
    let charges = map
      .and_then(LandMap::mark)
      .and_then(|mark| c.blocks.value(mark, PropertyKey::Charges));
    let empty = !matches!(charges, Some(n) if n > 0);
    let (line, told, light) = match (state, kind) {
      (PointState::Gone, _) => {
        let what = match kind {
          RespawnKind::Bed => "bed",
          RespawnKind::Anchor => "anchor",
        };
        (
          "nothing is left here".to_owned(),
          format!("The {what} is gone. You cannot wake here."),
          NO_LIGHT,
        )
      }
      (PointState::Unread, _) => (
        "nobody can say".to_owned(),
        "Nobody can say what is left here. You may try.".to_owned(),
        light_of(kind),
      ),
      (PointState::Coming, _) => {
        let line = own_line(p, kind).unwrap_or_else(|| match kind {
          RespawnKind::Bed => way_line(p.pos, spawn),
          RespawnKind::Anchor => "in the Nether".to_owned(),
        });
        (line, coming(), light_of(kind))
      }
      (PointState::Stands, RespawnKind::Bed) => {
        let deep = map.map_or(0, LandMap::depth_of_point);
        let (line, told) = bed_words(p, land, deep, spawn, today);
        (line, told, BED_LIGHT)
      }
      (PointState::Stands, RespawnKind::Anchor) => {
        let (line, told) = anchor_words(p, land, charges);
        (line, told, if empty { WEAK_LIGHT } else { ANCHOR_LIGHT })
      }
    };
    WakeCard {
      at: p.at,
      name: named.to_owned(),
      line,
      told,
      light,
      open: state != PointState::Gone,
    }
  }

  /// Gives each card that has the name and the line of one before it
  /// another line, so that no two say the same: the night in which he last
  /// lay there, or else the way from `spawn`, or the cell. `points` are the
  /// places of the cards, in the same order.
  ///
  /// # Panics
  ///
  /// When there is not one place for each card.
  pub(crate) fn set_apart(
    cards: &mut [WakeCard],
    points: &[WakePoint],
    spawn: BlockPos,
    today: u64,
  ) {
    assert_eq!(cards.len(), points.len(), "each place has its card");
    for (i, p) in points.iter().enumerate() {
      let name = &cards[i].name;
      let taken = |line: &str| {
        let mut before = cards[..i].iter();
        before.any(|card| card.name == *name && card.line == line)
      };
      if !taken(&cards[i].line) {
        continue;
      }
      let other = other_lines(p, spawn, today)
        .into_iter()
        .find(|line| !taken(line));
      if let Some(line) = other {
        cards[i].line = line;
      }
    }
  }

  /// The sentence as far as `width` units have room for it. One that is too
  /// wide loses first the night, then " of where you began", and then it
  /// ends in dots.
  pub(crate) fn told_in(&self, width: i32) -> String {
    let mut told = self.told.clone();
    if text_width(&told) > width {
      if let Some(end) = told.find(LAY_HERE) {
        told.truncate(end);
      }
    }
    if text_width(&told) > width {
      told = told.replacen(OF_THE_SPAWN, "", 1);
    }
    cut(&told, width)
  }

  /// The name as far as `width` units have room for it at `scale`.
  pub(crate) fn name_in(&self, width: i32, scale: u32) -> String {
    cut(&self.name, width / scale as i32)
  }

  /// The line as far as `width` units have room for it.
  pub(crate) fn line_in(&self, width: i32) -> String {
    cut(&self.line, width)
  }
}

/// The sentence of a place whose map is not there yet.
fn coming() -> String {
  "The land is still coming out of the clouds. You can wake here all the \
   same."
    .to_owned()
}

/// The light of a bed or of an anchor of which no more is known.
fn light_of(kind: RespawnKind) -> u32 {
  match kind {
    RespawnKind::Bed => BED_LIGHT,
    RespawnKind::Anchor => ANCHOR_LIGHT,
  }
}

/// The line of the bed in which he fell asleep and that of his respawn
/// point; `None` for every other home.
fn own_line(p: &WakePoint, kind: RespawnKind) -> Option<String> {
  let line = match kind {
    _ if p.asleep_here => "you lie here, asleep",
    _ if !p.yours => return None,
    RespawnKind::Bed => "your bed",
    RespawnKind::Anchor => "your anchor",
  };
  Some(line.to_owned())
}

/// The line and the sentence of a bed that stands in `land`, `deep` blocks
/// under it or, with 0, on it.
fn bed_words(
  p: &WakePoint,
  land: &str,
  deep: i32,
  spawn: BlockPos,
  today: u64,
) -> (String, String) {
  let way = way_line(p.pos, spawn);
  let from_spawn = if way == BESIDE {
    way.clone()
  } else {
    format!("{way}{OF_THE_SPAWN}")
  };
  if let Some(line) = own_line(p, RespawnKind::Bed) {
    let told = if p.asleep_here {
      format!("You lie asleep in the {land}, {from_spawn}.")
    } else {
      format!("Your bed, in the {land}, {from_spawn}.")
    };
    return (line, told);
  }
  if deep > 0 {
    let told =
      format!("A bed {deep} blocks under the {land}, {from_spawn}.");
    return ("deep under the ground".to_owned(), told);
  }
  let mut told = format!("A bed in the {land}, {from_spawn}.");
  if let Some(night) = night(p.day, today) {
    told.push_str(&format!("{LAY_HERE}{night}."));
  }
  (way, told)
}

/// The line and the sentence of an anchor that stands in `land` and holds
/// `charges`. `None` counts as none, as of a bed in the place of an anchor.
fn anchor_words(
  p: &WakePoint,
  land: &str,
  charges: Option<u8>,
) -> (String, String) {
  let own = own_line(p, RespawnKind::Anchor);
  let whose = if own.is_some() {
    "Your anchor,"
  } else {
    "An anchor"
  };
  let (line, told) = match charges {
    Some(n) if n > 0 => {
      let left = if n == 1 { "charge" } else { "charges" };
      let told = format!(
        "{whose} in the {land}, in the Nether, with {n} {left} left."
      );
      ("in the Nether", told)
    }
    _ => {
      let told = format!(
        "{whose} in the {land}. It is empty, but you can wake here."
      );
      ("its light is weak", told)
    }
  };
  (own.unwrap_or_else(|| line.to_owned()), told)
}

/// How far `pos` lies from `spawn` and in which of the eight directions, or
/// that it lies beside it. Its height does not count.
fn way_line(pos: BlockPos, spawn: BlockPos) -> String {
  let east = f64::from(pos.x) - f64::from(spawn.x);
  let south = f64::from(pos.z) - f64::from(spawn.z);
  let far = east.hypot(south);
  if far < BESIDE_BLOCKS {
    return BESIDE.to_owned();
  }
  let eighths = (east.atan2(-south) / FRAC_PI_4).round() as i32;
  let direction = DIRECTIONS[eighths.rem_euclid(8) as usize];
  format!("{far:.0} blocks {direction}")
}

/// When he lay in a home that he used last on the day `day`, or `None` when
/// nobody knows. A day after `today`, as `/time` can make it, is today.
fn night(day: Option<u64>, today: u64) -> Option<String> {
  let ago = today.saturating_sub(day?);
  Some(match ago {
    0 => "today".to_owned(),
    1 => "last night".to_owned(),
    _ => format!("{ago} nights ago"),
  })
}

/// The lines that tell the place `p` from another one with the same words,
/// the best first. The last one is that of no other place.
fn other_lines(p: &WakePoint, spawn: BlockPos, today: u64) -> Vec<String> {
  let BlockPos { x, y, z } = p.pos;
  let mut lines = Vec::new();
  if let Some(night) = night(p.day, today) {
    lines.push(format!("last here {night}"));
  }
  if p.dimension == DimensionId::Overworld {
    lines.push(way_line(p.pos, spawn));
    lines.push(format!("at {x}, {y}, {z}"));
  } else {
    lines.push(format!("Nether {x}, {y}, {z}"));
  }
  lines
}

/// `text` as far as `width` units have room for it, with dots at its end
/// where something is left out.
fn cut(text: &str, width: i32) -> String {
  if text_width(text) <= width {
    return text.to_owned();
  }
  let room = usize::try_from(width / GLYPH_ADVANCE)
    .expect("words have a width of 0 or more");
  let kept = room.saturating_sub(DOTS.len());
  let kept: String = text.chars().take(kept).collect();
  format!("{}{DOTS}", kept.trim_end())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{Biome, BlockKind, BlockStateId, DyeColor, RockKind};
  use haiku_world::Chunk;
  use std::collections::HashSet;

  const SPAWN: BlockPos = BlockPos::new(0, 64, 0);
  const TODAY: u64 = 12;

  /// A bed of the Overworld at `pos`, used last on `day`.
  fn bed(pos: BlockPos, day: Option<u64>) -> WakePoint {
    WakePoint {
      at: WakeAt::Home(DimensionId::Overworld, pos),
      dimension: DimensionId::Overworld,
      pos,
      kind: Some(RespawnKind::Bed),
      day,
      yours: false,
      asleep_here: false,
    }
  }

  /// An anchor of the Nether.
  fn anchor() -> WakePoint {
    let pos = BlockPos::new(8, 100, 8);
    WakePoint {
      at: WakeAt::Home(DimensionId::Nether, pos),
      dimension: DimensionId::Nether,
      kind: Some(RespawnKind::Anchor),
      ..bed(pos, None)
    }
  }

  /// The spawn of the world.
  fn spawn() -> WakePoint {
    WakePoint {
      at: WakeAt::WorldSpawn,
      kind: None,
      ..bed(SPAWN, None)
    }
  }

  /// The state of a block of `kind`.
  fn state(kind: BlockKind) -> BlockStateId {
    Content::get().blocks.default_state(kind)
  }

  /// An anchor that holds `charges`.
  fn charged(charges: u8) -> BlockStateId {
    let bare = state(BlockKind::RespawnAnchor);
    let blocks = &Content::get().blocks;
    blocks.with_value(bare, PropertyKey::Charges, charges)
  }

  /// The map of `p` in `biome` with the block `mark` at the place itself,
  /// a stone under it and `cover` stones over it.
  fn land(
    p: &WakePoint,
    biome: Biome,
    mark: BlockStateId,
    cover: i32,
  ) -> LandMap {
    let c = Content::get();
    let heights = p.dimension.dimension_type().heights;
    let mut chunk = Chunk::new(p.pos.chunk(), heights);
    for cell in 0..16 {
      chunk.set_biome(cell % 4, cell / 4, biome);
    }
    let lx = p.pos.x.rem_euclid(16) as u8;
    let lz = p.pos.z.rem_euclid(16) as u8;
    let stone = state(BlockKind::Rock(RockKind::Stone));
    chunk.set_raw(lx, p.pos.y - 1, lz, stone, c);
    chunk.set_raw(lx, p.pos.y, lz, mark, c);
    for up in 1..=cover {
      chunk.set_raw(lx, p.pos.y + up, lz, stone, c);
    }
    let mut map = LandMap::new(p.pos, p.dimension == DimensionId::Nether);
    map.take(&chunk, c);
    map
  }

  /// The card of `p`, whose map says `state`.
  fn card(
    p: &WakePoint,
    map: Option<&LandMap>,
    state: PointState,
  ) -> WakeCard {
    WakeCard::of(p, map, state, SPAWN, TODAY, Content::get())
  }

  /// Checks the name, the line, the sentence and the light of the card of
  /// `p`, and that he can wake there.
  fn assert_card(p: &WakePoint, map: &LandMap, want: [&str; 3], light: u32) {
    let card = card(p, Some(map), PointState::Stands);
    let said = [&card.name, &card.line, &card.told].map(String::as_str);
    assert_eq!(said, want);
    assert_eq!((card.at, card.light, card.open), (p.at, light, true));
  }

  #[test]
  fn r620_each_place_is_told_in_the_words_of_the_design() {
    let sheets = state(BlockKind::Bed(DyeColor::White));
    let east = BlockPos::new(340, 64, 0);
    let mut p = bed(east, Some(TODAY));
    p.yours = true;
    p.asleep_here = true;
    let map = land(&p, Biome::CherryGrove, sheets, 0);
    let want = [
      "Cherry Grove",
      "you lie here, asleep",
      "You lie asleep in the Cherry Grove, 340 blocks east of where you \
       began.",
    ];
    assert_card(&p, &map, want, 0xFF_E7A0);
    p.asleep_here = false;
    let want = [
      "Cherry Grove",
      "your bed",
      "Your bed, in the Cherry Grove, 340 blocks east of where you began.",
    ];
    assert_card(&p, &map, want, 0xFF_E7A0);
    // 877 blocks east and as many north are 1,240.3.
    let p = bed(BlockPos::new(877, 80, -877), Some(TODAY - 1));
    let map = land(&p, Biome::Taiga, sheets, 0);
    let want = [
      "Taiga",
      "1240 blocks north-east",
      "A bed in the Taiga, 1240 blocks north-east of where you began. You \
       last lay here last night.",
    ];
    assert_card(&p, &map, want, 0xFF_E7A0);
    let p = bed(BlockPos::new(-80, 20, 0), Some(TODAY));
    let map = land(&p, Biome::Forest, sheets, 41);
    let want = [
      "Forest",
      "deep under the ground",
      "A bed 41 blocks under the Forest, 80 blocks west of where you began.",
    ];
    assert_card(&p, &map, want, 0xFF_E7A0);
  }

  #[test]
  fn r620_an_anchor_tells_its_charges_and_the_spawn_its_biome() {
    let p = anchor();
    for (charges, line, told, light) in [
      (
        2,
        "in the Nether",
        "An anchor in the Crimson Forest, in the Nether, with 2 charges \
         left.",
        0xE7_A6FF,
      ),
      (
        1,
        "in the Nether",
        "An anchor in the Crimson Forest, in the Nether, with 1 charge \
         left.",
        0xE7_A6FF,
      ),
      (
        0,
        "its light is weak",
        "An anchor in the Crimson Forest. It is empty, but you can wake \
         here.",
        WEAK_LIGHT,
      ),
    ] {
      let map = land(&p, Biome::CrimsonForest, charged(charges), 0);
      assert_card(&p, &map, ["Crimson Forest", line, told], light);
    }
    let own = WakePoint { yours: true, ..p };
    let map = land(&own, Biome::CrimsonForest, charged(4), 0);
    let want = [
      "Crimson Forest",
      "your anchor",
      "Your anchor, in the Crimson Forest, in the Nether, with 4 charges \
       left.",
    ];
    assert_card(&own, &map, want, 0xE7_A6FF);
    let p = spawn();
    let map = land(&p, Biome::Meadow, BlockStateId::AIR, 0);
    let want = [
      "Where you began",
      "Meadow",
      "Here you first opened your eyes in this world.",
    ];
    assert_card(&p, &map, want, 0xC9_F4FF);
  }

  #[test]
  fn r620_a_place_says_what_its_map_does_not_know_or_no_longer_finds() {
    let p = bed(BlockPos::new(0, 70, 300), Some(3));
    let map = land(&p, Biome::Desert, BlockStateId::AIR, 0);
    let gone = card(&p, Some(&map), PointState::Gone);
    assert_eq!((gone.name.as_str(), gone.open), ("Desert", false));
    assert_eq!(gone.line, "nothing is left here");
    assert_eq!(gone.told, "The bed is gone. You cannot wake here.");
    let gone = card(&anchor(), Some(&map), PointState::Gone);
    assert_eq!(gone.told, "The anchor is gone. You cannot wake here.");
    // The region was missing or damaged: a map without the own chunk.
    let bare = LandMap::new(p.pos, false);
    let unread = card(&p, Some(&bare), PointState::Unread);
    assert_eq!((unread.name.as_str(), unread.open), ("Somewhere", true));
    assert_eq!(unread.line, "nobody can say");
    let told = "Nobody can say what is left here. You may try.";
    assert_eq!(unread.told, told);
    // No map yet: the way, or the line of the home that is his.
    let told = "The land is still coming out of the clouds. You can wake \
                here all the same.";
    let own = WakePoint { yours: true, ..p };
    let asleep = WakePoint {
      asleep_here: true,
      ..own
    };
    for (p, name, line) in [
      (p, "Somewhere", "300 blocks south"),
      (own, "Somewhere", "your bed"),
      (asleep, "Somewhere", "you lie here, asleep"),
      (anchor(), "Somewhere", "in the Nether"),
      (spawn(), "Where you began", "Somewhere"),
    ] {
      let coming = card(&p, None, PointState::Coming);
      let said = (coming.name.as_str(), coming.line.as_str());
      assert_eq!(said, (name, line));
      assert_eq!((coming.told.as_str(), coming.open), (told, true));
    }
  }

  #[test]
  fn r620_eight_directions_and_what_lies_near_is_beside() {
    let spawn = BlockPos::new(100, 64, -50);
    for (east, south, line) in [
      (0, -100, "100 blocks north"),
      (71, -71, "100 blocks north-east"),
      (100, 0, "100 blocks east"),
      (71, 71, "100 blocks south-east"),
      (0, 100, "100 blocks south"),
      (-71, 71, "100 blocks south-west"),
      (-100, 0, "100 blocks west"),
      (-71, -71, "100 blocks north-west"),
      (30, -100, "104 blocks north"),
      (0, 24, "24 blocks south"),
      (0, 23, "beside where you began"),
      (0, 0, "beside where you began"),
    ] {
      assert_eq!(way_line(spawn.add(east, 90, south), spawn), line);
    }
    let near = bed(BlockPos::new(5, 64, 5), None);
    let sheets = state(BlockKind::Bed(DyeColor::White));
    let map = land(&near, Biome::Plains, sheets, 0);
    let told = card(&near, Some(&map), PointState::Stands).told;
    assert_eq!(told, "A bed in the Plains, beside where you began.");
  }

  #[test]
  fn r620_the_nights_are_counted_by_the_clock() {
    for (day, said) in [
      (Some(12), Some("today")),
      (Some(11), Some("last night")),
      (Some(9), Some("3 nights ago")),
      // The clock was set back.
      (Some(400), Some("today")),
      (None, None),
    ] {
      assert_eq!(night(day, TODAY).as_deref(), said, "{day:?}");
    }
  }

  #[test]
  fn r620_no_two_cards_say_the_same() {
    // Rows of beds far out, 20 blocks apart, so that many of them lie the
    // same way, in one biome and used in the same few nights.
    let sheets = state(BlockKind::Bed(DyeColor::White));
    let points: Vec<WakePoint> = (0..64)
      .map(|i| {
        let pos = BlockPos::new(20_000 + 20 * (i / 16), 64, 20 * (i % 16));
        bed(pos, (i % 3 != 0).then_some(9 + i as u64 % 2))
      })
      .chain([anchor(), spawn()])
      .collect();
    for deep in [0, 30] {
      for state in [
        PointState::Coming,
        PointState::Stands,
        PointState::Gone,
        PointState::Unread,
      ] {
        let mut cards: Vec<WakeCard> = points
          .iter()
          .map(|p| {
            let map = land(p, Biome::Plains, sheets, deep);
            let known = state != PointState::Coming;
            card(p, known.then_some(&map), state)
          })
          .collect();
        let first = cards[0].line.clone();
        WakeCard::set_apart(&mut cards, &points, SPAWN, TODAY);
        let said: HashSet<(&str, &str)> = cards
          .iter()
          .map(|card| (card.name.as_str(), card.line.as_str()))
          .collect();
        assert_eq!(said.len(), points.len(), "{state:?}, {deep} deep");
        assert_eq!(cards[0].line, first, "the first one keeps its line");
        // The second bed was used 2 nights ago, and says that first.
        assert_eq!(cards[1].line, "last here 2 nights ago", "{state:?}");
      }
    }
  }

  #[test]
  fn r620_a_sentence_loses_the_night_then_the_spawn_and_then_its_end() {
    let p = bed(BlockPos::new(877, 80, -877), Some(TODAY - 1));
    let sheets = state(BlockKind::Bed(DyeColor::White));
    let map = land(&p, Biome::Taiga, sheets, 0);
    let card = card(&p, Some(&map), PointState::Stands);
    // 92, 62 and 43 letters, 6 units each.
    for (width, told) in [
      (552, card.told.as_str()),
      (
        551,
        "A bed in the Taiga, 1240 blocks north-east of where you began.",
      ),
      (371, "A bed in the Taiga, 1240 blocks north-east."),
      (257, "A bed in the Taiga, 1240 blocks north-e..."),
    ] {
      let shown = card.told_in(width);
      assert_eq!(shown, told);
      assert!(text_width(&shown) <= width);
    }
    let long = WakeCard {
      name: "Windswept Gravelly Hills".to_owned(),
      ..card
    };
    assert_eq!(long.name_in(276, 2), "Windswept Gravelly H...");
    assert_eq!(long.name_in(144, 1), "Windswept Gravelly Hills");
    assert_eq!(long.line_in(144), "1240 blocks north-east");
    assert_eq!(cut("one two three", 6 * 7), "one...");
  }
}
