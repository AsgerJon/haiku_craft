//! StructureType: one structure type of a set, with its rules (Spec 3.1.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockKind;
use haiku_world::ChestLoot;

use crate::adaptation::Adaptation;
use crate::biome_group::BiomeGroup;
use crate::feature_step::FeatureStep;
use crate::plan_grid::PlanGrid;
use crate::planned_layout::PlannedLayout;
use crate::set_kind::SetKind;
use crate::vertical::Vertical;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The block of a footprint cell, from its local x, y and z, or `None`
/// to leave the cell as the terrain has it.
///
/// Local x runs from the footprint's west edge, local y from its floor,
/// and local z from its north edge.
pub(crate) type CellRule = fn(i32, i32, i32) -> Option<BlockKind>;

/// A footprint's size as width along x, height and depth along z, with
/// the rule of its cells.
pub(crate) type Shape = ([i32; 3], CellRule);

/// The cells of a planned footprint, built from the plan seed of a start
/// (R355). A rule that builds a whole grid at once lets a plan be grown
/// from its seed, rather than read from each cell's place alone.
pub(crate) type PlanRule = fn(u64) -> PlanGrid;

/// A planned footprint's size as `Shape` gives it, with the rule that
/// builds its grid from the plan seed (R355).
pub(crate) type PlanShape = ([i32; 3], PlanRule);

/// The layout of a planned structure from the plan seed of a start, as
/// one list of fills in layout-local coordinates (Nether Fortress spec
/// 7.5). Every chunk that derives the layout from the same seed writes
/// the same cells.
pub(crate) type LayoutRule = fn(u64) -> PlannedLayout;

/// A layout's envelope size, as `Shape` gives a footprint's, with the
/// rule that grows the layout from the plan seed of each start.
pub(crate) type LayoutShape = ([i32; 3], LayoutRule);

/// The loot of the chest at a footprint cell, from its local x, y and z,
/// for a type whose chests take different tables (R354). `None` names no
/// loot for the cell.
pub(crate) type ChestRule = fn(i32, i32, i32) -> Option<ChestLoot>;

