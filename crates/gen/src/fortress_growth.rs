//! Growth of a fortress: the waiting list, the tries at each exit, the fit
//! test and the stub fallback (Nether Fortress spec 4.1 to 4.4, 6.1 and
//! 6.2).
//!
//! One `Rng` grows one layout, and its draws come in the growth order of
//! spec 4.1. The same plan seed therefore always grows the same pieces.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rng;

use crate::fortress_exit::{exit_family, FortressExit};
use crate::fortress_family::Family;
use crate::fortress_frame::Facing;
use crate::fortress_kind::{FortressKind, BRIDGE_ORDER, CORRIDOR_ORDER};
use crate::fortress_piece::{FortressPiece, STUB_ROW_MAX, STUB_ROW_MIN};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lowest corner of the start piece's box, in growth coordinates:
/// x, pre-shift y and z (Nether Fortress spec 3, point 5, and 4.1).
///
/// The start box spans candidate offsets 2 to 20 on x and z, so its
/// lowest corner lies at layout-local 146 on both. Its lowest layer is at
/// height 64 before the shift.
pub(crate) const START_LO: [i32; 3] = [146, 64, 146];

/// The largest distance, in cells, along x or z from the start corner to
/// an attachment point (Nether Fortress spec 4.3).
pub(crate) const DISTANCE: i32 = 112;

/// The chain length from which a piece passes only stubs to its exits
/// (Nether Fortress spec 4.3).
pub(crate) const CHAIN_MAX: u32 = 30;

/// The tries at one exit before the stub step (Nether Fortress spec 6.1,
/// step 2).
pub(crate) const TRIES: u32 = 5;

/// The lowest bottom of a box, in pre-shift height (Nether Fortress spec
/// 4.2): every box lies wholly above height 10.
pub(crate) const MIN_FLOOR: i32 = 11;

/// The width and depth of the layout envelope, in cells.
///
/// APPROX: the spec gives no limit on a fortress beyond its distance rule,
/// so this envelope is ours. It must equal the x and z sizes of
/// `nether_fortress::ENVELOPE`.
pub(crate) const ENVELOPE_XZ: i32 = 304;

/// The height of the layout envelope, in cells.
///
/// APPROX: as `ENVELOPE_XZ`. It must equal the height of
/// `nether_fortress::ENVELOPE`.
pub(crate) const ENVELOPE_H: i32 = 80;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// Timing: not measured. This unit was written without a build, so the
// estimate (about 1 ms for one layout) stands unchecked.

/// Grows one fortress from `rng` and returns its pieces.
///
/// Index 0 is the start piece (Nether Fortress spec 4.1). The waiting list
/// holds the pieces whose exits are still to be tried. A taken piece has
/// each of its exits attached in table order, and a stub joins no list.
pub(crate) fn grow(rng: &mut Rng) -> Vec<FortressPiece> {
  let mut pieces = vec![start_piece(facing_of(rng.below(4)))];
  let mut waiting = vec![0_usize];
  while !waiting.is_empty() {
    let pick = rng.below(count_u32(waiting.len())) as usize;
    let parent = waiting.swap_remove(pick);
    for index in 0..pieces[parent].kind.exits().len() {
      if let Some(child) = attach_exit(rng, &pieces, parent, index) {
        if child.kind != FortressKind::Stub {
          waiting.push(pieces.len());
        }
        pieces.push(child);
      }
    }
  }
  pieces
}

/// The world direction of the draw `index`, from 0 to 3.
///
/// # Panics
///
/// When `index` is above 3.
fn facing_of(index: u32) -> Facing {
  match index {
    0 => Facing::North,
    1 => Facing::South,
    2 => Facing::East,
    3 => Facing::West,
    _ => panic!("no facing has index {index}"),
  }
}

/// The start piece: a plain crossing at `START_LO`, facing `facing`.
fn start_piece(facing: Facing) -> FortressPiece {
  FortressPiece {
    kind: FortressKind::PlainCrossing,
    facing,
    lo: START_LO,
    parent: None,
    chain: 0,
    chest: false,
    rows: [0; 5],
  }
}

