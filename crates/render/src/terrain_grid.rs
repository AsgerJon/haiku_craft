//! TerrainGrid: the terrain the renderer draws, kept between frames.
//!
//! The columns lie in a dense grid that is addressed by the chunk
//! position modulo its side, so that none of the walks of a frame hashes
//! a position (R583). A frame compares one number for each loaded chunk
//! and looks at the sections of a column only when that number or the
//! level of detail of the column is another one.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, ChunkPos, SectionPos, Vec3, SECTION_SIZE};
use haiku_world::{Chunk, ChunkStatus, HeightmapKind, World};

use crate::lod::{chunk_reach, Lod};
use crate::lod_cache::LodCache;
use crate::mesh_need::{MeshNeed, PROMPT_REACH};
use crate::mesh_range::MeshRange;
use crate::range_section::RangeSection;
use crate::renderer::{fade_amount, section_origin};
use crate::section_mesh::SectionMesh;
use crate::stale_queue::StaleQueue;
use crate::terrain_column::TerrainColumn;
use crate::view_frustum::ViewFrustum;
use crate::visible_section::VisibleSection;
use crate::visible_terrain::VisibleTerrain;
use crate::wing_mount::WINGS_REACH;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The side of the grid, in chunks. APPROX: our own choice. The chunks
/// that are held together span 71 at the most: the largest render and
/// simulation distance of 32 (L5968, L5969), the margin of 2 and the
/// slack of 1 of the loading, on both sides of the eye. The rest is room
/// for chunks that wait to be unloaded.
const SIDE: i32 = 80;

/// The places of the grid (structural, R583).
const SLOTS: usize = (SIDE * SIDE) as usize;

/// The ids each column has for its sections, a power of two above the 24
/// sections of the Overworld (Spec 1.1.3). They do not depend on the
/// dimension, so an id never means a place outside the grid (R583).
const COLUMN_IDS: usize = 32;

/// The most sections a column may have: one less than its ids, so that a
/// bit mask of them can be split above the highest one (structural).
const MAX_LAYERS: usize = COLUMN_IDS - 1;

/// One more than the largest `VisibleSection::id`.
const SECTION_IDS: usize = SLOTS * COLUMN_IDS;

/// The mark of a column whose sections must be looked at whatever its
/// chunk says. `Chunk::changes` stays below 2 to the power of 40.
const UNSEEN: u64 = u64::MAX;

/// The ground of a column that hides nothing: none is held, or not all of
/// its sections draw their current mesh (R588).
const NO_GROUND: i32 = i32::MIN;

/// The distance in chunks from which the ground hides what lies under it
/// (APPROX, own tunable, R588). Nearer, a look down a shaft or into a cave
/// shows what is there.
const COVER_FROM: u32 = 6;

/// The blocks under the lowest ground that are still drawn far away
/// (APPROX, own tunable, R588).
const GROUND_COVER: i32 = 16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One column of the square around the eye: its steps along x and z from
/// the eye's chunk, its distance in chunks, and its level of detail.
type RingCell = (i32, i32, u32, Lod);

