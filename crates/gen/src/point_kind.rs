//! PointKind: the names of the single cells of a plan (R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The slots reserved to each arena for its lamp points (R531).
pub const ARENA_LAMP_SLOTS: u8 = 20;

/// The slots reserved to each arena for its central lamp points (R544).
pub const CENTRAL_LAMP_SLOTS: u8 = 40;

/// The slots reserved to each arena for its defender places (R541).
pub const ARENA_PLACE_SLOTS: u8 = 20;

/// The slot of the `Former` point where a level above the last had a vault
/// (R669).
pub const FORMER_VAULT: u8 = 0;

/// The slot of the `Former` point where the sign of a level stood free in
/// the room (R668).
pub const FORMER_SIGN: u8 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a named cell of a plan is (design sections 6.4, 8.3, 10, 13).
///
/// The `level` of a point is the level number, 1 to 5, or the staging
/// place for beds and chests (0 to 4, 5 the camp, 6 the sanctuary).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PointKind {
  /// The doorway of the Gatehouse: the cell the compass points at.
  Door,
  /// Where a traveller stands who arrives in the deep hall through the
  /// Nether portal (13.3).
  DeepArrival,
  /// Where a traveller stands who arrives in the sanctuary (13.3).
  SanctuaryArrival,
  /// A fire at the foot of the Well; `slot` 0 front (south), 1 west,
  /// 2 back (north), 3 east.
  Fire,
  /// The eye cell of a window; `slot` 0 staging hall, 1 first rank, 2
  /// second rank, 3 champion arena.
  WindowEye,
  /// The eye cell of the parapet vantage in the Gatehouse (T5).
  ParapetEye,
  /// The head cell of a bed; `slot` numbers the beds of a place.
  BedHead,
  /// The foot cell of a bed; `slot` numbers the beds of a place.
  BedFoot,
  /// A provision chest; `slot` numbers the chests of a place.
  ProvisionChest,
  /// The reward vault, on the last level alone (R669).
  Vault,
  /// A brazier beside a staging hall door; `slot` is its number.
  Brazier,
  /// One of the two signs with the lore fragment of a level, on the wall
  /// that faces the way in (R668): `slot` 0 the upper one with the first
  /// half, 1 the lower one with the second.
  Lore,
  /// A frame cell of a Nether portal; `level` 0 the deep hall, 1 the
  /// sanctuary.
  PortalFrame,
  /// A portal cell of a Nether portal; `level` 0 the deep hall, 1 the
  /// sanctuary.
  PortalCell,
  /// A respawn anchor of the sanctuary.
  Anchor,
  /// A spawner of the sanctuary ring.
  Spawner,
  /// A frame cell of the End portal.
  EndFrame,
  /// A cell of the opening of the End portal.
  EndOpening,
  /// A lamp cell of an arena, unlit at generation (R531). `level` is
  /// the level number and `slot` is `arena * ARENA_LAMP_SLOTS + n`, with
  /// `arena` 0 first rank, 1 second rank, 2 champion and `n` counting the
  /// arena's lamps from 0, so the code that lights an arena finds its
  /// lamps by `slot / ARENA_LAMP_SLOTS`.
  ArenaLamp,
  /// A cell where a defender of an arena may stand at the start of its
  /// wave, for the interior variant the stronghold drew (design 9.3;
  /// R541). `level` is the level number, and `slot` is
  /// `arena * ARENA_PLACE_SLOTS + n`, with `arena` 0 first rank, 1
  /// second rank, 2 champion and `n` counting the arena's places from
  /// 0. The point is the feet cell: on the floor, in shallow water, or
  /// on top of a ledge.
  DefenderPlace,
  /// A cell where a player stands to see the fire at the foot of the
  /// Well (design 8.3, T5; R541): `level` is the level number and `slot`
  /// the window (0 staging hall, 1 first rank, 2 second rank, 3
  /// champion), or `level` 0 for the parapet. The point is the feet
  /// cell; the eye stands 1.62 above it.
  ViewPlace,
  /// A brazier beside a staging hall door that is not lit: `level` is
  /// the level number and `slot` the brazier's number, 1 to 5 (R541).
  BrazierUnlit,
  /// A lamp cell of an arena's central zone, lit at generation and
  /// always (R544). `level` is the level number and `slot` is
  /// `arena * CENTRAL_LAMP_SLOTS + n`, with `n` counting the arena's
  /// central lamps from 0. The cell holds a role `Lamp`: it is part of
  /// no record, and no fight puts it out.
  CentralLamp,
  /// A cell of a reward room where land that was written before R669 holds a
  /// thing which the plan has no more, for the code that takes it away:
  /// `slot` is `FORMER_VAULT` or `FORMER_SIGN`. The plan has air there.
  Former,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