/// The value of `n` as a `u32`.
///
/// # Panics
///
/// When `n` does not fit in a `u32`.
fn count_u32(n: usize) -> u32 {
  u32::try_from(n).expect("a count fits in u32")
}

/// Whether the attachment point `anchor` lies within `DISTANCE` of the
/// start corner, along x and along z (Nether Fortress spec 4.3).
fn within_distance(anchor: [i32; 3]) -> bool {
  (anchor[0] - START_LO[0]).abs() <= DISTANCE
    && (anchor[2] - START_LO[2]).abs() <= DISTANCE
}

/// The family that exit `index` of a piece of `kind` draws from.
///
/// APPROX: a balcony junction draws its family here, after the distance
/// test and before the chain test, so an exit beyond the distance limit
/// takes no draw. It draws the corridor family 7 times in 8 (spec 4.4).
/// Every other exit takes its family from `exit_family`.
fn family_of_exit(
  rng: &mut Rng,
  kind: FortressKind,
  index: usize,
) -> Family {
  if kind == FortressKind::BalconyJunction {
    if rng.below(8) < 7 {
      Family::Corridor
    } else {
      Family::Bridge
    }
  } else {
    exit_family(kind, index)
  }
}

/// Attaches the piece that exit `index` of piece `parent` receives.
///
/// Returns None when the exit lies beyond the distance limit, since such
/// an exit receives nothing at all (spec 4.3). Otherwise it returns a
/// piece drawn by a try, or a stub, or None when no stub fits (spec 6.1).
fn attach_exit(
  rng: &mut Rng,
  pieces: &[FortressPiece],
  parent: usize,
  index: usize,
) -> Option<FortressPiece> {
  let host = pieces[parent];
  let exit = host.kind.exits()[index];
  if !within_distance(host.exit_anchor(exit)) {
    return None;
  }
  let family = family_of_exit(rng, host.kind, index);
  if host.chain >= CHAIN_MAX || !has_room(family, pieces) {
    return stub_at(rng, pieces, parent, exit);
  }
  for _ in 0..TRIES {
    if let Some(child) = draw_try(rng, pieces, parent, exit, family) {
      return Some(child);
    }
  }
  stub_at(rng, pieces, parent, exit)
}

/// Whether some capped kind of `family` is below its cap (spec 4.3 and
/// 6.1, step 2).
///
/// Uncapped kinds never give room, so spans alone never keep a family
/// growing.
fn has_room(family: Family, pieces: &[FortressPiece]) -> bool {
  family_table(family)
    .iter()
    .any(|&kind| kind.cap().is_some() && is_open(kind, pieces))
}

/// Whether `kind` may still be drawn: it is uncapped, or below its cap.
fn is_open(kind: FortressKind, pieces: &[FortressPiece]) -> bool {
  match kind.cap() {
    Some(cap) => count_of(kind, pieces) < cap,
    None => true,
  }
}

/// How many pieces of `kind` the fortress holds, not counting the start.
///
/// The start piece is never counted against a cap (spec 5.1).
fn count_of(kind: FortressKind, pieces: &[FortressPiece]) -> u32 {
  count_u32(pieces.iter().skip(1).filter(|p| p.kind == kind).count())
}

/// The kinds of `family` in the order of table 6.2 (spec 6.2).
fn family_table(family: Family) -> &'static [FortressKind] {
  match family {
    Family::Bridge => &BRIDGE_ORDER,
    Family::Corridor => &CORRIDOR_ORDER,
  }
}

/// The kinds of `family` still open, in table order (spec 6.1, step 2).
fn open_kinds(
  family: Family,
  pieces: &[FortressPiece],
) -> Vec<FortressKind> {
  family_table(family)
    .iter()
    .copied()
    .filter(|&kind| is_open(kind, pieces))
    .collect()
}