/// The meshes of the terrain, by column and section, with what a frame
/// must know to keep and to draw them (R583).
///
/// A frame calls, in this order: `fit`, `place`, `arrive` for each
/// finished mesh, `follow`, `order_stale`, then `next_stale` with
/// `launch` or `put_back` for each new job, `set_open_air`, and
/// `add_visible`. On the GPU
/// path the grid also holds the place of the faces of each mesh, so they
/// leave the GPU when the mesh leaves the grid.
///
/// The land has one grid, and each End ship in view has one of her own
/// (`ShipLayer`, R603). A grid is asked in the coordinates of its layer:
/// its eye is the eye as that layer has it.
#[derive(Debug)]
pub(crate) struct TerrainGrid {
  /// The columns, by slot. A column is held from the moment its chunk is
  /// first seen `Full` and in range until the chunk is forgotten.
  columns: Vec<Option<Box<TerrainColumn>>>,
  /// The number `Chunk::changes` gave when the sections of each column
  /// were last looked at, by slot, or `UNSEEN`.
  seen: Vec<u64>,
  /// The sections of each column that draw something, by slot: bit 0 is
  /// the lowest section.
  drawn: Vec<u32>,
  /// The lowest ground of each column, by slot, or `NO_GROUND` (R588).
  ground: Vec<i32>,
  /// Whether the eye is in the open air, from where the far ground hides
  /// what lies under it (R588).
  open_air: bool,
  /// The section height of the lowest section of the world.
  base: i32,
  /// The sections of a column of the world.
  layers: usize,
  /// The eye's chunk and the render distance `order` was made for.
  centre: Option<(ChunkPos, u32)>,
  /// The square of the render distance around the eye, nearest first.
  rings: Vec<RingCell>,
  /// The slot and the position of every chunk in range, nearest first,
  /// held or not.
  order: Vec<(usize, ChunkPos)>,
  /// The columns that are held and in range.
  in_range: usize,
  /// The sum of `TerrainColumn::done` over the columns in range.
  done: usize,
  /// The meshes held, of every section and level.
  held: usize,
  /// The mesh jobs that are waited for.
  flying: usize,
  /// The sections that wait for a job.
  stale: StaleQueue,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TerrainGrid {
  /// An empty grid.
  pub(crate) fn new() -> TerrainGrid {
    TerrainGrid {
      columns: (0..SLOTS).map(|_| None).collect(),
      seen: vec![UNSEEN; SLOTS],
      drawn: vec![0; SLOTS],
      ground: vec![NO_GROUND; SLOTS],
      open_air: false,
      base: 0,
      layers: 0,
      centre: None,
      rings: Vec::new(),
      order: Vec::new(),
      in_range: 0,
      done: 0,
      held: 0,
      flying: 0,
      stale: StaleQueue::new(),
    }
  }

  /// Drops every column, for a new world (R139). A mesh that is still
  /// being built is dropped when it arrives.
  pub(crate) fn clear(&mut self) {
    for slot in 0..SLOTS {
      self.drop_column(slot);
    }
    self.stale.clear();
    self.centre = None;
    self.order.clear();
    self.in_range = 0;
    self.done = 0;
  }

  /// Makes the grid one for a world whose columns have `layers` sections
  /// from the section height `base` up. A world of another height drops
  /// what is held.
  ///
  /// # Panics
  ///
  /// When a column has more sections than the grid has ids for.
  pub(crate) fn fit(&mut self, base: i32, layers: usize) {
    if (self.base, self.layers) == (base, layers) {
      return;
    }
    assert!(
      layers <= MAX_LAYERS,
      "a column of {layers} sections is more than the {MAX_LAYERS} of \
       the terrain grid"
    );
    self.clear();
    self.base = base;
    self.layers = layers;
  }

  /// Works out the distance and the level of detail of the columns for an
  /// eye in chunk `eye` and a render distance of `radius` chunks. It
  /// costs nothing while neither changes.
  ///
  /// The sections of a column are looked at again when the column came
  /// into range, when its level of detail changed, and when it is so near
  /// that a second job may start (`PROMPT_REACH`).
  ///
  /// # Panics
  ///
  /// When the square of the render distance does not fit the grid.
  pub(crate) fn place(&mut self, eye: ChunkPos, radius: u32) {
    if self.centre == Some((eye, radius)) {
      return;
    }
    let before = self.centre.replace((eye, radius));
    if before.map(|(_, reach)| reach) != Some(radius) {
      self.rings = ring_cells(radius);
    }
    self.order.clear();
    self.in_range = 0;
    self.done = 0;
    let rings = std::mem::take(&mut self.rings);
    for &(dx, dz, reach, lod) in &rings {
      let pos = ChunkPos::new(eye.x + dx, eye.z + dz);
      let slot = slot_of(pos);
      self.order.push((slot, pos));
      // A chunk that was left far behind may still hold the slot. It is
      // forgotten here, and once more when the game unloads it.
      if self.columns[slot].as_deref().is_some_and(|c| c.pos != pos) {
        self.drop_column(slot);
      }
      let Some(column) = self.columns[slot].as_deref_mut() else {
        continue;
      };
      let was_near =
        before.is_some_and(|(old, reach)| chunk_reach(pos, old) <= reach);
      if !was_near || lod != column.lod || reach <= PROMPT_REACH {
        self.seen[slot] = UNSEEN;
      }
      column.reach = reach;
      column.lod = lod;
      self.in_range += 1;
      self.done += column.done;
    }
    self.rings = rings;
    self.prune_stale();
  }

  /// Takes the sections out of the list of the stale ones that went out
  /// of range or whose chunk is gone. The list would grow without end
  /// behind an eye that flies faster than the meshes are made. A section
  /// that comes back into range is looked at again, and joins the list
  /// then.
  fn prune_stale(&mut self) {
    let mut stale = std::mem::replace(&mut self.stale, StaleQueue::new());
    stale.retain(|at| self.still_waits(at));
    self.stale = stale;
  }

  /// Whether section `at` of the stale list is held, in range, and still
  /// marked as waiting. Out of range it loses the mark.
  fn still_waits(&mut self, at: SectionPos) -> bool {
    let in_range = self.slot_in_range(at.chunk()).is_some();
    let Some((slot, layer)) = self.locate(at) else {
      return false;
    };
    let Some(column) = self.columns[slot].as_deref_mut() else {
      return false;
    };
    let Some(cache) = column.sections[layer].as_deref_mut() else {
      return false;
    };
    cache.queued = cache.queued && in_range;
    cache.queued
  }

  /// Takes a finished mesh, whose faces lie on the GPU where `range` says.
  /// It is dropped when its job is waited for no longer, because a newer
  /// one took its place or its chunk is gone.
  ///
  /// A mesh of the level its column asks for is shown at once, also when
  /// the section changed while the mesh was made (R507, R572): the next
  /// `follow` asks for a newer one.
  pub(crate) fn arrive(
    &mut self,
    mesh: SectionMesh,
    range: Option<MeshRange>,
    now: f64,
  ) {
    let at = mesh.pos();
    let Some((slot, layer)) = self.locate(at) else {
      return;
    };
    let in_range = self.slot_in_range(at.chunk()).is_some();
    let Some(column) = self.columns[slot].as_deref_mut() else {
      return;
    };
    let wanted = in_range && mesh.lod() == column.lod;
    let Some(cache) = column.sections[layer].as_deref_mut() else {
      return;
    };
    let lod = mesh.lod();
    if !cache.land(lod, mesh.revision()) {
      return;
    }
    self.flying -= 1;
    let filled = !mesh.is_empty();
    if cache.store(mesh, range) {
      self.held += 1;
    }
    if wanted || cache.shows(lod) {
      cache.show(lod, now);
      note_drawn(&mut self.drawn[slot], layer, filled);
    }
    self.seen[slot] = UNSEEN;
  }

  /// Looks at every chunk of `chunks` in range that changed since the last
  /// frame, and drops the columns whose chunk is gone from `world`. Returns
  /// how many of the chunks are in range and `Full`.
  ///
  /// `chunks` are the loaded chunks that the grid is to hold, each once and
  /// the same places in every frame: all of them for the land, and those of
  /// her docks for an End ship (R603).
  ///
  /// A chunk that is not `Full` yet has no light, and it is lit again when
  /// it is finished. It gets no column, so that it is meshed once, lit,
  /// instead of once dark and once more after its light (lag stage 25).
  ///
  /// For a chunk that did not change this costs the comparison of one
  /// number.
  pub(crate) fn follow<'w>(
    &mut self,
    world: &World,
    chunks: impl Iterator<Item = &'w Chunk>,
    now: f64,
  ) -> usize {
    let mut full = 0;
    for chunk in chunks {
      if chunk.status != ChunkStatus::Full {
        continue;
      }
      let Some(slot) = self.slot_in_range(chunk.pos) else {
        continue;
      };
      full += 1;
      let changes = chunk.changes();
      if self.seen[slot] == changes {
        continue;
      }
      let found: Vec<RangeSection> = (0..chunk.section_count())
        .map(|layer| RangeSection::of(chunk, layer))
        .collect();
      self.look(chunk.pos, &found, now);
      self.seen[slot] = changes;
      let settled = self.columns[slot]
        .as_deref()
        .is_some_and(|column| column.done == self.layers);
      self.ground[slot] =
        if settled { low_ground(chunk) } else { NO_GROUND };
    }
    // Every full chunk in range has a column by now, so a column more
    // than that is one whose chunk is gone.
    if full < self.in_range {
      self.drop_lost(world);
    }
    full
  }

  /// Looks at the sections `found` of the `Full` chunk `pos`, bottom to
  /// top: a section with a current mesh draws it, a section of air is
  /// dropped, and a stale section joins the list of those that wait.
  ///
  /// # Panics
  ///
  /// When the chunk is out of range or has another number of sections than
  /// the world the grid was made fit for.
  fn look(&mut self, pos: ChunkPos, found: &[RangeSection], now: f64) {
    let slot = self
      .slot_in_range(pos)
      .expect("only a chunk in range is looked at");
    let (eye, radius) = self.centre.expect("a range has a centre");
    assert!(
      found.len() == self.layers,
      "chunk {pos:?} has {} sections, the world {}",
      found.len(),
      self.layers
    );
    let fresh = self.columns[slot].is_none();
    if fresh {
      self.in_range += 1;
    }
    let column = self.columns[slot].get_or_insert_with(|| {
      let reach = chunk_reach(pos, eye);
      let lod = Lod::for_distance(reach, radius);
      Box::new(TerrainColumn::new(pos, (reach, lod), now, found.len()))
    });
    let (lod, reach) = (column.lod, column.reach);
    // A section that was air when its chunk was seen before has been in
    // view as such, so its first block does not fade in.
    let known_since = if fresh { None } else { Some(column.first) };
    let mut done = 0;
    for (layer, section) in found.iter().enumerate() {
      let at = SectionPos {
        x: pos.x,
        y: self.base + layer as i32,
        z: pos.z,
      };
      let held = &mut column.sections[layer];
      if !section.empty {
        let cache =
          held.get_or_insert_with(|| Box::new(LodCache::new(known_since)));
        cache.revision = section.revision;
        if cache.is_current(lod, section.revision) {
          done += 1;
          if cache.show(lod, now) {
            let filled =
              cache.shown().is_some_and(|(mesh, _)| !mesh.is_empty());
            note_drawn(&mut self.drawn[slot], layer, filled);
          }
          continue;
        }
      }
      let flying = held.as_ref().and_then(|cache| cache.flying(lod));
      match MeshNeed::of(section.empty, flying, section.revision, reach) {
        MeshNeed::StoreEmpty => {
          done += 1;
          // A job in flight for an older state is dropped when it comes.
          if let Some(cache) = held.take() {
            self.held -= cache.held();
            self.flying -= cache.flights();
            note_drawn(&mut self.drawn[slot], layer, false);
          }
        }
        MeshNeed::Wait => {}
        MeshNeed::Submit => {
          let cache =
            held.as_mut().expect("a section with blocks has a cache");
          if !cache.queued {
            cache.queued = true;
            self.stale.push(at);
          }
        }
      }
    }
    self.done = self.done + done - column.done;
    column.done = done;
  }

  /// Drops the columns in range whose chunk is not loaded any more or not
  /// `Full`, when nobody has said so with `forget`.
  fn drop_lost(&mut self, world: &World) {
    let lost: Vec<ChunkPos> = self
      .order
      .iter()
      .filter(|&&(slot, pos)| {
        let full = world
          .chunk(pos)
          .is_some_and(|chunk| chunk.status == ChunkStatus::Full);
        self.columns[slot].is_some() && !full
      })
      .map(|&(_, pos)| pos)
      .collect();
    for pos in lost {
      self.forget(pos);
    }
  }