/// One structure type of a set (Spec 3.1.1, L938 to L960).
///
/// A type with no `shape` is a row of the spec that is not built. The
/// start stage skips it, so no structure of that type is placed. Each
/// unbuilt row names a gap in its comment in `structure_types.rs`.
#[allow(unpredictable_function_pointer_comparisons)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StructureType {
  /// The spec's name of the type, for messages.
  pub(crate) name: &'static str,
  /// The set that holds the type (Spec 3.1.1).
  pub(crate) set: SetKind,
  /// The type's weight among the set's types that fit (Spec 3.1.1).
  pub(crate) weight: u32,
  /// The biomes the type may take (Spec 3.1.3).
  pub(crate) biomes: BiomeGroup,
  /// Where the floor sits (Spec 3.1.4).
  pub(crate) vertical: Vertical,
  /// The terrain rule (Spec 3.1.5).
  pub(crate) adaptation: Adaptation,
  /// The step that writes the type (Spec 3.1.4, L1052 to L1054).
  pub(crate) step: FeatureStep,
  /// The footprint and its cells, once the type is built.
  pub(crate) shape: Option<Shape>,
  /// The footprint and the rule of its grid, for a type whose plan grows
  /// from the seed of each start (R355). A type has one of `shape`, `plan`
  /// or `layout`, never two.
  pub(crate) plan: Option<PlanShape>,
  /// The envelope and the rule of the layout, for a type whose pieces are
  /// grown from the seed of each start (Nether Fortress spec 7.5). A type
  /// has one of `shape`, `plan` or `layout`, never two.
  pub(crate) layout: Option<LayoutShape>,
  /// The west and north corner of the footprint, as offsets in blocks
  /// from the candidate chunk's corner, in place of a drawn origin
  /// [L982] (R352). `None` draws the origin (R351).
  pub(crate) locate: Option<(i32, i32)>,
  /// The loot of every chest the shape places, which the session fills
  /// (R352). A shape with a chest must name its loot.
  pub(crate) loot: Option<ChestLoot>,
  /// The loot of each chest by its cell, in place of `loot` (R354). A type
  /// with a rule takes the rule's loot for every chest of its shape.
  pub(crate) chest_loot: Option<ChestRule>,
  /// Whether the origin is drawn inside the candidate chunk, in place of
  /// the band around it (R356). Spec 3.18 (L1414) draws the fossil's x and
  /// z uniformly within the chunk.
  pub(crate) in_chunk: bool,
  /// Whether the footprint is centred on the middle column of its candidate
  /// chunk, in place of the band around it (R357). A village grows around
  /// its start (L1141), so its footprint is centred there.
  pub(crate) centred: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StructureType {
  /// An unbuilt type with the given rules and no shape.
  ///
  /// # Panics
  ///
  /// When `weight` is 0, since a weight-0 type could never be chosen.
  pub(crate) const fn new(
    name: &'static str,
    set: SetKind,
    weight: u32,
    biomes: BiomeGroup,
    vertical: Vertical,
    adaptation: Adaptation,
    step: FeatureStep,
  ) -> StructureType {
    assert!(weight > 0, "a structure type needs a weight above 0");
    StructureType {
      name,
      set,
      weight,
      biomes,
      vertical,
      adaptation,
      step,
      shape: None,
      plan: None,
      layout: None,
      locate: None,
      loot: None,
      chest_loot: None,
      in_chunk: false,
      centred: false,
    }
  }

  /// The type with its footprint and cell rule (R352).
  pub(crate) const fn with_shape(
    mut self,
    size: [i32; 3],
    cell: CellRule,
  ) -> StructureType {
    self.shape = Some((size, cell));
    self
  }

  /// The type with a planned footprint: its size, and the rule that builds
  /// its grid from the plan seed of each start (R355).
  ///
  /// # Panics
  ///
  /// When the type already has a fixed shape or a layout, since a type has
  /// one of the three.
  pub(crate) const fn with_plan(
    mut self,
    size: [i32; 3],
    rule: PlanRule,
  ) -> StructureType {
    assert!(
      self.shape.is_none() && self.layout.is_none(),
      "a type has one shape, plan or layout"
    );
    self.plan = Some((size, rule));
    self
  }

  /// The type with a layout: its envelope size, and the rule that grows
  /// its layout from the plan seed of each start (Nether Fortress spec
  /// 7.5). The layout's floor sets the origin's height (spec 3, point 6).
  ///
  /// # Panics
  ///
  /// When the type already has a fixed shape, a plan or a layout, since a
  /// type has one of the three.
  pub(crate) const fn with_layout(
    mut self,
    size: [i32; 3],
    rule: LayoutRule,
  ) -> StructureType {
    assert!(
      self.shape.is_none() && self.plan.is_none() && self.layout.is_none(),
      "a type has one shape, plan or layout"
    );
    self.layout = Some((size, rule));
    self
  }

  /// Whether the type is built, by a fixed shape, a plan or a layout (R355,
  /// Nether Fortress spec 7.5).
  pub(crate) const fn is_built(&self) -> bool {
    self.shape.is_some() || self.plan.is_some() || self.layout.is_some()
  }

  /// The size of the type's footprint, whichever way it is built, or
  /// `None` when the type is not built.
  pub(crate) fn footprint(&self) -> Option<[i32; 3]> {
    match (self.shape, self.plan, self.layout) {
      (Some((size, _)), _, _) => Some(size),
      (None, Some((size, _)), _) => Some(size),
      (None, None, Some((size, _))) => Some(size),
      (None, None, None) => None,
    }
  }

  /// The type with its origin at `x` and `z` in blocks from the candidate
  /// chunk's corner, instead of a drawn origin (R352).
  pub(crate) const fn with_locate(
    mut self,
    x: i32,
    z: i32,
  ) -> StructureType {
    self.locate = Some((x, z));
    self
  }

  /// The type with its origin drawn inside the candidate chunk, so its
  /// corner is one of the chunk's 16 columns on each axis (R356).
  pub(crate) const fn with_origin_in_chunk(mut self) -> StructureType {
    self.in_chunk = true;
    self
  }

  /// The type with its footprint centred on the middle column of its
  /// candidate chunk, so the footprint's middle lies at the candidate
  /// (R357). The start stage then reads candidates as far away as the
  /// footprint reaches (`structure_starts::reach_of`).
  ///
  /// # Panics
  ///
  /// When the type already draws its origin inside the candidate chunk,
  /// since a type has one origin rule.
  pub(crate) const fn with_centred_origin(mut self) -> StructureType {
    assert!(!self.in_chunk, "a type has one origin rule");
    self.centred = true;
    self
  }

  /// The type with the loot of its chests (R352).
  pub(crate) const fn with_loot(mut self, loot: ChestLoot) -> StructureType {
    self.loot = Some(loot);
    self
  }

  /// The type with a loot rule, which gives each of its chests its own
  /// table (R354).
  pub(crate) const fn with_chest_loot(
    mut self,
    rule: ChestRule,
  ) -> StructureType {
    self.chest_loot = Some(rule);
    self
  }

  /// The loot of the chest at local `x`, `y` and `z` of the footprint
  /// (R354). A chest rule decides the loot cell by cell, and otherwise the
  /// one loot of the type serves every chest.
  ///
  /// # Panics
  ///
  /// When the type names no loot for the cell.
  pub(crate) fn loot_of(&self, x: i32, y: i32, z: i32) -> ChestLoot {
    let named = match self.chest_loot {
      Some(rule) => rule(x, y, z),
      None => self.loot,
    };
    named.unwrap_or_else(|| {
      panic!("{} places a chest but names no loot", self.name)
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::StructureType;
  use crate::adaptation::Adaptation;
  use crate::biome_group::BiomeGroup;
  use crate::feature_step::FeatureStep;
  use crate::planned_layout::PlannedLayout;
  use crate::set_kind::SetKind;
  use crate::vertical::Vertical;
  use haiku_content::Biome;

  /// The envelope of the test layouts: 20 wide, 10 high and 20 deep.
  const SIZE: [i32; 3] = [20, 10, 20];

  /// A layout rule of the tests, which grows an empty layout.
  fn empty_layout(_: u64) -> PlannedLayout {
    PlannedLayout::new(SIZE, 0, [0; 6], vec![], vec![])
  }

  /// An unbuilt type of the tests, in the nether complexes set.
  fn unbuilt() -> StructureType {
    StructureType::new(
      "Test Layout",
      SetKind::NetherComplexes,
      1,
      BiomeGroup::new(&[&[Biome::NetherWastes]]),
      Vertical::Surface,
      Adaptation::Unchanged,
      FeatureStep::UndergroundDecoration,
    )
  }

  #[test]
  fn u2_a_layout_type_is_built_with_its_envelope_size() {
    let ty = unbuilt().with_layout(SIZE, empty_layout);
    assert!(ty.is_built());
    assert_eq!(ty.footprint(), Some(SIZE));
    assert!(ty.layout.is_some());
    assert!(ty.shape.is_none() && ty.plan.is_none());
  }

  #[test]
  fn u2_an_unbuilt_type_has_no_footprint() {
    let ty = unbuilt();
    assert!(!ty.is_built());
    assert_eq!(ty.footprint(), None);
  }

  #[test]
  #[should_panic(expected = "a type has one shape, plan or layout")]
  fn u2_a_layout_refuses_a_type_that_already_has_a_layout() {
    let ty = unbuilt().with_layout(SIZE, empty_layout);
    let _ = ty.with_layout(SIZE, empty_layout);
  }
}