/// Draws one kind from `open` with chance proportional to its weight.
///
/// # Panics
///
/// When `open` is empty, or when its weights sum to zero.
fn draw_kind(rng: &mut Rng, open: &[FortressKind]) -> FortressKind {
  let total: u32 = open.iter().map(|kind| kind.weight()).sum();
  let mut roll = rng.below(total);
  for &kind in open {
    if roll < kind.weight() {
      return kind;
    }
    roll -= kind.weight();
  }
  panic!("the roll passed the weights of {open:?}")
}

/// Whether `kind` is barred because it repeats the most recent kind and
/// may not repeat (spec 6.1, step 3).
fn repeats(kind: FortressKind, most_recent: FortressKind) -> bool {
  kind == most_recent && !kind.may_repeat()
}

/// The kind of the piece placed most recently, stubs aside.
///
/// A stub does not change the most recent kind (APPROX, spec 6.1, steps
/// 4 and 5). The start piece counts as placed (APPROX, spec 6.1, step 3).
///
/// # Panics
///
/// When no piece but stubs is placed, which cannot happen since the start
/// piece is always placed.
fn most_recent(pieces: &[FortressPiece]) -> FortressKind {
  pieces
    .iter()
    .rev()
    .map(|piece| piece.kind)
    .find(|&kind| kind != FortressKind::Stub)
    .expect("the start piece is placed")
}

/// The kinds that follow `drawn` in `open`, in table order (spec 6.1,
/// step 3).
///
/// # Panics
///
/// When `drawn` is not in `open`.
fn fall_through(
  open: &[FortressKind],
  drawn: FortressKind,
) -> &[FortressKind] {
  let at = open
    .iter()
    .position(|&kind| kind == drawn)
    .expect("the drawn kind is open");
  &open[at + 1..]
}

/// One try at an exit (spec 6.1, steps 2 to 4).
///
/// Returns the accepted piece, or None when the try ends without a
/// result.
///
/// APPROX reading of spec 6.1 step 3: the repeat check also applies to
/// fall-through kinds.
fn draw_try(
  rng: &mut Rng,
  pieces: &[FortressPiece],
  parent: usize,
  exit: FortressExit,
  family: Family,
) -> Option<FortressPiece> {
  let open = open_kinds(family, pieces);
  let latest = most_recent(pieces);
  let drawn = draw_kind(rng, &open);
  if repeats(drawn, latest) {
    return None;
  }
  if let Some(child) = accepted(rng, pieces, parent, exit, drawn) {
    return Some(child);
  }
  for &kind in fall_through(&open, drawn) {
    if repeats(kind, latest) {
      return None;
    }
    if let Some(child) = accepted(rng, pieces, parent, exit, kind) {
      return Some(child);
    }
  }
  None
}

/// The piece of `kind` at `exit`, if it fits (spec 4.2).
///
/// A right or left turn that fits draws its chest here, so a rejected turn
/// draws nothing (spec 7.5).
fn accepted(
  rng: &mut Rng,
  pieces: &[FortressPiece],
  parent: usize,
  exit: FortressExit,
  kind: FortressKind,
) -> Option<FortressPiece> {
  let mut child = child_at(pieces, parent, exit, kind, [0; 5]);
  if !fits(pieces, &child) {
    return None;
  }
  if matches!(kind, FortressKind::RightTurn | FortressKind::LeftTurn) {
    child.chest = rng.below(3) == 0;
  }
  Some(child)
}

/// The piece of `kind` that attaches at `exit` of piece `parent`.
///
/// The child faces away from its parent, and its entrance lies on the
/// exit's anchor (spec 4.2). Its chain is one more than its parent's.
fn child_at(
  pieces: &[FortressPiece],
  parent: usize,
  exit: FortressExit,
  kind: FortressKind,
  rows: [i32; 5],
) -> FortressPiece {
  let host = pieces[parent];
  let anchor = host.exit_anchor(exit);
  FortressPiece::placed_at(
    kind,
    host.facing.side_dir(exit.side),
    anchor,
    anchor[1],
    Some(parent),
    host.chain + 1,
    rows,
    false,
  )
}