  /// Drops the column of chunk `pos`, if one is held. A mesh still being
  /// built for it is dropped when it arrives.
  pub(crate) fn forget(&mut self, pos: ChunkPos) {
    let slot = slot_of(pos);
    let Some(column) = self.columns[slot].as_deref() else {
      return;
    };
    if column.pos != pos {
      return;
    }
    let done = column.done;
    if self.slot_in_range(pos).is_some() {
      self.in_range -= 1;
      self.done -= done;
    }
    self.drop_column(slot);
  }

  /// Empties `slot`. The counts of the columns in range are left to the
  /// caller.
  fn drop_column(&mut self, slot: usize) {
    self.seen[slot] = UNSEEN;
    self.drawn[slot] = 0;
    self.ground[slot] = NO_GROUND;
    let Some(column) = self.columns[slot].take() else {
      return;
    };
    for cache in column.sections.iter().flatten() {
      self.held -= cache.held();
      self.flying -= cache.flights();
    }
  }

  /// Puts the stale sections in order for `eye`, nearest first.
  pub(crate) fn order_stale(&mut self, eye: Vec3) {
    self.stale.order(eye);
  }

  /// Takes the nearest section that needs a mesh job, with the level of
  /// detail it needs. The caller starts the job and calls `launch`, or
  /// gives the section back with `put_back`.
  ///
  /// # Panics
  ///
  /// When the list is out of order (`order_stale`).
  pub(crate) fn next_stale(&mut self) -> Option<(SectionPos, Lod)> {
    while let Some(at) = self.stale.pop() {
      if let Some(lod) = self.claim(at) {
        return Some((at, lod));
      }
    }
    None
  }

  /// The level section `at`, just taken from the list, needs a job for, or
  /// None when it needs none any more: its chunk is gone or out of range,
  /// its mesh came in, or a job is in flight that it waits for.
  fn claim(&mut self, at: SectionPos) -> Option<Lod> {
    let (slot, layer) = self.locate(at)?;
    let in_range = self.slot_in_range(at.chunk()).is_some();
    let column = self.columns[slot].as_deref_mut()?;
    let (lod, reach) = (column.lod, column.reach);
    let cache = column.sections[layer].as_deref_mut()?;
    let queued = std::mem::take(&mut cache.queued);
    let revision = cache.revision;
    if !queued || !in_range || cache.is_current(lod, revision) {
      return None;
    }
    let need = MeshNeed::of(false, cache.flying(lod), revision, reach);
    (need == MeshNeed::Submit).then_some(lod)
  }

  /// Puts a section from `next_stale` back, whose job cannot start yet.
  ///
  /// # Panics
  ///
  /// When the section is not held.
  pub(crate) fn put_back(&mut self, at: SectionPos) {
    self.cache_mut(at).queued = true;
    self.stale.push(at);
  }

  /// Notes the job started for section `at` at `lod`, whose snapshot has
  /// the revision `revision`.
  ///
  /// # Panics
  ///
  /// When the section is not held.
  pub(crate) fn launch(&mut self, at: SectionPos, lod: Lod, revision: u32) {
    if self.cache_mut(at).launch(lod, revision) {
      self.flying += 1;
    }
  }

  /// The cache of section `at`.
  ///
  /// # Panics
  ///
  /// When the section is not held.
  fn cache_mut(&mut self, at: SectionPos) -> &mut LodCache {
    let (slot, layer) = self.locate(at).expect("the column is held");
    self.columns[slot]
      .as_deref_mut()
      .and_then(|column| column.sections[layer].as_deref_mut())
      .expect("a section taken from the stale list is held")
  }

  /// Says whether the eye is in the open air, from where the far ground
  /// hides what lies under it (R588).
  pub(crate) fn set_open_air(&mut self, open_air: bool) {
    self.open_air = open_air;
  }

  /// The sections of column `pos` that cannot be seen from the open air,
  /// as a mask like `drawn` (R588).
  ///
  /// The ground of the column and of the eight round it hides what lies
  /// more than `GROUND_COVER` blocks under the lowest place of it. The
  /// columns round it count, since a cliff shows its side to a lower one.
  /// APPROX: a cave that opens in a far cliff shows no more than its first
  /// blocks. Near columns, and columns whose neighbours are not all known,
  /// hide nothing.
  fn covered(&self, pos: ChunkPos) -> u32 {
    let near =
      |&(eye, _): &(ChunkPos, u32)| chunk_reach(pos, eye) < COVER_FROM;
    if self.centre.as_ref().is_none_or(near) {
      return 0;
    }
    let mut lowest = i32::MAX;
    for dz in -1..=1 {
      for dx in -1..=1 {
        let beside = ChunkPos::new(pos.x + dx, pos.z + dz);
        let ground = self
          .slot_in_range(beside)
          .map_or(NO_GROUND, |slot| self.ground[slot]);
        lowest = lowest.min(ground);
      }
    }
    if lowest == NO_GROUND {
      return 0;
    }
    // The whole layers up to the limit, counted from the lowest one.
    let limit = (lowest - GROUND_COVER).div_euclid(SECTION_SIZE);
    let layers = (limit - self.base).clamp(0, self.layers as i32);
    (1_u32 << layers) - 1
  }

  /// Adds to `out` the sections that `view` sees, front to back, each with
  /// its fade at the second `now` when a fade takes `fade_seconds`. The
  /// caller empties `out` before the first layer of a frame and sorts it
  /// after the last one (R603).
  ///
  /// `view` is that of the eye in the coordinates of this grid, `layer` the
  /// number of the grid in the frame, and `shift` what is added to its
  /// places for the coordinates of the eye (`Scene::shift_of`).
  ///
  /// A column is tested first, as the box from its lowest to its highest
  /// section with something to draw, and its sections only when the view
  /// reaches that box. The columns go by the distance of their chunk from
  /// the eye's chunk, and the sections of a column from the height of the
  /// eye up and then down. Of two sections that share a side the nearer
  /// one always comes first this way, so of two faces in one plane the
  /// same one wins as in an order by the exact distance.
  ///
  /// The great wings of a wing mount reach into the sections beside that of
  /// their hook, so a section with a mount is in view when the view reaches
  /// the box that is larger by `WINGS_REACH` (R600). A wing gate reaches out
  /// of the section of its middle cell by less (R632), and a banner by a
  /// block (R652).
  ///
  /// Sections that the far ground hides are left out and counted as culled
  /// (`covered`, R588).
  pub(crate) fn add_visible(
    &self,
    view: &ViewFrustum,
    shift: Vec3,
    layer: u8,
    now: f64,
    fade_seconds: f32,
    out: &mut VisibleTerrain,
  ) {
    let height = BlockPos::containing(view.eye()).section().y - self.base;
    let eye_layer = height.clamp(0, self.layers as i32) as u32;
    for &(slot, pos) in &self.order {
      let drawn = self.drawn[slot];
      if drawn == 0 {
        continue;
      }
      let lowest = drawn.trailing_zeros();
      let above = u32::BITS - drawn.leading_zeros();
      let (min, max) = self.span_box(pos, lowest, above);
      if !view.reaches(min - WINGS_REACH, max + WINGS_REACH) {
        out.culled += drawn.count_ones();
        continue;
      }
      let hidden = if self.open_air {
        drawn & self.covered(pos)
      } else {
        0
      };
      out.culled += hidden.count_ones();
      let column = self.columns[slot]
        .as_deref()
        .expect("a column that draws something is held");
      for height in nearest_first(drawn & !hidden, eye_layer) {
        let (min, max) =
          self.span_box(pos, height as u32, height as u32 + 1);
        // The meshes of what lies far out of the view are not looked up.
        let inside = view.reaches(min, max);
        if !inside && !view.reaches(min - WINGS_REACH, max + WINGS_REACH) {
          out.culled += 1;
          continue;
        }
        let cache = column.sections[height]
          .as_deref()
          .expect("a section that draws something has blocks");
        let (mesh, first) = cache
          .shown()
          .expect("a section that draws something has a mesh");
        if !inside && !mesh.reaches_out() {
          out.culled += 1;
          continue;
        }
        let section = VisibleSection {
          id: section_id(slot, height),
          layer,
          pos: mesh.pos(),
          corner: section_origin(mesh.pos()) + shift,
          fade: fade_amount(now, first, fade_seconds),
          place: cache.shown_place(),
        };
        out.push(section, mesh);
      }
    }
  }