/// The stub step at `exit` (spec 6.1, step 5).
///
/// It draws the five row lengths first, since the stub's box depends on
/// them (spec 5.3 and 7.5), and attaches the stub if it fits.
fn stub_at(
  rng: &mut Rng,
  pieces: &[FortressPiece],
  parent: usize,
  exit: FortressExit,
) -> Option<FortressPiece> {
  let mut rows = [0; 5];
  let span = u32::try_from(STUB_ROW_MAX - STUB_ROW_MIN + 1)
    .expect("the stub range is positive");
  for row in &mut rows {
    *row = STUB_ROW_MIN + rng.below(span) as i32;
  }
  let child = child_at(pieces, parent, exit, FortressKind::Stub, rows);
  if fits(pieces, &child) {
    Some(child)
  } else {
    None
  }
}

/// Whether `piece` may be placed among `pieces` (spec 4.2).
///
/// The piece must lie wholly above height 10 before the shift, and share
/// no cell with any placed piece. Boxes that only touch are allowed.
///
/// APPROX: the envelope bounds are ours. The piece must lie inside
/// `ENVELOPE_XZ` on x and z, and the overall box of the fortress, with the
/// piece added, must be at most `ENVELOPE_H` tall.
fn fits(pieces: &[FortressPiece], piece: &FortressPiece) -> bool {
  let bounds = piece.bounds();
  if bounds.bottom() < MIN_FLOOR {
    return false;
  }
  let inside_x = bounds.lo[0] >= 0 && bounds.hi[0] < ENVELOPE_XZ;
  let inside_z = bounds.lo[2] >= 0 && bounds.hi[2] < ENVELOPE_XZ;
  if !inside_x || !inside_z {
    return false;
  }
  let mut overall = bounds;
  for placed in pieces {
    let other = placed.bounds();
    if other.intersects(&bounds) {
      return false;
    }
    overall = overall.union(&other);
  }
  overall.top() - overall.bottom() < ENVELOPE_H
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{
    count_of, draw_kind, fall_through, fits, grow, most_recent, open_kinds,
    repeats, CHAIN_MAX, DISTANCE, ENVELOPE_H, ENVELOPE_XZ, MIN_FLOOR,
    START_LO,
  };
  use crate::fortress_box::Box3;
  use crate::fortress_family::Family;
  use crate::fortress_frame::Facing;
  use crate::fortress_kind::{FortressKind, BRIDGE_ORDER};
  use crate::fortress_piece::FortressPiece;
  use haiku_core::Rng;

  /// The number of fortresses that the census tests grow.
  const CENSUS: u64 = 2000;

  /// Every kind of the type, in declaration order.
  fn every_kind() -> [FortressKind; 14] {
    [
      FortressKind::PlainCrossing,
      FortressKind::BridgeSpan,
      FortressKind::FencedCrossing,
      FortressKind::StairTower,
      FortressKind::BlazePlatform,
      FortressKind::WellRoom,
      FortressKind::CorridorSpan,
      FortressKind::CorridorCrossing,
      FortressKind::RightTurn,
      FortressKind::LeftTurn,
      FortressKind::CorridorStairs,
      FortressKind::BalconyJunction,
      FortressKind::WartGarden,
      FortressKind::Stub,
    ]
  }

  /// The pieces of the fortress that `seed` grows.
  fn grown(seed: u64) -> Vec<FortressPiece> {
    grow(&mut Rng::new(seed))
  }

  /// A piece of `kind` facing `facing` at `lo`, with no parent.
  fn placed(
    kind: FortressKind,
    facing: Facing,
    lo: [i32; 3],
  ) -> FortressPiece {
    FortressPiece {
      kind,
      facing,
      lo,
      parent: None,
      chain: 0,
      chest: false,
      rows: [0; 5],
    }
  }

  /// The start piece at its corner, facing north.
  fn start() -> FortressPiece {
    placed(FortressKind::PlainCrossing, Facing::North, START_LO)
  }

  /// Whether some pair of the kinds in `kinds` is equal and is not a span.
  fn has_equal_non_span_pair(kinds: &[FortressKind]) -> bool {
    kinds.iter().enumerate().any(|(index, kind)| {
      *kind != FortressKind::BridgeSpan
        && kinds[index + 1..].contains(kind)
    })
  }

  #[test]
  fn s4_1_the_start_piece_is_a_plain_crossing_at_the_start_corner() {
    for seed in 0..50 {
      let first = grown(seed)[0];
      assert_eq!(first.kind, FortressKind::PlainCrossing);
      assert_eq!(first.lo, START_LO);
      assert_eq!(first.parent, None);
      assert_eq!(first.chain, 0);
      assert!(!first.chest);
    }
  }

  #[test]
  fn s4_1_growth_is_a_pure_function_of_the_plan_seed() {
    for seed in 0..50 {
      assert_eq!(grown(seed), grown(seed), "seed {seed}");
    }
  }

  #[test]
  fn f6_no_kind_passes_its_cap_over_2000_fortresses() {
    for seed in 0..CENSUS {
      let pieces = grown(seed);
      for kind in every_kind() {
        if let Some(cap) = kind.cap() {
          let count = count_of(kind, &pieces);
          assert!(count <= cap, "seed {seed}: {kind:?} x{count} > {cap}");
        }
      }
      assert!(count_of(FortressKind::WellRoom, &pieces) <= 1);
      assert!(count_of(FortressKind::PlainCrossing, &pieces) <= 4);
    }
  }

  #[test]
  fn f7_every_corridor_piece_descends_from_the_well_room() {
    for seed in 0..CENSUS {
      let pieces = grown(seed);
      for piece in &pieces {
        if piece.kind.family() != Some(Family::Corridor) {
          continue;
        }
        let mut found = false;
        let mut at = piece.parent;
        while let Some(index) = at {
          if pieces[index].kind == FortressKind::WellRoom {
            found = true;
            break;
          }
          at = pieces[index].parent;
        }
        assert!(found, "seed {seed}: {:?} lacks a well room", piece.kind);
      }
    }
  }

  #[test]
  fn f8_no_two_boxes_of_one_fortress_share_a_cell() {
    for seed in 0..CENSUS {
      let boxes: Vec<Box3> =
        grown(seed).iter().map(|p| p.bounds()).collect();
      for (index, first) in boxes.iter().enumerate() {
        for second in &boxes[index + 1..] {
          assert!(!first.intersects(second), "seed {seed}");
        }
      }
    }
  }

  #[test]
  fn f9_every_attachment_lies_within_112_and_chains_stay_within_30() {
    for seed in 0..CENSUS {
      let pieces = grown(seed);
      for piece in pieces.iter().skip(1) {
        let entrance = piece.entrance();
        let dx = (entrance[0] - START_LO[0]).abs();
        let dz = (entrance[2] - START_LO[2]).abs();
        assert!(dx <= DISTANCE, "seed {seed}: entrance {entrance:?}");
        assert!(dz <= DISTANCE, "seed {seed}: entrance {entrance:?}");
        if piece.kind != FortressKind::Stub {
          assert!(piece.chain <= CHAIN_MAX, "seed {seed}");
        }
      }
      let mut overall = pieces[0].bounds();
      for piece in &pieces {
        let bounds = piece.bounds();
        assert!(bounds.lo[0] >= 0 && bounds.hi[0] < ENVELOPE_XZ);
        assert!(bounds.lo[2] >= 0 && bounds.hi[2] < ENVELOPE_XZ);
        overall = overall.union(&bounds);
      }
      assert!(overall.top() - overall.bottom() < ENVELOPE_H, "seed {seed}");
    }
  }

  /// The expected share of each bridge kind among the attachments of the
  /// start piece, in table 6.2 order, normalised to sum to 1.
  ///
  /// Spec 6.1 step 3 bars a kind that may not repeat when it equals the
  /// most recent placed kind. The start piece is a plain crossing and is
  /// placed first, so the start's exits, taken in order, each draw by
  /// weight among the kinds that do not repeat the kind before them. Caps
  /// and the fit test are left out, since they barely bind on three exits.
  fn expected_start_shares() -> [f64; 6] {
    let mut counts = [0.0_f64; 6];
    let mut latest = [0.0_f64; 6];
    let start = BRIDGE_ORDER
      .iter()
      .position(|&kind| kind == FortressKind::PlainCrossing)
      .expect("the start is a bridge kind");
    latest[start] = 1.0;
    for _ in 0..FortressKind::PlainCrossing.exits().len() {
      let mut next = [0.0_f64; 6];
      for (from, &chance) in latest.iter().enumerate() {
        let open: Vec<usize> = (0..6)
          .filter(|&to| !repeats(BRIDGE_ORDER[to], BRIDGE_ORDER[from]))
          .collect();
        let total: f64 = open
          .iter()
          .map(|&to| f64::from(BRIDGE_ORDER[to].weight()))
          .sum();
        for to in open {
          let weight = f64::from(BRIDGE_ORDER[to].weight());
          let share = chance * weight / total;
          counts[to] += share;
          next[to] += share;
        }
      }
      latest = next;
    }
    let sum: f64 = counts.iter().sum();
    counts.map(|count| count / sum)
  }

  #[test]
  fn f10_start_exit_shares_follow_the_weights_within_a_quarter() {
    const LAYOUTS: u64 = 3000;
    let mut counts = [0_u32; 6];
    for seed in 0..LAYOUTS {
      let pieces = grown(seed);
      for piece in pieces.iter().skip(1) {
        if piece.parent == Some(0) && piece.kind != FortressKind::Stub {
          let slot = BRIDGE_ORDER
            .iter()
            .position(|&kind| kind == piece.kind)
            .expect("a start exit draws a bridge kind");
          counts[slot] += 1;
        }
      }
    }
    let total: u32 = counts.iter().sum();
    let expected = expected_start_shares();
    for (slot, kind) in BRIDGE_ORDER.iter().enumerate() {
      let want = expected[slot];
      let actual = f64::from(counts[slot]) / f64::from(total);
      assert!(
        (actual - want).abs() <= 0.25 * want,
        "{kind:?}: share {actual:.3} against {want:.3}"
      );
    }
  }

  #[test]
  fn f10_equal_non_span_kinds_on_the_start_are_rarer_than_chance() {
    const TRIALS: u64 = 3000;
    let mut grown_pairs = 0_u32;
    for seed in 0..TRIALS {
      let kinds: Vec<FortressKind> = grown(seed)
        .iter()
        .skip(1)
        .filter(|p| p.parent == Some(0) && p.kind != FortressKind::Stub)
        .map(|p| p.kind)
        .collect();
      if has_equal_non_span_pair(&kinds) {
        grown_pairs += 1;
      }
    }
    let mut chance_pairs = 0_u32;
    for seed in 0..TRIALS {
      let mut rng = Rng::new(seed + 1_000_000);
      let kinds: Vec<FortressKind> = (0..3)
        .map(|_| draw_kind(&mut rng, &BRIDGE_ORDER))
        .collect();
      if has_equal_non_span_pair(&kinds) {
        chance_pairs += 1;
      }
    }
    assert!(
      grown_pairs < chance_pairs,
      "grown {grown_pairs} against chance {chance_pairs}"
    );
  }

  #[test]
  fn stubs_close_exits_and_never_grow() {
    let mut stubs = 0_usize;
    for seed in 0..CENSUS {
      let pieces = grown(seed);
      for piece in &pieces {
        if let Some(parent) = piece.parent {
          assert_ne!(pieces[parent].kind, FortressKind::Stub, "seed {seed}");
        }
        if piece.kind == FortressKind::Stub {
          stubs += 1;
        }
      }
    }
    assert!(stubs > 0, "no stub was attached in {CENSUS} fortresses");
  }

  #[test]
  fn fall_through_follows_table_order_and_skips_capped_kinds() {
    let mut pieces = vec![start()];
    for _ in 0..4 {
      let fenced = FortressKind::FencedCrossing;
      pieces.push(placed(fenced, Facing::North, [0; 3]));
    }
    let open = open_kinds(Family::Bridge, &pieces);
    assert_eq!(
      open,
      vec![
        FortressKind::BridgeSpan,
        FortressKind::PlainCrossing,
        FortressKind::StairTower,
        FortressKind::BlazePlatform,
        FortressKind::WellRoom,
      ]
    );
    assert_eq!(
      fall_through(&open, FortressKind::BridgeSpan).to_vec(),
      vec![
        FortressKind::PlainCrossing,
        FortressKind::StairTower,
        FortressKind::BlazePlatform,
        FortressKind::WellRoom,
      ]
    );
    assert_eq!(
      fall_through(&open, FortressKind::PlainCrossing).to_vec(),
      vec![
        FortressKind::StairTower,
        FortressKind::BlazePlatform,
        FortressKind::WellRoom,
      ]
    );
    assert!(fall_through(&open, FortressKind::WellRoom).is_empty());
  }

  #[test]
  fn the_repeat_rule_bars_only_a_kind_that_may_not_repeat() {
    let plain = FortressKind::PlainCrossing;
    assert!(repeats(plain, plain));
    assert!(!repeats(FortressKind::BridgeSpan, FortressKind::BridgeSpan));
    assert!(!repeats(
      FortressKind::CorridorStairs,
      FortressKind::CorridorStairs
    ));
    assert!(!repeats(FortressKind::PlainCrossing, FortressKind::BridgeSpan));
  }

  #[test]
  fn the_most_recent_kind_skips_stubs_and_the_count_skips_the_start() {
    let mut stub = placed(FortressKind::Stub, Facing::North, [0; 3]);
    stub.rows = [1; 5];
    let span = placed(FortressKind::BridgeSpan, Facing::North, [0; 3]);
    let pieces = vec![start(), span, stub];
    assert_eq!(most_recent(&pieces), FortressKind::BridgeSpan);
    assert_eq!(count_of(FortressKind::PlainCrossing, &pieces), 0);
    assert_eq!(count_of(FortressKind::BridgeSpan, &pieces), 1);
  }

  #[test]
  fn fit_refuses_low_overlapping_and_outside_pieces() {
    let pieces = vec![start()];
    let span = FortressKind::BridgeSpan;
    let low = placed(span, Facing::North, [100, MIN_FLOOR, 100]);
    assert!(fits(&pieces, &low));
    assert!(!fits(
      &pieces,
      &placed(span, Facing::North, [100, MIN_FLOOR - 1, 100])
    ));
    assert!(!fits(&pieces, &placed(span, Facing::North, [146, 64, 146])));
    assert!(fits(&pieces, &placed(span, Facing::North, [146, 64, 127])));
    assert!(!fits(&pieces, &placed(span, Facing::North, [-1, 64, 100])));
    assert!(!fits(
      &pieces,
      &placed(span, Facing::North, [ENVELOPE_XZ - 4, 64, 100])
    ));
  }

  #[test]
  fn fit_refuses_a_piece_that_makes_the_overall_box_too_tall() {
    let tall = vec![
      start(),
      placed(FortressKind::PlainCrossing, Facing::North, [0, 82, 0]),
    ];
    let span = FortressKind::BridgeSpan;
    assert!(!fits(&tall, &placed(span, Facing::North, [100, 11, 100])));
    assert!(fits(&tall, &placed(span, Facing::North, [100, 12, 100])));
  }

  #[test]
  fn only_accepted_turns_hold_chests_and_some_do() {
    let mut chests = 0_u32;
    for seed in 0..CENSUS {
      for piece in grown(seed) {
        if piece.chest {
          assert!(
            matches!(
              piece.kind,
              FortressKind::RightTurn | FortressKind::LeftTurn
            ),
            "seed {seed}: {:?} holds a chest",
            piece.kind
          );
          chests += 1;
        }
      }
    }
    assert!(chests > 0, "no turn held a chest in {CENSUS} fortresses");
  }
}