  /// The box of the sections `lowest` up to and without `above` of chunk
  /// `pos`, as its corners with the smallest and the largest coordinates.
  fn span_box(
    &self,
    pos: ChunkPos,
    lowest: u32,
    above: u32,
  ) -> (Vec3, Vec3) {
    let side = f64::from(SECTION_SIZE);
    let min = Vec3::new(
      f64::from(pos.min_block_x()),
      (f64::from(self.base) + f64::from(lowest)) * side,
      f64::from(pos.min_block_z()),
    );
    let height = f64::from(above - lowest) * side;
    (min, min + Vec3::new(side, height, side))
  }

  /// The mesh that the section with the id `id` draws, if it draws one.
  ///
  /// # Panics
  ///
  /// When `id` is not below `SECTION_IDS`.
  pub(crate) fn mesh(&self, id: usize) -> Option<&SectionMesh> {
    assert!(id < SECTION_IDS, "section {id} is outside the grid");
    let column = self.columns[id / COLUMN_IDS].as_deref()?;
    let cache = column.sections.get(id % COLUMN_IDS)?.as_deref()?;
    cache.shown().map(|(mesh, _)| mesh)
  }

  /// Gives every held mesh to `upload`, which puts its faces on the GPU and
  /// returns the hold on them, when the GPU takes over the drawing.
  pub(crate) fn upload_meshes(
    &mut self,
    mut upload: impl FnMut(&mut SectionMesh) -> Option<MeshRange>,
  ) {
    for column in self.columns.iter_mut().flatten() {
      for cache in column.sections.iter_mut().flatten() {
        cache.upload_meshes(&mut upload);
      }
    }
  }

  /// The mesh that section `at` draws and the second its fade began.
  #[cfg(test)]
  pub(crate) fn shown(&self, at: SectionPos) -> Option<(&SectionMesh, f64)> {
    let (slot, layer) = self.locate(at)?;
    let column = self.columns[slot].as_deref()?;
    column.sections[layer].as_deref()?.shown()
  }

  /// The number of meshes held, of every section and level (stage 13). A
  /// section of air holds none.
  pub(crate) fn held(&self) -> usize {
    self.held
  }

  /// The sections in range that have their current mesh or need none.
  pub(crate) fn done(&self) -> usize {
    self.done
  }

  /// Whether every column within `reach` chunks of the eye is held and has
  /// the current mesh of each of its sections (R618). A column whose chunk
  /// is not `Full` yet is not held, so it counts as missing. False until a
  /// frame has placed the grid.
  pub(crate) fn near_built(&self, reach: u32) -> bool {
    let cells = self.rings.iter().zip(&self.order);
    let mut near = cells.filter(|(cell, _)| cell.2 <= reach);
    self.centre.is_some()
      && near.all(|(_, &(slot, _))| self.is_column_built(slot))
  }

  /// Whether the column in `slot` is held and all of its sections have their
  /// current mesh or need none.
  fn is_column_built(&self, slot: usize) -> bool {
    self.columns[slot]
      .as_deref()
      .is_some_and(|column| column.done == self.layers)
  }

  /// Whether `columns` columns in range are built whole: all that a ship has
  /// there, when it is their number (R618).
  pub(crate) fn has_built(&self, columns: usize) -> bool {
    self.done == columns * self.layers
  }

  /// Whether no section waits for a mesh, neither in the list nor from a
  /// job.
  pub(crate) fn is_settled(&self) -> bool {
    self.stale.is_empty() && self.flying == 0
  }

  /// The slot and the layer of section `at`, when its column is held.
  fn locate(&self, at: SectionPos) -> Option<(usize, usize)> {
    let slot = slot_of(at.chunk());
    let column = self.columns[slot].as_deref()?;
    let layer = usize::try_from(at.y - self.base).ok()?;
    let held = column.pos == at.chunk() && layer < self.layers;
    held.then_some((slot, layer))
  }

  /// Whether chunk `pos` lies within the render distance of the eye
  /// (R603).
  pub(crate) fn reaches(&self, pos: ChunkPos) -> bool {
    self.slot_in_range(pos).is_some()
  }

  /// The slot of chunk `pos`, or None when the chunk is out of the render
  /// distance.
  fn slot_in_range(&self, pos: ChunkPos) -> Option<usize> {
    let (eye, radius) = self.centre?;
    (chunk_reach(pos, eye) <= radius).then(|| slot_of(pos))
  }
}

/// The slot of chunk `pos`: its position modulo the side of the grid.
fn slot_of(pos: ChunkPos) -> usize {
  let (x, z) = (pos.x.rem_euclid(SIDE), pos.z.rem_euclid(SIDE));
  (z * SIDE + x) as usize
}

/// The id of section `layer` of the column in `slot`.
fn section_id(slot: usize, layer: usize) -> usize {
  slot * COLUMN_IDS + layer
}

/// The columns within `radius` chunks of the eye's chunk, nearest first
/// and in a fixed order at the same distance.
///
/// # Panics
///
/// When two of them would share a slot of the grid.
fn ring_cells(radius: u32) -> Vec<RingCell> {
  let reach =
    i32::try_from(radius).expect("the render distance fits an i32");
  assert!(
    reach < SIDE / 2,
    "a render distance of {radius} chunks does not fit the terrain grid"
  );
  let mut out = Vec::new();
  for dz in -reach..=reach {
    for dx in -reach..=reach {
      let far = dx.unsigned_abs().max(dz.unsigned_abs());
      out.push((dx, dz, far, Lod::for_distance(far, radius)));
    }
  }
  out.sort_by_key(|&(dx, dz, _, _)| (dx * dx + dz * dz, dx, dz));
  out
}

/// The lowest ground in `chunk`: the least height over its 256 places of
/// the top block that stops a body (R588). Water does not count.
fn low_ground(chunk: &Chunk) -> i32 {
  let places = (0..16).flat_map(|z| (0..16).map(move |x| (x, z)));
  places
    .map(|(x, z)| chunk.height(HeightmapKind::OceanFloor, x, z))
    .min()
    .expect("a chunk has 256 places")
}

/// Notes in `drawn`, the sections of a column that draw something, whether
/// section `layer` has anything to draw.
fn note_drawn(drawn: &mut u32, layer: usize, filled: bool) {
  let bit = 1_u32 << layer;
  if filled {
    *drawn |= bit;
  } else {
    *drawn &= !bit;
  }
}

/// The set bits of `drawn` from bit `eye` up, and then those below it
/// down: the sections of a column in the order of their distance from an
/// eye in layer `eye`, on each side of it.
fn nearest_first(drawn: u32, eye: u32) -> impl Iterator<Item = usize> {
  let above = u32::MAX << eye;
  let (mut up, mut down) = (drawn & above, drawn & !above);
  std::iter::from_fn(move || {
    if up != 0 {
      let layer = up.trailing_zeros();
      up &= up - 1;
      return Some(layer as usize);
    }
    if down == 0 {
      return None;
    }
    let layer = u32::BITS - 1 - down.leading_zeros();
    down &= !(1_u32 << layer);
    Some(layer as usize)
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::camera::Camera;
  use crate::mesh_place::MeshPlace;
  use crate::mesh_range::{ReturnedPlaces, RETURNED_MESSAGE};
  use crate::renderer::{half_tangents, section_centre};
  use crate::vertex::Vertex;
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{DimensionHeights, Rng};
  use haiku_world::SetBlockFlags;

  /// The eye the stale sections are put in order for.
  const EYE: Vec3 = Vec3::new(8.0, 8.0, 8.0);

  /// The sections of a column of the Overworld (Spec 1.1.3).
  const COLUMN: usize = 24;

  /// A world with the chunks of `chunks` loaded, each with its status and
  /// a stone block at (0, y, 0) for each y of `heights`.
  fn world_with(
    chunks: &[(ChunkPos, ChunkStatus)],
    heights: &[i32],
  ) -> World {
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let mut world = World::new(1, Rng::new(1), content);
    for &(pos, status) in chunks {
      let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
      for &y in heights {
        chunk.set_raw(0, y, 0, stone, content);
      }
      chunk.status = status;
      world.insert_chunk(chunk);
    }
    world
  }

  /// The `Full` chunks from -`reach` to `reach` on both axes.
  fn full_square(reach: i32) -> Vec<(ChunkPos, ChunkStatus)> {
    (-reach..=reach)
      .flat_map(|x| {
        (-reach..=reach)
          .map(move |z| (ChunkPos::new(x, z), ChunkStatus::Full))
      })
      .collect()
  }

  /// Has `grid` look at the loaded chunks of `world` at the second `now`,
  /// as the grid of the land does.
  fn follow(grid: &mut TerrainGrid, world: &World, now: f64) -> usize {
    grid.follow(world, world.loaded_chunks(), now)
  }

  /// Fills `seen` with what `view` sees of `grid` at the second `now`, as a
  /// frame with the land alone does.
  fn see(
    grid: &TerrainGrid,
    view: &ViewFrustum,
    now: f64,
    seen: &mut VisibleTerrain,
  ) {
    seen.clear();
    grid.add_visible(view, Vec3::ZERO, 0, now, 0.75, seen);
    seen.sort_translucent(view.eye());
  }

  /// A grid that has looked at `world` once, at second 0, from the chunk
  /// `eye` with the render distance `radius`.
  fn grid_of(world: &World, eye: ChunkPos, radius: u32) -> TerrainGrid {
    let heights = world.dimension.heights;
    let mut grid = TerrainGrid::new();
    grid.fit(heights.min_section(), heights.section_count());
    grid.place(eye, radius);
    follow(&mut grid, world, 0.0);
    grid
  }

  /// A mesh of section `at` with one opaque triangle, and a translucent
  /// one in the sections of height 1.
  fn mesh(at: SectionPos, lod: Lod, revision: u32) -> SectionMesh {
    let corner = Vertex {
      position: [0.0; 3],
      uv: [0.0; 2],
      tile: 0,
      block_light: 0.0,
      sky_light: 15.0,
      shade: 1.0,
      tint: [1.0; 3],
      looks: None,
    };
    let clear = if at.y == 1 { vec![corner; 3] } else { vec![] };
    let solid = vec![corner; 3];
    SectionMesh::new(at, revision, lod, solid, vec![], clear, vec![])
  }

  /// A hold on one face on the GPU, whose place comes back to `returned`.
  fn range(returned: &ReturnedPlaces) -> Option<MeshRange> {
    let place = MeshPlace {
      page: 0,
      first: 0,
      units: 1,
      faces: [1, 0, 0],
      order: None,
    };
    Some(MeshRange::new(place, returned))
  }

  /// Does what the mesh threads do, at the second `now`: makes the mesh of
  /// every section that needs one, and has `grid` look at `world` again.
  /// Returns the sections, in the order they were asked for.
  fn serve(
    grid: &mut TerrainGrid,
    world: &World,
    now: f64,
  ) -> Vec<(SectionPos, Lod)> {
    let mut made = Vec::new();
    grid.order_stale(EYE);
    while let Some((at, lod)) = grid.next_stale() {
      let revision = world.section_revision(at).expect("it is loaded");
      grid.launch(at, lod, revision);
      made.push((at, lod));
    }
    for &(at, lod) in &made {
      let revision = world.section_revision(at).expect("it is loaded");
      grid.arrive(mesh(at, lod, revision), None, now);
    }
    follow(grid, world, now);
    made
  }

  /// Writes the default state of `kind` at `cell`.
  fn put(world: &mut World, cell: BlockPos, kind: BlockKind) {
    let state = world.content().blocks.default_state(kind);
    world
      .set_block(cell, state, SetBlockFlags::RAW)
      .expect("the cell is loaded");
  }

  /// The section at (`x`, `y`, `z`).
  fn section(x: i32, y: i32, z: i32) -> SectionPos {
    SectionPos { x, y, z }
  }

  #[test]
  fn lag25_only_full_chunks_give_sections_to_mesh() {
    let world = world_with(
      &[
        (ChunkPos::new(0, 0), ChunkStatus::Full),
        (ChunkPos::new(1, 0), ChunkStatus::Decorated),
        (ChunkPos::new(0, 1), ChunkStatus::Terrain),
      ],
      &[-64],
    );
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 4);
    assert_eq!(follow(&mut grid, &world, 0.0), 1, "one chunk is Full");
    assert_eq!(grid.done(), COLUMN - 1, "its sections of air need nothing");
    assert!(!grid.is_settled());
    let made = serve(&mut grid, &world, 0.0);
    assert_eq!(made, vec![(section(0, -4, 0), Lod::Near)]);
    assert_eq!(grid.done(), COLUMN);
    assert!(grid.is_settled());
    assert_eq!(grid.held(), 1, "a section of air holds no mesh");
  }

  #[test]
  fn lag25_a_full_chunk_past_the_render_distance_is_left_out() {
    let full = ChunkStatus::Full;
    let far = ChunkPos::new(3, 0);
    let world =
      world_with(&[(ChunkPos::new(0, 0), full), (far, full)], &[-64]);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 2);
    assert_eq!(follow(&mut grid, &world, 0.0), 1);
    assert_eq!(serve(&mut grid, &world, 0.0).len(), 1);
    grid.place(ChunkPos::new(0, 0), 3);
    assert_eq!(follow(&mut grid, &world, 0.0), 2);
    let made = serve(&mut grid, &world, 0.0);
    assert_eq!(made, vec![(section(3, -4, 0), Lod::Far)]);
  }

  #[test]
  fn r583_only_a_chunk_that_changed_is_looked_at_again() {
    let mut world = world_with(&full_square(1), &[-64]);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 1);
    assert_eq!(serve(&mut grid, &world, 0.0).len(), 9);
    assert!(grid.is_settled());
    // A look counts the finished sections of the column anew, so a wrong
    // count shows which columns were looked at.
    let count = |grid: &TerrainGrid, x: i32| {
      let slot = slot_of(ChunkPos::new(x, 0));
      grid.columns[slot].as_deref().expect("it is held").done
    };
    for x in [0, 1] {
      let slot = slot_of(ChunkPos::new(x, 0));
      let column = grid.columns[slot].as_deref_mut().expect("it is held");
      column.done = 5;
    }
    follow(&mut grid, &world, 1.0);
    grid.place(ChunkPos::new(0, 0), 1);
    follow(&mut grid, &world, 1.0);
    assert_eq!((count(&grid, 0), count(&grid, 1)), (5, 5));
    put(&mut world, BlockPos::new(24, 72, 8), BlockKind::Dirt);
    follow(&mut grid, &world, 1.0);
    assert_eq!(count(&grid, 0), 5, "nothing changed there");
    assert_eq!(count(&grid, 1), COLUMN - 1, "one section is stale");
    let made = serve(&mut grid, &world, 1.0);
    assert_eq!(made, vec![(section(1, 4, 0), Lod::Far)]);
  }

  #[test]
  fn r583_a_section_that_turns_to_air_draws_nothing_at_once() {
    let mut world = world_with(&full_square(0), &[-64]);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 0);
    let cell = BlockPos::new(8, 72, 8);
    put(&mut world, cell, BlockKind::Dirt);
    follow(&mut grid, &world, 0.0);
    assert_eq!(serve(&mut grid, &world, 0.0).len(), 2);
    assert_eq!(grid.held(), 2);
    let slot = slot_of(ChunkPos::new(0, 0));
    assert_eq!(grid.drawn[slot].count_ones(), 2);
    // One more job is in flight when the block goes away.
    put(&mut world, cell, BlockKind::GrassBlock);
    follow(&mut grid, &world, 0.0);
    grid.order_stale(EYE);
    let (at, lod) = grid.next_stale().expect("the section is stale");
    grid.launch(at, lod, world.section_revision(at).expect("loaded"));
    let late = mesh(at, lod, world.section_revision(at).expect("loaded"));
    put(&mut world, cell, BlockKind::Air);
    follow(&mut grid, &world, 0.0);
    assert_eq!(grid.held(), 1);
    assert!(grid.is_settled(), "its job is waited for no longer");
    assert_eq!(grid.done(), COLUMN);
    assert_eq!(grid.drawn[slot], 1, "the ground alone");
    grid.arrive(late, None, 0.0);
    assert_eq!(grid.held(), 1, "the late mesh is dropped");
    assert!(grid.shown(cell.section()).is_none());
  }

  #[test]
  fn r583_the_first_block_in_the_air_does_not_fade_in() {
    let mut world = world_with(&full_square(0), &[-64]);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 0);
    serve(&mut grid, &world, 3.0);
    let ground = grid.shown(section(0, -4, 0)).expect("it is drawn");
    assert_eq!(ground.1, 3.0, "new land fades in with its first mesh");
    let cell = BlockPos::new(8, 72, 8);
    put(&mut world, cell, BlockKind::Dirt);
    follow(&mut grid, &world, 90.0);
    serve(&mut grid, &world, 90.0);
    let block = grid.shown(cell.section()).expect("it is drawn");
    assert_eq!(block.1, 0.0, "the chunk was in view as air since then");
  }

  #[test]
  fn r583_an_overtaken_mesh_is_shown_and_a_newer_one_asked_for() {
    let mut world = world_with(&full_square(3), &[-64]);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 8);
    serve(&mut grid, &world, 0.0);
    let cell = BlockPos::new(40, 72, 8);
    let at = cell.section();
    put(&mut world, cell, BlockKind::Dirt);
    follow(&mut grid, &world, 0.0);
    grid.order_stale(EYE);
    let (asked, lod) = grid.next_stale().expect("the section is stale");
    assert_eq!((asked, lod), (at, Lod::Near));
    let old = world.section_revision(at).expect("loaded");
    grid.launch(at, lod, old);
    // The section changes while its mesh is made. It is two chunks away,
    // so it waits for the job.
    put(&mut world, cell, BlockKind::GrassBlock);
    follow(&mut grid, &world, 0.0);
    grid.order_stale(EYE);
    assert_eq!(grid.next_stale(), None, "one job at a time");
    assert!(!grid.is_settled());
    grid.arrive(mesh(at, lod, old), None, 0.0);
    let shown = grid.shown(at).expect("the old mesh is drawn").0;
    assert_eq!(shown.revision(), old);
    follow(&mut grid, &world, 0.0);
    assert_eq!(serve(&mut grid, &world, 0.0), vec![(at, Lod::Near)]);
    let shown = grid.shown(at).expect("the new mesh is drawn").0;
    assert_eq!(Some(shown.revision()), world.section_revision(at));
    assert!(grid.is_settled());
  }

  #[test]
  fn r583_a_section_beside_the_eye_starts_a_second_job_at_once() {
    let mut world = world_with(&full_square(0), &[-64]);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 0);
    grid.order_stale(EYE);
    let (at, lod) = grid.next_stale().expect("the ground is stale");
    let old = world.section_revision(at).expect("loaded");
    grid.launch(at, lod, old);
    put(&mut world, BlockPos::new(8, -56, 8), BlockKind::Dirt);
    follow(&mut grid, &world, 0.0);
    grid.order_stale(EYE);
    assert_eq!(grid.next_stale(), Some((at, lod)));
    let new = world.section_revision(at).expect("loaded");
    grid.launch(at, lod, new);
    grid.arrive(mesh(at, lod, old), None, 0.0);
    assert!(grid.shown(at).is_none(), "the older job was overtaken");
    assert!(!grid.is_settled());
    grid.arrive(mesh(at, lod, new), None, 0.0);
    follow(&mut grid, &world, 0.0);
    assert!(grid.shown(at).is_some());
    assert!(grid.is_settled());
  }

  #[test]
  fn r583_a_section_that_is_put_back_is_asked_for_again() {
    let world = world_with(&full_square(0), &[-64]);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 0);
    for _ in 0..3 {
      grid.order_stale(EYE);
      let (at, _) = grid.next_stale().expect("the ground is stale");
      assert_eq!(grid.next_stale(), None);
      grid.put_back(at);
      assert!(!grid.is_settled());
    }
    assert_eq!(serve(&mut grid, &world, 0.0).len(), 1);
    assert!(grid.is_settled());
  }

  #[test]
  fn r618_the_land_near_the_eye_is_built_before_the_rest_of_it() {
    // The chunks up to 2 from the eye are there, and he sees 4 far.
    let world = world_with(&full_square(2), &[-64]);
    let home = ChunkPos::new(0, 0);
    assert!(!TerrainGrid::new().near_built(0), "nobody has looked yet");
    let mut grid = grid_of(&world, home, 4);
    assert!(!grid.near_built(0), "it has no mesh yet");
    // The share of the sections that need nothing is no answer: nearly all
    // of a column is air.
    assert_eq!(grid.done(), 25 * (COLUMN - 1));
    assert_eq!(serve(&mut grid, &world, 0.0).len(), 25);
    for (reach, built) in [(0, true), (2, true), (3, false), (12, false)] {
      assert_eq!(grid.near_built(reach), built, "within {reach}");
    }
    assert!(grid.has_built(25) && !grid.has_built(26));
    // A chunk beside him that goes away takes that back.
    grid.forget(ChunkPos::new(1, 0));
    assert!(grid.near_built(0) && !grid.near_built(1));
    // All that he sees is there, though the reach goes on beyond it.
    grid.place(home, 0);
    assert!(grid.near_built(12));
    grid.clear();
    assert!(!grid.near_built(0));
  }

  #[test]
  fn r583_a_column_that_leaves_the_range_keeps_its_meshes() {
    let world = world_with(&full_square(3), &[-64]);
    let home = ChunkPos::new(0, 0);
    let mut grid = grid_of(&world, home, 1);
    assert_eq!(serve(&mut grid, &world, 0.0).len(), 9);
    // Two chunks on, one row of the old range is still in range.
    grid.place(ChunkPos::new(2, 0), 1);
    assert_eq!(follow(&mut grid, &world, 0.0), 9);
    let made = serve(&mut grid, &world, 0.0);
    assert!(made.iter().all(|(at, _)| at.x >= 2), "{made:?}");
    let held = grid.held();
    grid.place(home, 1);
    assert_eq!(follow(&mut grid, &world, 0.0), 9);
    assert_eq!(serve(&mut grid, &world, 0.0), vec![], "all were kept");
    assert_eq!(grid.held(), held);
    assert_eq!(grid.done(), 9 * COLUMN);
  }

  #[test]
  fn r583_the_stale_list_forgets_what_the_eye_left_behind() {
    let world = world_with(&full_square(1), &[-64]);
    let home = ChunkPos::new(0, 0);
    let mut grid = grid_of(&world, home, 1);
    assert!(!grid.is_settled(), "nine sections wait");
    // Beside the old range nothing is loaded, so nothing waits there.
    grid.place(ChunkPos::new(20, 0), 1);
    assert!(grid.is_settled());
    assert_eq!(follow(&mut grid, &world, 0.0), 0);
    assert_eq!(serve(&mut grid, &world, 0.0), vec![]);
    grid.place(home, 1);
    assert_eq!(follow(&mut grid, &world, 0.0), 9);
    assert_eq!(serve(&mut grid, &world, 0.0).len(), 9);
    assert!(grid.is_settled());
  }

  #[test]
  fn r583_a_forgotten_chunk_leaves_nothing_behind() {
    let mut world = world_with(&full_square(1), &[-64, 72]);
    let home = ChunkPos::new(0, 0);
    let mut grid = grid_of(&world, home, 1);
    assert_eq!(serve(&mut grid, &world, 0.0).len(), 18);
    // The game says so itself.
    let gone = ChunkPos::new(1, 1);
    grid.forget(ChunkPos::new(1 + SIDE, 1));
    assert_eq!(grid.held(), 18, "another chunk with the same slot");
    grid.forget(gone);
    assert_eq!(grid.held(), 16);
    assert_eq!(grid.done(), 8 * COLUMN);
    assert!(grid.shown(section(1, -4, 1)).is_none());
    assert!(grid.shown(section(1, 4, 1)).is_none());
    // Nobody says so: the chunk is gone from the world.
    world.remove_chunk(gone).expect("it was loaded");
    world.remove_chunk(ChunkPos::new(0, 1)).expect("it was loaded");
    assert_eq!(follow(&mut grid, &world, 0.0), 7);
    assert_eq!(grid.held(), 14);
    assert_eq!(grid.done(), 7 * COLUMN);
    grid.clear();
    assert_eq!((grid.held(), grid.done()), (0, 0));
    assert!(grid.is_settled());
    assert!(grid.drawn.iter().all(|&drawn| drawn == 0));
  }

  #[test]
  fn r583_a_mesh_that_leaves_the_grid_leaves_the_gpu() {
    let mut world = world_with(&full_square(1), &[-64]);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 1);
    let returned = ReturnedPlaces::default();
    let back = || returned.lock().expect(RETURNED_MESSAGE).len();
    assert_eq!(serve(&mut grid, &world, 0.0).len(), 9);
    grid.upload_meshes(|_| range(&returned));
    assert_eq!(back(), 0);
    // The only block of a section goes away.
    put(&mut world, BlockPos::new(0, -64, 0), BlockKind::Air);
    follow(&mut grid, &world, 0.0);
    assert_eq!(back(), 1);
    // A chunk is unloaded.
    grid.forget(ChunkPos::new(1, 0));
    assert_eq!(back(), 2);
    // A mesh comes too late.
    let late = mesh(section(0, -4, 0), Lod::Near, 99);
    grid.arrive(late, range(&returned), 0.0);
    assert_eq!(back(), 3);
    // Another world opens.
    grid.clear();
    assert_eq!(back(), 10);
  }

  #[test]
  fn r583_a_chunk_far_behind_gives_its_slot_to_one_in_range() {
    let full = ChunkStatus::Full;
    let (near, far) = (ChunkPos::new(0, 0), ChunkPos::new(SIDE, 0));
    assert_eq!(slot_of(near), slot_of(far));
    let world = world_with(&[(near, full), (far, full)], &[-64]);
    let mut grid = grid_of(&world, near, 0);
    serve(&mut grid, &world, 0.0);
    assert_eq!(grid.held(), 1);
    grid.place(far, 0);
    assert_eq!((grid.held(), grid.done()), (0, 0));
    assert_eq!(follow(&mut grid, &world, 0.0), 1);
    assert_eq!(serve(&mut grid, &world, 0.0).len(), 1);
    assert!(grid.shown(section(SIDE, -4, 0)).is_some());
    assert!(grid.shown(section(0, -4, 0)).is_none());
    // The game unloads the old chunk later, which changes nothing.
    grid.forget(near);
    assert_eq!(grid.held(), 1);
  }

  #[test]
  fn r583_a_world_of_another_height_starts_empty() {
    let world = world_with(&full_square(0), &[-64]);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 0);
    serve(&mut grid, &world, 0.0);
    let nether = DimensionHeights::NETHER;
    grid.fit(nether.min_section(), nether.section_count());
    assert_eq!((grid.held(), grid.done()), (0, 0));
    assert!(grid.shown(section(0, -4, 0)).is_none());
  }

  #[test]
  fn r583_the_sections_of_a_column_go_up_and_down_from_the_eye() {
    let walk = |drawn: u32, eye: u32| -> Vec<usize> {
      nearest_first(drawn, eye).collect()
    };
    assert_eq!(walk(0b1011_0101, 4), vec![4, 5, 7, 2, 0]);
    assert_eq!(walk(0b1011_0101, 0), vec![0, 2, 4, 5, 7]);
    assert_eq!(walk(0b1011_0101, 31), vec![7, 5, 4, 2, 0]);
    assert_eq!(walk(0, 3), Vec::<usize>::new());
  }

  #[test]
  fn r583_the_largest_square_has_a_slot_for_each_chunk() {
    let cells = ring_cells(32);
    assert_eq!(cells.len(), 65 * 65);
    let mut slots: Vec<usize> = cells
      .iter()
      .map(|&(dx, dz, _, _)| slot_of(ChunkPos::new(dx - 7, dz + 90)))
      .collect();
    slots.sort_unstable();
    slots.dedup();
    assert_eq!(slots.len(), 65 * 65);
    assert_eq!((cells[0].0, cells[0].1), (0, 0), "the eye's chunk first");
    assert!(cells.iter().all(|&(dx, dz, reach, lod)| {
      let far = chunk_reach(ChunkPos::new(dx, dz), ChunkPos::new(0, 0));
      far == reach && lod == Lod::for_distance(reach, 32)
    }));
  }

  /// A camera at `eye` that looks along `yaw` and `pitch`.
  fn camera(eye: Vec3, yaw: f32, pitch: f32) -> Camera {
    Camera {
      eye,
      yaw,
      pitch,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 256.0,
    }
  }

  #[test]
  fn r583_a_frame_sees_what_the_walk_over_all_sections_saw() {
    // The sections -4, 0, 1 and 6 of 7 by 7 chunks, seen from 60 places.
    // The reference is the walk of every section in range before R583.
    let heights = [-64, 10, 20, 100];
    let world = world_with(&full_square(3), &heights);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 2);
    let mut seen = VisibleTerrain::default();
    let mut rng = Rng::new(583);
    let side = f64::from(SECTION_SIZE);
    for round in 0..60 {
      let eye = Vec3::new(
        rng.next_f64() * 48.0 - 16.0,
        rng.next_f64() * 260.0 - 100.0,
        rng.next_f64() * 48.0 - 16.0,
      );
      let yaw = rng.next_f32() * 360.0;
      let cam = camera(eye, yaw, rng.next_f32() * 160.0 - 80.0);
      let here = BlockPos::containing(eye).chunk();
      grid.place(here, 2);
      follow(&mut grid, &world, 0.0);
      serve(&mut grid, &world, 0.0);
      let view = ViewFrustum::new(&cam, half_tangents(&cam, 160, 90));
      see(&grid, &view, 10.0, &mut seen);
      let mut expected = Vec::new();
      let mut total = 0;
      for (pos, _) in full_square(3) {
        if chunk_reach(pos, here) > 2 {
          continue;
        }
        for y in heights {
          let at = section(pos.x, y.div_euclid(SECTION_SIZE), pos.z);
          let min = section_origin(at);
          total += 1;
          if view.reaches(min, min + Vec3::new(side, side, side)) {
            expected.push(at);
          }
        }
      }
      let place = |at: &SectionPos| (at.x, at.z, at.y);
      let order: Vec<SectionPos> =
        seen.sections.iter().map(|s| s.pos).collect();
      let mut found = order.clone();
      found.sort_by_key(place);
      expected.sort_by_key(place);
      assert_eq!(found, expected, "round {round}");
      assert_eq!(seen.culled as usize, total - found.len());
      assert_eq!(total, 25 * 4);
      let gap = |at: SectionPos| (section_centre(at) - eye).length_sq();
      // Of two sections side by side the nearer one is drawn first.
      for (k, &a) in order.iter().enumerate() {
        for &b in &order[k + 1..] {
          let apart = (a.x - b.x).abs()
            + (a.y - b.y).abs()
            + (a.z - b.z).abs();
          assert!(apart != 1 || gap(a) <= gap(b), "{a:?} before {b:?}");
        }
      }
      // The translucent layers go back to front.
      let back: Vec<f64> = seen
        .translucent
        .iter()
        .map(|&k| gap(seen.sections[k].pos))
        .collect();
      assert!(back.is_sorted_by(|a, b| a >= b), "round {round}");
      let clear = order.iter().filter(|at| at.y == 1).count();
      assert_eq!(back.len(), clear);
      for section in &seen.sections {
        let mesh = grid.mesh(section.id).expect("it draws a mesh");
        assert_eq!(mesh.pos(), section.pos);
        assert_eq!(section.fade, 1.0);
        assert!(section.id < SECTION_IDS);
      }
      assert_eq!(seen.triangles as usize, order.len() + clear);
    }
  }

  #[test]
  fn r600_the_great_wings_are_seen_beside_the_section_of_their_hook() {
    let world = world_with(&full_square(0), &[10]);
    let at = section(0, 0, 0);
    let hook = BlockPos::new(8, 10, 15);
    let mut seen = VisibleTerrain::default();
    // The section ends at z 16, and the eye looks away from it. The wings
    // may reach z 20.
    for (mounts, z, drawn) in [
      (vec![], 18.0, false),
      (vec![hook], 18.0, true),
      (vec![hook], 21.0, false),
    ] {
      let mut grid = grid_of(&world, at.chunk(), 0);
      grid.order_stale(EYE);
      let (stale, lod) = grid.next_stale().expect("the rock is stale");
      assert_eq!(stale, at);
      let revision = world.section_revision(at).expect("it is loaded");
      grid.launch(at, lod, revision);
      let made = mesh(at, lod, revision).with_mounts(mounts);
      grid.arrive(made, None, 0.0);
      follow(&mut grid, &world, 0.0);
      let cam = camera(Vec3::new(8.0, 8.0, z), 0.0, 0.0);
      let view = ViewFrustum::new(&cam, half_tangents(&cam, 64, 64));
      see(&grid, &view, 9.0, &mut seen);
      assert_eq!(seen.sections.len(), usize::from(drawn), "eye at {z}");
      assert_eq!(seen.extras.len(), usize::from(drawn), "eye at {z}");
      assert_eq!(seen.culled, u32::from(!drawn), "eye at {z}");
    }
  }

  #[test]
  fn r588_the_ground_of_a_column_is_its_lowest_place() {
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let mut chunk =
      Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    for lz in 0..16 {
      for lx in 0..16 {
        let y = if (lx, lz) == (3, 4) { 70 } else { 100 };
        chunk.set_raw(lx, y, lz, stone, content);
      }
    }
    assert_eq!(low_ground(&chunk), 71);
  }

  #[test]
  fn r588_far_ground_hides_what_lies_deep_under_it() {
    // The sections -4, 0 and 6 of 17 by 17 chunks.
    let world = world_with(&full_square(8), &[-64, 10, 100]);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 8);
    let home = slot_of(ChunkPos::new(0, 0));
    assert_eq!(grid.ground[home], NO_GROUND, "no mesh is there yet");
    serve(&mut grid, &world, 0.0);
    assert_eq!(grid.ground[home], -64, "all but one place is empty");
    grid.ground.fill(100);
    // Whole layers up to y 84 are hidden: the sections -4 to 4.
    let deep = (1 << 9) - 1;
    let covered = |grid: &TerrainGrid, x: i32| {
      grid.covered(ChunkPos::new(x, 0))
    };
    assert_eq!(covered(&grid, 5), 0, "too near");
    assert_eq!((covered(&grid, 6), covered(&grid, 7)), (deep, deep));
    assert_eq!(covered(&grid, 8), 0, "what lies beside it is not known");
    let cam = camera(Vec3::new(8.0, 200.0, 8.0), 0.0, 40.0);
    let view = ViewFrustum::new(&cam, half_tangents(&cam, 160, 90));
    let mut seen = VisibleTerrain::default();
    let mut counts = Vec::new();
    for open_air in [false, true] {
      grid.set_open_air(open_air);
      see(&grid, &view, 9.0, &mut seen);
      let all = seen.sections.len() + seen.culled as usize;
      assert_eq!(all, 17 * 17 * 3, "each one is drawn or culled");
      let hidden = |s: &&VisibleSection| {
        let reach = chunk_reach(s.pos.chunk(), ChunkPos::new(0, 0));
        (6..8).contains(&reach) && s.pos.y < 5
      };
      counts.push(seen.sections.iter().filter(hidden).count());
    }
    assert!(counts[0] > 0, "from inside a cave they are drawn");
    assert_eq!(counts[1], 0);
    // One low place beside it opens the view, and so does one unknown.
    let beside = slot_of(ChunkPos::new(7, 1));
    for ground in [-64, NO_GROUND] {
      grid.ground[beside] = ground;
      assert_eq!(covered(&grid, 6), 0);
    }
  }

  #[test]
  fn r583_new_land_fades_in() {
    let world = world_with(&full_square(0), &[-64]);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 0);
    serve(&mut grid, &world, 4.0);
    let cam = camera(Vec3::new(8.0, 40.0, 8.0), 0.0, 80.0);
    let view = ViewFrustum::new(&cam, half_tangents(&cam, 64, 64));
    let mut seen = VisibleTerrain::default();
    for (now, fade) in [(4.0, 0.0), (4.375, 0.5), (9.0, 1.0)] {
      see(&grid, &view, now, &mut seen);
      assert_eq!(seen.sections.len(), 1);
      assert!((seen.sections[0].fade - fade).abs() < 1e-6, "at {now}");
      assert_eq!(seen.sections[0].place, None, "on the CPU path");
    }
    let returned = ReturnedPlaces::default();
    grid.upload_meshes(|_| range(&returned));
    see(&grid, &view, 9.0, &mut seen);
    let place = seen.sections[0].place.expect("its faces are uploaded");
    assert_eq!(place.faces, [1, 0, 0]);
  }

  #[test]
  fn r583_an_empty_mesh_is_held_and_not_drawn() {
    let world = world_with(&full_square(0), &[-64]);
    let mut grid = grid_of(&world, ChunkPos::new(0, 0), 0);
    grid.order_stale(EYE);
    let (at, lod) = grid.next_stale().expect("the ground is stale");
    grid.launch(at, lod, 0);
    let bare =
      SectionMesh::new(at, 0, lod, vec![], vec![], vec![], vec![]);
    grid.arrive(bare, None, 0.0);
    follow(&mut grid, &world, 0.0);
    assert!(grid.is_settled());
    assert_eq!((grid.held(), grid.done()), (1, COLUMN));
    assert!(grid.drawn.iter().all(|&drawn| drawn == 0));
  }
}
