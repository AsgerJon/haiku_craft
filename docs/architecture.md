# Haiku Craft architecture (v1 contract)

The contract every implementer builds against. Rules come only from `cleanroom-game-description.md`
(game version 26.3), filtered by the v1 scope. [L123] is a spec line, "Spec 9.2.1" a section, R7 a
risk entry (section 12), S02a a reader digest.

## 1. Purpose and v1 boundary

1. v1 is a single-player survival voxel game set in the Overworld only.
2. Loop: explore, mine, craft, smelt, eat, fight, survive hunger, air, and falls, sleep, and live
   through day, night, and weather.
3. The world saves to our own binary format and reloads intact.
4. Out: multiplayer, Nether, End, structures, villagers, redstone, enchanting, potions, audio, and
   every DEFER item (no stubs at all).
5. Every scope item with label, crate, and wave: [coverage](coverage.md).

MUST is the core loop with spec values; SHOULD comes after MUST is done and tested; APPROX is our
own equivalent, recorded in the crate README; DEFER is absent (no code, no enum member, no stub).
SHOULD items extend the contract only through the members listed in section 3.12.

## 2. Crate graph

Package `haiku_x` lives in `crates/x` (haiku_craft in `crates/app`). Dependencies list the internal
crates without the `haiku_` prefix.

| Package | Wave | Depends on | Responsibility (surface in section 3) |
|---|---|---|---|
| haiku_core | W1 | nothing | math, ids, dimension data, Rng, noise, ticks, codec |
| haiku_content | W1 | core | static catalogs behind one `&'static Content` |
| haiku_world | W2 | core, content | chunks, blocks, light, fluids, fire, ticks, clock, weather, rules |
| haiku_items | W2 | core, content | stacks, inventories, block entities, menus, crafting, furnaces |
| haiku_gen | W3 | core, content, world | `Generator`: terrain, decoration, biome and spawn queries |
| haiku_player | W3 | core, content, world, items | `Player`, shared `Body` physics, survival, combat intake |
| haiku_mobs | W4 | core, content, world, items, player | `EntityStore`, AI, spawning, drops, orbs, TNT, arrows |
| haiku_save | W4 | core, content, world, items, player | world folders, region files, level and player records |
| haiku_render | W5 | core, content, world, items, player, mobs; png 0.17 | rasterizer, meshes, sky, HUD, GUI, PNG |
| haiku_game | W5 | core, content, world, gen, items, player, mobs, save | `Game` (screens, input), `Session` (tick, commands) |
| haiku_craft | W6 | core, content, world, gen, player, game, render; winit 0.30, softbuffer 0.4 | binary: window, input, frame loop, CLI, headless |

All internal crates and external versions are declared once in the root `[workspace.dependencies]`;
crates use `workspace = true`.

Consequences of the fixed graph, used throughout section 3:

- haiku_world sees neither items nor entities. It reports item drops, falling blocks, primed TNT,
  lightning candidates, and lost block entities as `WorldEvent` values that haiku_game routes to
  haiku_mobs, and sapling growth as `SaplingGrows`, routed to haiku_gen (tree shapes live there).
- haiku_craft names the types its calls need (`Content`, `GameMode`, `Difficulty`, `Generator`), so
  it depends on content, world, gen, and player directly; it is a sink, so no cycle results.
- haiku_items owns block entities (chest and furnace contents), since their slots hold `ItemStack`
  and the world cannot.
- haiku_player sees no entities. haiku_game passes the entity under the crosshair in as
  `EntityTarget` and gets intents back as `PlayerEvent`.
- haiku_save never decodes entities: haiku_mobs encodes them into one opaque blob per chunk that
  haiku_save stores verbatim.
- haiku_game cannot see haiku_render. Screens are a `UiFrame` of `UiPrim` values; haiku_craft paints
  each with one `GuiPainter` call and fills a `HudState` from game accessors (R4).

Module layout rules:

- One type per file (C4); every type in sections 3.1 to 3.11 already has its file in the skeleton
  (a section 3.12 type gets its file with its SHOULD feature). haiku_content groups files under
  `blocks/`, `items/`, `recipes/`, `mobs/`, `combat/`, `biomes/`, `tags/`, and keeps its data
  tables under `catalog/` in the same groups, one file per family (R77); other crates are flat.
  Group parents (`blocks.rs`) hold only `pub(crate) mod` lines.
- Behaviour too large for its type's file goes into a file of free functions named after the
  behaviour, taking the type as a parameter (`fluid_flow.rs` serves `World`); such files define no
  types (R34).
- Crate roots hold private module declarations (`mod x;`, never `pub mod`), `pub use` re-exports
  of every section 3 item, and crate docs; the mod and `pub use` lines sit in the Imports banner.
  Downstream crates import only through root re-exports, so every public item has one path. Data
  tables are `const` items or builder functions inside the file of the type they fill, except the
  haiku_content catalog tables, which live in `catalog/` family files (R77).
- Internal types are `pub(crate)`. An implementer may add `pub` items the owning crate needs, but
  may not change or remove a listed item without first updating this document. Each section 3.12
  member is pre-approved once the MUST gates of the crate that adds it pass (R51).

## 3. Shared contracts

### 3.0 Rules for every contract

- Signatures are written without bodies; `..` marks private state the implementer chooses. Listed
  `pub` items and fields are contract. Trailing comments cite spec sections by number. Lines of
  this document may run past 77 columns; source files may not (C1).
- Derives: a type whose fields are all `Copy` and that fits in 32 bytes derives `Clone, Copy, Debug,
  PartialEq`, plus `Eq, Hash` when no field is a float. Other owned data (heap fields, large arrays
  such as `NibbleArray`, holders of `&'static Content`) derives `Clone, Debug, PartialEq`, which the
  round-trip tests need. Types holding files, threads, channels, locks, or borrows (`WorldSave`,
  `ChunkLoader`, `MeshWorkers`, `Renderer`, `GuiPainter`, `Session`, `Game`, the tick contexts,
  `Scene`) and errors holding `std::io::Error` derive `Debug` only. Exceptions (R55): `EntityId`
  also derives `PartialOrd, Ord` (the `EntityStore` map key, ticked in id order); `Aabb`,
  `BlockHit`, `TravelOutcome`, and `EntityTarget` derive `Copy` although they exceed 32 bytes
  (they are passed by value); `Rng` derives `Clone, Debug, PartialEq, Eq` and never `Copy` (a
  stream is duplicated only through `fork` or an explicit `clone`); `Content` implements `Debug`
  by hand, printing registry counts only, so a failing `assert_eq!` on a holder stays short.
- Catalog access: long-lived owners (`World`, `Player`, `EntityStore`, `Generator`, `Renderer`,
  `WorldSave`, `Game`) take `content: &'static Content` in their constructor and keep it; value
  types (`ItemStack`, `Chunk`, `Section`, `Menu`, `Furnace`, `CraftingGrid`, `PlayerInventory`)
  take `c: &Content` per call. Only haiku_game, haiku_craft, and tests call `Content::get()`.
- Fallible input returns `Result` with the crate's named error enum; broken invariants panic with a
  message (C6) noted under `# Panics`. Every type used as an `Err` (errors, `SleepRefusal`,
  `ExperienceError`) implements `Display` and `std::error::Error`.
- Clippy (`all` at `-D warnings`): every type with an argument-free `new()` implements `Default` by
  calling it; every pub `len(&self)` has `pub fn is_empty(&self) -> bool` meaning exactly
  `len() == 0` (for `Container`, zero slots, not "holds no items"); no function takes more
  than 7 parameters, `self` included. `missing_docs` covers every pub item, field, and variant.
  Boxing an enum payload to satisfy `clippy::large_enum_variant` is a pre-approved contract change
  (candidate: `EntityKind::Mob`); `ChunkLoad::Loaded` is boxed already (R68).
- Property values are stored as `u8`. Value enums (`Half`, `SlabType`, `BedPart`, ...) have
  `fn index(self) -> u8` and `fn from_index(i: u8) -> Self` (panics out of range). `Facing` stores
  `Direction::index() as u8` (Down, Up, North, South, West, East), `HorizontalFacing` the position
  in `Direction::HORIZONTAL` (North, East, South, West), and `Axis` `Axis::index()` (X, Y, Z).
- Family enums have `const ALL: [Self; N]` and `fn name(self) -> &'static str` (snake_case):
  `RockKind`, `OreKind`, `MineralKind`, `WoodType`, `LeafType`, `DyeColor`, `CopperStage`, `SmallFlower`,
  `TallFlower`, `CropKind`, `SeedKind`, `ToolKind`, `ToolMaterial`, `ArmorPiece`, `ArmorMaterial`,
  `FoodKind`, `MobKind`, `Biome`.
- Each crate root re-exports these items with `pub use`.

### 3.1 haiku_core (crates/core/src)

```rust
// time_units.rs, grid_units.rs (constants only): 11.2.2, 1.4.2, 1.1.3, 1.1.1
pub const TICKS_PER_SECOND: u32 = 20;   pub const TICK_MILLIS: u64 = 50;   pub const TICKS_PER_MINUTE: u64 = 1_200;
pub const TICKS_PER_DAY: u64 = 24_000;  pub const CHUNK_WIDTH: i32 = 16;   pub const SECTION_SIZE: i32 = 16;
pub const SECTION_VOLUME: usize = 4_096;  pub const HORIZONTAL_LIMIT: i32 = 30_000_000;
pub struct BlockPos { pub x: i32, pub y: i32, pub z: i32 }
impl BlockPos { pub const fn new(x: i32, y: i32, z: i32) -> BlockPos; pub fn offset(self, d: Direction) -> BlockPos;
  pub fn add(self, dx: i32, dy: i32, dz: i32) -> BlockPos; pub fn chunk(self) -> ChunkPos;
  pub fn section(self) -> SectionPos; pub fn local_index(self) -> usize; // (y&15)<<8 | (z&15)<<4 | x&15
  pub fn center(self) -> Vec3; pub fn containing(v: Vec3) -> BlockPos; pub fn distance_sq(self, o: BlockPos) -> i64; }
pub struct ChunkPos { pub x: i32, pub z: i32 }
impl ChunkPos { pub const fn new(x: i32, z: i32) -> ChunkPos; pub fn min_block_x(self) -> i32;
  pub fn min_block_z(self) -> i32; pub fn block(self, lx: u8, y: i32, lz: u8) -> BlockPos;
  pub fn chebyshev(self, o: ChunkPos) -> i32; }
pub struct SectionPos { pub x: i32, pub y: i32, pub z: i32 }          // y = block_y >> 4
impl SectionPos { pub fn chunk(self) -> ChunkPos; pub fn min_block(self) -> BlockPos;
  pub fn offset(self, d: Direction) -> SectionPos; }
pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }                // + Add, Sub, Neg, Mul<f64>
impl Vec3 { pub const ZERO: Vec3; pub const fn new(x: f64, y: f64, z: f64) -> Vec3;
  pub fn dot(self, o: Vec3) -> f64; pub fn cross(self, o: Vec3) -> Vec3; pub fn length(self) -> f64;
  pub fn length_sq(self) -> f64; pub fn horizontal_length(self) -> f64; pub fn lerp(self, o: Vec3, t: f64) -> Vec3;
  pub fn normalized(self) -> Vec3;                                    // # Panics: zero vector
  pub fn from_angles(yaw_deg: f32, pitch_deg: f32) -> Vec3; }         // section 4.4
pub struct Aabb { pub min: Vec3, pub max: Vec3 }
impl Aabb { pub fn new(min: Vec3, max: Vec3) -> Aabb;                 // # Panics: min > max
  pub fn of_body(feet: Vec3, width: f64, height: f64) -> Aabb; pub fn offset(self, d: Vec3) -> Aabb;
  pub fn expand_towards(self, motion: Vec3) -> Aabb; pub fn inflate(self, dx: f64, dy: f64, dz: f64) -> Aabb;
  pub fn intersects(&self, o: &Aabb) -> bool; pub fn contains(&self, p: Vec3) -> bool; pub fn center(&self) -> Vec3;
  pub fn clip_x(&self, o: &Aabb, dx: f64) -> f64;                     // and clip_y, clip_z (sweeps)
  pub fn ray(&self, from: Vec3, to: Vec3) -> Option<(f64, Direction)>; }
pub enum Direction { Down, Up, North, South, West, East }             // North = -Z, East = +X
impl Direction { pub const ALL: [Direction; 6]; pub const HORIZONTAL: [Direction; 4]; // N, E, S, W
  pub fn offset(self) -> (i32, i32, i32); pub fn opposite(self) -> Direction; pub fn axis(self) -> Axis;
  pub fn index(self) -> usize; pub fn from_index(i: usize) -> Direction;  // # Panics: i >= 6
  pub fn from_yaw(yaw_deg: f32) -> Direction; pub fn rotate_cw(self) -> Direction; } // # Panics: Up, Down
pub enum Axis { X, Y, Z }
impl Axis { pub fn index(self) -> u8; pub fn from_index(i: u8) -> Axis; } // X 0, Y 1, Z 2; # Panics: i > 2
pub struct DimensionHeights { pub min_y: i32, pub height: i32, pub logical_height: i32 } // 1.1.2
impl DimensionHeights { pub const OVERWORLD: Self; pub const NETHER: Self; pub const END: Self; // data only
  pub fn max_y(&self) -> i32; pub fn section_count(&self) -> usize; pub fn min_section(&self) -> i32;
  pub fn contains_y(&self, y: i32) -> bool; }
pub struct DimensionType { pub heights: DimensionHeights, pub sea_level: i32, pub has_skylight: bool,
  pub has_ceiling: bool, pub has_weather: bool, pub ambient_light: f32, pub cloud_height: f64,
  pub monster_block_light_limit: u8, pub monster_light_max: u8 }     // 1.2.1 [L84-L90]; light [L299-L300]
impl DimensionType { pub const OVERWORLD: DimensionType; }
pub struct Rng { .. }                                                 // xoshiro256**, section 4.9
impl Rng { pub fn new(seed: u64) -> Rng; pub fn fork(&mut self, salt: u64) -> Rng;
  pub fn for_chunk(world_seed: i64, salt: u64, pos: ChunkPos) -> Rng;
  pub fn for_block(world_seed: i64, salt: u64, pos: BlockPos) -> Rng;
  pub fn next_u64(&mut self) -> u64; pub fn next_u32(&mut self) -> u32;
  pub fn next_f64(&mut self) -> f64; pub fn next_f32(&mut self) -> f32;   // [0, 1)
  pub fn below(&mut self, n: u32) -> u32;                             // [0, n); # Panics: n == 0
  pub fn range_i32(&mut self, lo: i32, hi: i32) -> i32;               // inclusive
  pub fn triangular(&mut self, lo: i32, hi: i32) -> i32;              // 2.8.1
  pub fn chance(&mut self, p: f64) -> bool; }                         // next_f64() < p
pub fn mix64(x: u64) -> u64;                                          // rng.rs, splitmix64 finalizer
pub fn hash_block(seed: i64, salt: u64, pos: BlockPos) -> u64;        // rng.rs
pub struct GradientNoise { .. }
impl GradientNoise { pub fn new(rng: &mut Rng) -> GradientNoise; pub fn sample2(&self, x: f64, z: f64) -> f64;
  pub fn sample3(&self, x: f64, y: f64, z: f64) -> f64; }
pub struct OctaveNoise { .. }                                         // octave k: wavelength / 2^k
impl OctaveNoise { pub fn new(rng: &mut Rng, first_wavelength: f64, amplitudes: &[f64]) -> OctaveNoise;
  pub fn sample2(&self, x: f64, z: f64) -> f64; pub fn sample3(&self, x: f64, y: f64, z: f64) -> f64; }
pub struct WorldSeed(pub i64);
impl WorldSeed { pub fn from_text(text: &str) -> Option<WorldSeed>; } // blank: None; 1.10.1
pub struct Rgb { pub r: u8, pub g: u8, pub b: u8 }
impl Rgb { pub const fn from_hex(rgb: u32) -> Rgb; pub fn to_u32(self) -> u32;
  pub fn lerp(self, o: Rgb, t: f32) -> Rgb; pub fn scale(self, f: f32) -> Rgb; }
pub const GLYPH_ADVANCE: i32 = 6;                                     // text_metrics.rs; 12.8.3
pub fn text_width(text: &str) -> i32;     // text_metrics.rs; canvas units at scale 1, render and game share it
pub struct EntityId(pub u32);  impl EntityId { pub const PLAYER: EntityId; }  // EntityId(0)
pub struct VersionInfo { pub name: &'static str, pub id: &'static str, pub series: &'static str,
  pub stable: bool, pub data_version: u32 }
impl VersionInfo { pub const CURRENT: VersionInfo; } // name "26.3", id "26.3", series "main", stable true, data_version 5023; 11.1 [L5043-L5046]
pub trait Codec: Sized { fn encode(&self, w: &mut BinWriter);
  fn decode(r: &mut BinReader<'_>) -> Result<Self, CodecError>; }
pub struct BinWriter { .. }                                           // big-endian
impl BinWriter { pub fn new() -> BinWriter; pub fn len(&self) -> usize; pub fn is_empty(&self) -> bool;
  pub fn into_bytes(self) -> Vec<u8>;
  pub fn u8(&mut self, v: u8);                     // likewise u16, u32, u64, i32, i64, f32, f64, bool
  pub fn bytes(&mut self, v: &[u8]); pub fn str(&mut self, v: &str); // u32 length prefix
  pub fn raw(&mut self, v: &[u8]); }
pub struct BinReader<'a> { .. }
impl<'a> BinReader<'a> { pub fn new(data: &'a [u8]) -> BinReader<'a>; pub fn remaining(&self) -> usize;
  pub fn u8(&mut self) -> Result<u8, CodecError>;                     // likewise every writer type
  pub fn bytes(&mut self, max: usize) -> Result<&'a [u8], CodecError>;
  pub fn str(&mut self, max: usize) -> Result<&'a str, CodecError>;
  pub fn raw(&mut self, n: usize) -> Result<&'a [u8], CodecError>;
  pub fn finish(self) -> Result<(), CodecError>; }                    // TrailingBytes unless at end
pub enum CodecError { UnexpectedEnd { needed: usize, remaining: usize }, LengthTooLarge { len: usize, max: usize },
  InvalidUtf8, InvalidValue { what: &'static str, value: u64 }, TrailingBytes { count: usize } }
```

`Codec` is implemented by `BlockPos`, `ChunkPos`, `Vec3`, `Rgb`, and the haiku_world types without
registry ids (`Clock`, `Weather`, `GameRules`, `Difficulty`). File headers, versions, and
checksums are haiku_save's concern, so `CodecError` has no magic, version, or checksum variant
(section 7).

### 3.2 haiku_content (crates/content/src)

Root, codec, and block registry (`content.rs`, `content_codec.rs`, `decode_context.rs`, `blocks/`):

```rust
pub struct Content { pub blocks: BlockRegistry, pub items: ItemRegistry, pub recipes: RecipeBook,
  pub cooking: CookingBook, pub tags: TagRegistry, .. }              // plus mob and biome tables
impl Content { pub fn get() -> &'static Content;                     // LazyLock of build()
  pub fn build() -> Content;                                          // # Panics: invalid data
  pub fn mob(&self, kind: MobKind) -> &MobDef; pub fn biome(&self, biome: Biome) -> &BiomeDef;
  pub fn mining_speed(&self, tool: Option<ItemId>, state: BlockStateId) -> MiningSpeed;  // 6.2.3
  pub fn block_drops(&self, state: BlockStateId, ctx: DropContext, rng: &mut Rng) -> Vec<ItemDrop>; // 4.1.3;
    // never a zero count: a roll of 0 is left out (R73)
  pub fn block_xp(&self, state: BlockStateId, rng: &mut Rng) -> u32;  // 4.4.4
  pub fn stripped(&self, b: BlockKind) -> Option<BlockKind>;          // axe, 6.2.5
  pub fn tilled(&self, b: BlockKind) -> Option<BlockKind>;            // hoe
  pub fn flattened(&self, b: BlockKind) -> Option<BlockKind>;         // shovel
  pub fn cooked(&self, item: ItemId) -> Option<ItemId>; }             // 8.6.1
pub trait ContentCodec: Sized { fn encode(&self, w: &mut BinWriter, content: &Content);
  fn decode(r: &mut BinReader<'_>, ctx: &mut DecodeContext) -> Result<Self, CodecError>; }
pub struct DecodeContext { pub content: &'static Content, pub unknown_blocks: Vec<String>,
  pub unknown_items: Vec<String> }                                    // 11.9, R13; 'static so Player can keep it
impl DecodeContext { pub fn new(content: &'static Content) -> DecodeContext; }
pub struct BlockId(pub u16);         impl BlockId { pub const AIR: BlockId; }
pub struct BlockStateId(pub u16);    impl BlockStateId { pub const AIR: BlockStateId; }
pub struct BlockRegistry { .. }
impl BlockRegistry { pub fn len(&self) -> usize; pub fn is_empty(&self) -> bool; pub fn state_count(&self) -> usize;
  pub fn defs(&self) -> &[BlockDef];                                  // index = BlockId (R77)
  pub fn def(&self, id: BlockId) -> &BlockDef;                        // # Panics: bad id
  pub fn id(&self, kind: BlockKind) -> BlockId;                       // # Panics: not registered
  pub fn try_id(&self, kind: BlockKind) -> Option<BlockId>;
  pub fn by_name(&self, n: &str) -> Result<BlockId, UnknownBlockName>; // C6, R81
  pub fn default_state(&self, kind: BlockKind) -> BlockStateId;
  pub fn info(&self, s: BlockStateId) -> &StateInfo;                  // hot path
  pub fn block_of(&self, s: BlockStateId) -> BlockId; pub fn kind_of(&self, s: BlockStateId) -> BlockKind;
  pub fn value(&self, s: BlockStateId, key: PropertyKey) -> Option<u8>; // None: block lacks key (R81)
  pub fn with_value(&self, s: BlockStateId, key: PropertyKey, v: u8) -> BlockStateId; // # Panics
  pub fn shape(&self, id: ShapeId) -> &[Aabb];                        // block-local 0..1
  pub fn describe(&self, s: BlockStateId) -> String;                  // "oak_stairs[facing=north,..]"
  pub fn parse_state(&self, text: &str) -> Result<BlockStateId, StateParseError>; } // C6
pub enum StateParseError { UnclosedBracket { text }, UnknownBlock { name }, MissingEquals { block, entry },
  UnknownProperty { block, key }, RepeatedProperty { block, key }, BadValue { block, source: PropertyValueError },
  OutOfRange { block, key, value, min, max } }                          // Display + Error
pub enum PropertyValueError { NotAnInteger { key, text, source: ParseIntError }, OutOfBounds { key, value, min, max },
  UnknownValue { key, text } }                                          // the parse failure is kept as source
pub struct UnknownBlockName { pub name: String }                      // the rejected text; Display + Error (R81)
pub struct BlockDef { pub kind: BlockKind, pub name: &'static str, pub display_name: &'static str,
  pub properties: &'static [PropertySpec], pub first_state: BlockStateId, pub state_count: u16,
  pub default_state: BlockStateId, pub hardness: f32,                // -1.0 unbreakable, 4.1.1
  pub resistance: f32, pub mineable: Option<ToolKind>,               // mineable tag, 4.6.1 (R77)
  pub requires_tool: bool, pub harvest_tier: HarvestTier, pub loot: BlockLoot,
  pub xp: Option<(u8, u8)>, pub flammability: Option<Flammability>, pub ignited_by_lava: bool,
  pub friction: f32, pub speed_factor: f32, pub jump_factor: f32,    // 0.6, 1.0, 1.0; 5.3.1
  pub fall_damage_factor: f32, pub bounce: f32,                      // 1.0; Hay 0.2, Bed 0.5; bed bounce 0.75
  pub model: BlockModel, pub item_stack: Option<u8> }                // None: no item (R77)
impl BlockDef { pub fn property_index(&self, key: PropertyKey) -> Option<usize>; // None: block lacks key (R81)
  pub fn owns(&self, s: BlockStateId) -> bool; }
pub struct StateInfo { pub block: BlockId, pub opacity: u8, pub emission: u8, pub flags: StateFlags,
  pub collision: ShapeId, pub outline: ShapeId, pub fluid: Option<FluidState>,
  pub render_layer: RenderLayer, pub tint: TintKind }
pub struct StateFlags(pub u16);  // consts AIR, FULL_CUBE, MOTION_BLOCKING, REPLACEABLE, RANDOM_TICKS,
  // FALLS, WATERLOGGED, REDSTONE_CONDUCTOR (8.2.2), SPAWNABLE_ON, CLIMBABLE, HAS_BLOCK_ENTITY,
  // WASHABLE (5.2.1), FLAMMABLE; NONE, SOLID; ROW_FLAGS (set by rows), DERIVED (AIR, FULL_CUBE,
  // MOTION_BLOCKING, WATERLOGGED, FLAMMABLE: computed per state by the registry; R77)
impl StateFlags { pub const fn contains(self, o: StateFlags) -> bool; pub const fn union(self, o: StateFlags) -> StateFlags;
  pub const fn intersects(self, o: StateFlags) -> bool; pub const fn without(self, o: StateFlags) -> StateFlags; }
pub struct PropertySpec { pub key: PropertyKey, pub min: u8, pub max: u8, pub default: u8 }
impl PropertySpec { pub const fn new(key: PropertyKey, min: u8, max: u8, default: u8) -> PropertySpec;
  pub const fn flag(key: PropertyKey, default: bool) -> PropertySpec; pub fn count(&self) -> u16;
  pub fn contains(&self, v: u8) -> bool; pub fn validate(&self, owner: &str); // # Panics: bad range
  pub const AXIS: &'static [PropertySpec]; .. }   // shared schemas: AXIS, SLAB, STAIRS, WALL, CONNECTED, LEAVES, ...
pub enum PropertyKey { Axis, Facing, HorizontalFacing, Half, SlabType, StairsShape, Waterlogged, Snowy,
  Persistent, Lit, Occupied, Open, InWall, Hanging, North, East, South, West, Up, Down, WallNorth, WallEast,
  WallSouth, WallWest, BedPart, ChestType, DoubleBlockHalf, Age, Layers, Distance, Moisture, Level, Stage,
  FlowerAmount, SegmentAmount }                                         // 4.2; Down and the amounts R80
impl PropertyKey { pub fn name(self) -> &'static str; pub fn is_boolean(self) -> bool; pub fn is_integer(self) -> bool;
  pub fn bounds(self) -> (u8, u8); pub fn value_text(self, v: u8) -> String;
  pub fn parse_value(self, text: &str) -> Result<u8, PropertyValueError>; }
pub struct ShapeId(pub u16);  impl ShapeId { pub const EMPTY: ShapeId; pub const FULL: ShapeId; }
pub enum BlockModel { Invisible, Cube, Column, Cross, Crop, Slab, Stairs, Fence, FenceGate, Wall, Pane,
  Carpet, SnowLayer, Fluid, Torch, WallTorch, Ladder, Bed, Chest, Cactus, Lantern, Fire, Farmland, Stem,
  Chain, Rod, Vine, LilyPad, Cocoa }                                    // last five R80
pub enum RenderLayer { Solid, Cutout, Translucent }                   // 13.1.6
pub enum TintKind { None, Grass, Foliage, Water, Fixed(Rgb) }         // 13.1.7
pub enum BlockLoot { Itself, Nothing, Item { item: ItemKind, min: u8, max: u8 },      // 4.1.3
  Chance { item: ItemKind, chance: f32, otherwise: ItemKind },        // gravel: flint 10 percent
  ShearsOr { sheared: ItemKind, sheared_count: u8, otherwise: ItemKind, chance: f32, min: u8, max: u8 },
    // short grass, ferns, dead bush, tall grass, cobweb [L1687][L1751] (R77)
  Leaves { sapling: Option<ItemKind>, sapling_chance: f32, stick_chance: f32, apple_chance: f32 }, // [L1677]: 0.05;
    // sticks 1..=2 at 0.02; apple 0.005 for Oak and Dark Oak, else 0.0; each rolled separately; Mangrove no sapling
  SnowLayers { per_layer: ItemKind }, Slab, LowerHalf, BedHead,
  Crop { ripe_age: u8, crop: ItemKind, ripe_min: u8, ripe_max: u8, seed: Option<ItemKind>,
    seed_min: u8, seed_max: u8, rare: Option<(ItemKind, f32)> }, Stem { seed: ItemKind },
  Amount { key: PropertyKey } }                                         // own item x value: Wildflowers, Leaf Litter (R80)
pub struct DropContext { pub tool_correct: bool, pub shears: bool, pub explosion_radius: Option<f32> }
impl DropContext { pub fn mined(tool_correct: bool, shears: bool) -> DropContext; }
pub enum CollisionRule { Model, Empty, Height(u8) }                  // 4.3: Powder Snow; Soul Sand, Mud 14 (R77)
pub struct Flammability { pub ignite: u8, pub burn: u8 }              // 5.5.3
pub enum FluidKind { Water, Lava }
pub struct FluidState { pub kind: FluidKind, pub amount: u8, pub falling: bool } // amount 1..=8
impl FluidState { pub fn is_source(&self) -> bool; pub fn height(&self) -> f32;  // amount / 9, 5.2.1
  pub fn source(kind: FluidKind) -> FluidState; pub fn from_level(kind: FluidKind, level: u8) -> FluidState;
  pub fn level(&self) -> u8; }  // Level 0 source, 1..=7 flowing (amount 8 - level), 8..=15 falling
pub enum Half { Bottom, Top }        pub enum SlabType { Bottom, Top, Double }
pub enum BedPart { Foot, Head }      pub enum ChestType { Single, Left, Right }
pub enum WallSide { None, Low, Tall }  pub enum DoubleBlockHalf { Lower, Upper }
pub enum StairsShape { Straight, InnerLeft, InnerRight, OuterLeft, OuterRight }
```

The v1 block catalog (R75). A family variant exists only for the combinations `BlockKind::all`
lists (stairs, slabs, and walls per `RockKind` follow Spec 4.4.2 [L1600-L1601] through
`RockKind::WITH_STAIRS`, `WITH_SLAB`, `WITH_WALL`); `id()` panics otherwise.

```rust
pub enum BlockKind { Air, Water, Lava, Fire, Bedrock, Obsidian, Rock(RockKind), RockStairs(RockKind),
  RockSlab(RockKind), RockWall(RockKind), PetrifiedOakSlab, GrassBlock, Mycelium, Podzol, Dirt, CoarseDirt, Farmland,
  DirtPath, Mud, PackedMud, MuddyMangroveRoots, Sand, RedSand,
  Gravel, Clay, SnowLayer, SnowBlock, Ice, PackedIce, BlueIce, FrostedIce, PowderSnow, SoulSand,
  MagmaBlock, Ore(OreKind), DeepslateOre(OreKind), MineralBlock(MineralKind), Log(WoodType),
  Wood(WoodType), StrippedLog(WoodType), StrippedWood(WoodType), Planks(WoodType),
  WoodStairs(WoodType), WoodSlab(WoodType), Fence(WoodType), FenceGate(WoodType), MangroveRoots,
  Leaves(LeafType), Sapling(WoodType), ShortGrass, Fern, TallGrass, LargeFern, DeadBush, Bush, FireflyBush,
  ShortDryGrass, TallDryGrass, Wildflowers, LeafLitter, Flower(SmallFlower), TallFlower(TallFlower), Cactus,
  CactusFlower, SweetBerryBush, Vine, LilyPad, Seagrass, TallSeagrass, Kelp, KelpPlant, Cocoa, SugarCane,
  BrownMushroom, RedMushroom, BrownMushroomBlock, RedMushroomBlock, MushroomStem, Crop(CropKind), PumpkinStem,
  MelonStem, Pumpkin, CarvedPumpkin, JackOLantern, Melon, HayBale, Glass, GlassPane,
  StainedGlass(DyeColor), StainedGlassPane(DyeColor), Wool(DyeColor), Carpet(DyeColor), Terracotta,
  DyedTerracotta(DyeColor), GlazedTerracotta(DyeColor), Concrete(DyeColor), ConcretePowder(DyeColor),
  Bed(DyeColor), CopperBlock(CopperStage), CutCopper(CopperStage), CutCopperStairs(CopperStage),
  CutCopperSlab(CopperStage), ChiseledCopper(CopperStage), CopperGrate(CopperStage), CopperBars(CopperStage),
  CopperChain(CopperStage), LightningRod(CopperStage), IronBars, IronChain, Torch, WallTorch, Lantern,
  SoulTorch, SoulWallTorch, SoulLantern, CopperTorch, CopperWallTorch, CopperLantern(CopperStage), Chest,
  CraftingTable, Furnace, BlastFurnace, Smoker, Bookshelf, Tnt, Cobweb, Ladder } // 539 kinds (R80, R81)
impl BlockKind { pub fn all() -> Vec<BlockKind>; }                    // every valid combination, Air first
pub enum RockKind { Stone, Cobblestone, MossyCobblestone, SmoothStone, StoneBricks, MossyStoneBricks,
  CrackedStoneBricks, ChiseledStoneBricks, Granite, PolishedGranite, Diorite, PolishedDiorite, Andesite,
  PolishedAndesite, Deepslate, CobbledDeepslate, PolishedDeepslate, DeepslateBricks,
  CrackedDeepslateBricks, DeepslateTiles, CrackedDeepslateTiles, ChiseledDeepslate, Tuff, PolishedTuff,
  ChiseledTuff, TuffBricks, ChiseledTuffBricks, Calcite, DripstoneBlock, Sandstone, ChiseledSandstone,
  CutSandstone, SmoothSandstone, RedSandstone, ChiseledRedSandstone, CutRedSandstone,
  SmoothRedSandstone, Bricks, MudBricks }                             // 4.4.1 overworld rows (R75)
impl RockKind { pub const WITH_STAIRS: [RockKind; 24]; pub const WITH_SLAB: [RockKind; 27];
  pub const WITH_WALL: [RockKind; 18]; }                              // 4.4.2 v1 subsets
pub enum OreKind { Coal, Iron, Copper, Gold, Redstone, Lapis, Diamond, Emerald }
pub enum MineralKind { Coal, Iron, Gold, Redstone, Lapis, Diamond, Emerald, RawIron, RawCopper, RawGold,
  Netherite }                                                          // Netherite R80
pub enum WoodType { Oak, Spruce, Birch, Jungle, Acacia, Cherry, DarkOak, PaleOak, Mangrove, Poplar } // R75
pub enum LeafType { Oak, Spruce, Birch, Jungle, Acacia, Cherry, DarkOak, PaleOak, Mangrove, RedPoplar,
  OrangePoplar, YellowPoplar }                                        // 4.4.6 [L1675]
impl LeafType { pub fn wood(self) -> WoodType; }
pub enum DyeColor { White, Orange, Magenta, LightBlue, Yellow, Lime, Pink, Gray, LightGray, Cyan,
  Purple, Blue, Brown, Green, Red, Black }                            // 4.4.9 order
pub enum CopperStage { Unaffected, Exposed, Weathered, Oxidized }     // 4.4.10
pub enum SmallFlower { Dandelion, Poppy, BlueOrchid, Allium, AzureBluet, RedTulip, OrangeTulip,
  WhiteTulip, PinkTulip, OxeyeDaisy, Cornflower, LilyOfTheValley, GoldenDandelion } // GoldenDandelion R80
pub enum TallFlower { Sunflower, Lilac, RoseBush, Peony }
pub enum CropKind { Wheat, Carrots, Potatoes, Beetroots }
```

Items, recipes, cooking (`items/`, `recipes/`):

```rust
pub struct ItemId(pub u16);
pub enum ItemKind { Block(BlockKind), Tool(ToolKind, ToolMaterial), Armor(ArmorPiece, ArmorMaterial),
  Food(FoodKind), Dye(DyeColor), Seeds(SeedKind), SpawnEgg(MobKind), Stick, Coal, Charcoal, RawIron,
  RawCopper, RawGold, IronIngot, CopperIngot, GoldIngot, IronNugget, GoldNugget, CopperNugget,
  Diamond, Emerald, LapisLazuli, Redstone, Flint, Feather, String, Leather, Bone, BoneMeal, Gunpowder,
  Wheat, Sugar, Paper, Book, Bowl, Bucket, WaterBucket, LavaBucket, MilkBucket, PowderSnowBucket,
  Snowball, ClayBall, Brick, Egg, GlassBottle, Arrow, Bow, Shield, Shears, FlintAndSteel, NetheriteIngot,
  NetheriteScrap, TurtleScute, CocoaBeans, TotemOfUndying }            // last five R80
impl ItemKind { pub fn all_without_blocks() -> Vec<ItemKind>; }       // 180 kinds; block items follow block rows
pub enum SeedKind { Wheat, Beetroot, Pumpkin, Melon }
pub struct ItemDef { pub kind: ItemKind, pub name: &'static str, pub display_name: &'static str,
  pub max_stack: u8, pub max_damage: u16,                             // 64, 16, 1; 0 = none; 6.1.2
  pub rarity: Rarity, pub fire_resistant: bool, pub places: Option<BlockKind>,
  pub fuel_ticks: u32,                                                // 0 = not fuel; 7.4.2
  pub craft_remainder: Option<ItemKind>, pub food: Option<FoodDef>, pub tool: Option<ToolDef>,
  pub armor: Option<(ArmorPiece, ArmorMaterial)>, pub use_kind: ItemUse }
pub enum ItemUse { None, Place, Eat, DrinkMilk, DrawBow, Block, FillBucket, EmptyBucket(FluidKind),
  PlacePowderSnow, Ignite, BoneMeal, Equip(ArmorPiece), ToolAction, SpawnEgg(MobKind) } // 8.2.10
pub struct ItemRegistry { .. }
impl ItemRegistry { pub fn len(&self) -> usize; pub fn is_empty(&self) -> bool;
  pub fn all(&self) -> &[ItemDef];                                    // index = ItemId
  pub fn def(&self, id: ItemId) -> &ItemDef; pub fn id(&self, kind: ItemKind) -> ItemId; // # Panics
  pub fn try_id(&self, kind: ItemKind) -> Option<ItemId>;
  pub fn by_name(&self, n: &str) -> Result<ItemId, UnknownItemName>;  // C6, R81
  pub fn block_item(&self, block: BlockId) -> Option<ItemId>; }
pub struct UnknownItemName { pub name: String }                       // the rejected text; Display + Error (R81)
pub struct ItemDrop { pub item: ItemId, pub count: u8 }
pub enum Rarity { Common, Uncommon, Rare, Epic }                      // fn color(self) -> Rgb; 6.1.3
pub enum ToolKind { Pickaxe, Axe, Shovel, Hoe, Sword }
pub enum ToolMaterial { Wood, Stone, Copper, Iron, Gold, Diamond, Netherite }
impl ToolMaterial { pub fn durability(self) -> u16; pub fn speed(self) -> f32; pub fn attack_bonus(self) -> f32;
  pub fn can_harvest(self, tier: HarvestTier) -> bool;                // 6.2.1, 6.2.2
  pub fn def(self) -> &'static ToolMaterialDef; }                     // its catalog row (R77)
pub struct ToolMaterialDef { pub material: ToolMaterial, pub durability: u16, pub speed: f32,
  pub attack_bonus: f32, pub tier: HarvestTier }
pub enum HarvestTier { None, Stone, Iron, Diamond }
impl HarvestTier { pub fn rank(self) -> u8; pub fn reaches(self, needed: HarvestTier) -> bool; }
pub struct ToolDef { pub kind: ToolKind, pub material: ToolMaterial, pub attack_damage: f32, // + base 1.0
  pub attack_speed: f32, pub wear_per_block: u16, pub wear_per_attack: u16 } // speed on base 4.0; 6.3.1
pub struct MiningSpeed { pub speed: f32, pub correct: bool }
pub enum ArmorPiece { Helmet, Chestplate, Leggings, Boots }
impl ArmorPiece { pub fn index(self) -> usize; pub fn unit_durability(self) -> u16; } // 11, 16, 15, 13
pub enum ArmorMaterial { Leather, Copper, Chainmail, Iron, Golden, Diamond, TurtleShell, Netherite }
impl ArmorMaterial { pub fn defense(self, p: ArmorPiece) -> u8; pub fn toughness(self) -> f32;
  pub fn knockback_resistance(self) -> f32; pub fn durability(self, p: ArmorPiece) -> u16; // 6.5.3
  pub fn has_piece(self, p: ArmorPiece) -> bool; pub fn def(self) -> &'static ArmorMaterialDef; }
pub struct ArmorMaterialDef { pub material: ArmorMaterial, pub durability_multiplier: u16,
  pub defense: [u8; 4], pub toughness: f32, pub knockback_resistance: f32 }  // per piece
pub enum FoodKind { Apple, BakedPotato, Beef, CookedBeef, Beetroot, BeetrootSoup, Bread, Carrot, Chicken,
  CookedChicken, ChorusFruit, Cod, CookedCod, Cookie, DriedKelp, EnchantedGoldenApple, GoldenApple,
  GoldenCarrot, HoneyBottle, MelonSlice, MushroomStew, Mutton, CookedMutton, PoisonousPotato, Porkchop,
  CookedPorkchop, Potato, Pufferfish, PumpkinPie, Rabbit, CookedRabbit, RabbitStew, RottenFlesh, Salmon,
  CookedSalmon, SpiderEye, SuspiciousStew, SweetBerries, GlowBerries, TropicalFish } // 6.8.3, 40 rows
pub struct FoodDef { pub nutrition: u8, pub saturation_modifier: f32, pub always_edible: bool,
  pub eat_ticks: u32, pub effects: &'static [FoodEffect], pub clears_poison: bool, pub remainder: Option<ItemKind> }
pub struct FoodEffect { pub effect: StatusEffect, pub amplifier: u8, pub ticks: u32, pub chance: f32 } // 6.8.4
pub struct Ingredient { pub items: Vec<ItemId> }                      // sorted
impl Ingredient { pub fn new(items: Vec<ItemId>) -> Ingredient; pub fn matches(&self, item: ItemId) -> bool; }
pub struct RecipeId(pub u16);
pub enum Recipe { Shaped(ShapedRecipe), Shapeless(ShapelessRecipe) }
impl Recipe { pub fn id(&self) -> RecipeId; pub fn result(&self) -> (ItemId, u8); }
pub struct ShapedRecipe { pub id: RecipeId, pub width: u8, pub height: u8,
  pub cells: Vec<Option<Ingredient>>, pub result: ItemId, pub count: u8 } // also mirrored; 7.2.1
pub struct ShapelessRecipe { pub id: RecipeId, pub ingredients: Vec<Ingredient>, pub result: ItemId, pub count: u8 }
pub struct RecipeBook { .. }
impl RecipeBook { pub fn all(&self) -> &[Recipe]; pub fn get(&self, id: RecipeId) -> &Recipe; }
pub enum CookingKind { Smelting, Blasting, Smoking }
pub enum CookingStation { Furnace, BlastFurnace, Smoker }
impl CookingStation { pub fn kind(self) -> CookingKind; pub fn speed_multiplier(self) -> u32;
  pub fn burn_divisor(self) -> u32; }                                 // 1 or 2; 7.4.1
pub struct CookingRecipe { pub kind: CookingKind, pub input: Ingredient, pub result: ItemId,
  pub xp: f32, pub ticks: u32 }                                       // 200 base
pub struct CookingBook { .. }
impl CookingBook { pub fn find(&self, kind: CookingKind, item: ItemId) -> Option<&CookingRecipe>;
  pub fn all(&self) -> &[CookingRecipe]; }
```

Mobs, combat, biomes, tags (`mobs/`, `combat/`, `biomes/`, `tags/`):

```rust
pub enum MobKind { Pig, Cow, Sheep, Chicken, Zombie, Skeleton, Creeper, Spider } // MUST set, 8.3
pub struct MobDef { pub kind: MobKind, pub name: &'static str, pub display_name: &'static str,
  pub category: SpawnCategory, pub max_health: f32, pub movement_speed: f64, pub attack: MobAttack,
  pub follow_range: f64, pub armor: f32, pub width: f64, pub height: f64, pub eye_height: f64, // R11
  pub fall_immune: bool, pub undead: bool, pub burns_in_daylight: bool, pub allowed_in_peaceful: bool,
  pub spawn_rule: SpawnRule, pub xp: XpReward, pub loot: &'static [LootEntry] }  // const rows (R77)
pub enum MobAttack { None, Melee { damage: f32 }, Bow, Explode { power: f32, fuse: i32 } }
pub enum XpReward { None, Fixed(u32), Between(u32, u32) }             // 8.6.3
pub enum SpawnCategory { Monster, Creature }                          // 8.1.2
impl SpawnCategory { pub fn cap(self) -> u32; pub fn is_friendly(self) -> bool; pub fn is_persistent(self) -> bool;
  pub fn despawn_distance(self) -> f64; pub fn spawn_interval(self) -> u64; } // 70, 10; 128; 1, 400
pub struct SpawnEntry { pub mob: MobKind, pub weight: u32, pub min_group: u8, pub max_group: u8 }
pub enum SpawnRule { MonsterLight, Animal }                           // 8.2.3, 8.2.4
pub struct LootEntry { pub item: LootItem, pub min: i8, pub max: i8, pub chance: f32,
  pub player_kill_only: bool, pub condition: LootCondition, pub cooks_when_burning: bool }
pub enum LootItem { Item(ItemKind), OwnWoolColor }     pub enum LootCondition { Always, NotSheared }
pub enum DamageType { Generic, GenericKill, OutOfWorld, Fall, InWall, Cramming, Drown, Starve, Freeze,
  Magic, InFire, OnFire, Lava, HotFloor, LightningBolt, Cactus, SweetBerryBush, FallingBlock, PlayerAttack,
  MobAttack, Arrow, Explosion, PlayerExplosion }                      // 10.1.2 v1 set; SweetBerryBush R80
impl DamageType { pub fn exhaustion(self) -> f32; pub fn scaling(self) -> DamageScaling; // 9.3.6, 10.1.1
  pub fn fixed_amount(self) -> Option<f32>;                           // Lava 4, Drown 2, InWall 1, ...
  pub fn ignores_armor(self) -> bool; pub fn pierces_shield(self) -> bool; pub fn no_knockback(self) -> bool;
  pub fn bypasses_invulnerability(self) -> bool; pub fn bypasses_effects(self) -> bool;
  pub fn is_fire(self) -> bool; pub fn hurts_helmet(self) -> bool; pub fn is_player_attack(self) -> bool;
  pub fn death_message(self) -> &'static str;                         // "{victim} ..." template
  pub fn def(self) -> &'static DamageTypeDef; }                       // its catalog row (R77)
pub struct DamageTypeDef { pub kind: DamageType, pub exhaustion: f32, pub scaling: DamageScaling,
  pub fixed_amount: Option<f32>, pub ignores_armor: bool, pub pierces_shield: bool, pub no_knockback: bool,
  pub bypasses_invulnerability: bool, pub bypasses_effects: bool, pub is_fire: bool, pub hurts_helmet: bool,
  pub is_player_attack: bool, pub death_message: &'static str }
pub enum DamageScaling { Never, WhenCausedByLivingNonPlayer, Always }
pub struct DamageSource { pub kind: DamageType, pub attacker: Option<EntityId>, pub attacker_is_player: bool,
  pub direct: Option<EntityId>, pub position: Option<Vec3> }
impl DamageSource { pub fn new(kind: DamageType) -> DamageSource;
  pub fn by(self, attacker: EntityId, is_player: bool) -> DamageSource;
  pub fn through(self, direct: EntityId) -> DamageSource; pub fn at(self, p: Vec3) -> DamageSource;
  pub fn scales_with_difficulty(&self) -> bool; }                     // 9.2.3
pub enum StatusEffect { Regeneration, Absorption, Resistance, FireResistance, Poison, Hunger, Nausea } // 10.9.2
impl StatusEffect { pub fn category(self) -> EffectCategory; pub fn color(self) -> Rgb;
  pub fn display_name(self) -> &'static str; pub fn def(self) -> &'static StatusEffectDef; }
pub struct StatusEffectDef { pub effect: StatusEffect, pub category: EffectCategory, pub color: Rgb,
  pub display_name: &'static str }
pub enum EffectCategory { Beneficial, Harmful, Neutral }
pub enum Biome { Plains, Forest, BirchForest, Taiga, SnowyPlains, Desert, Savanna, Swamp, WindsweptHills,
  Beach, River, FrozenRiver, Ocean, FrozenOcean }                    // R7
pub struct BiomeDef { pub biome: Biome, pub name: &'static str, pub display_name: &'static str,
  pub temperature: f32, pub downfall: f32, pub has_precipitation: bool,
  pub temperature_modifier: TemperatureModifier, pub sky_color: Rgb, pub fog_color: Rgb,
  pub water_color: Rgb, pub water_fog_color: Rgb, pub grass_color: Option<Rgb>,
  pub foliage_color: Option<Rgb>, pub grass_modifier: GrassModifier, pub monsters: &'static [SpawnEntry],
  pub creatures: &'static [SpawnEntry], pub creature_probability: f32, // 2.6.2, 8.2.5, 8.2.7
  pub flowers: &'static [(BlockKind, u32)] }  // weighted, 2.10.3; read by gen and by bone meal on grass
impl BiomeDef { pub fn precipitation(&self, temperature: f32) -> Precipitation; } // 1.5.5
pub enum Precipitation { None, Rain, Snow }
pub enum TemperatureModifier { None, Frozen }     pub enum GrassModifier { None, Swamp }
pub enum BlockTag { MineablePickaxe, MineableAxe, MineableShovel, MineableHoe, NeedsStoneTool,
  NeedsIronTool, NeedsDiamondTool, SwordEfficient, ShearsEfficient, Replaceable, Logs, Leaves, Planks,
  Saplings, SmallFlowers, TallFlowers, Crops, Climbable, FallDamageResetting, Infiniburn,
  MaintainsFarmland, Dirt, Sand, Ice, Wool, WoolCarpets, Beds, Fences, FenceGates, Walls, Slabs, Stairs,
  BaseStoneOverworld, AnimalsSpawnableOn, FeaturesCannotReplace, SnowLayerCannotSurviveOn } // 4.6
impl BlockTag { pub const ALL: [BlockTag; 36]; pub fn is_derived(self) -> bool; } // Mineable*, Needs*,
  // Replaceable, Climbable come from block rows; the rest from catalog/tags (R77)
pub enum ItemTag { Planks, Logs, Wool, Coals, Arrows, StoneToolMaterials, Sand, Saplings, SmallFlowers,
  WoolCarpets, Beds, Dyes }
impl ItemTag { pub const ALL: [ItemTag; 12]; }
pub struct TagRegistry { .. }
impl TagRegistry { pub fn block_has(&self, t: BlockTag, b: BlockId) -> bool;
  pub fn item_has(&self, t: ItemTag, i: ItemId) -> bool; pub fn blocks(&self, t: BlockTag) -> &[BlockId];
  pub fn items(&self, t: ItemTag) -> &[ItemId]; }
```

### 3.3 haiku_world (crates/world/src)

```rust
pub struct World { pub dimension: DimensionType, pub seed: i64, pub game_time: u64, // 1.4.1, every tick
  pub clock: Clock, pub weather: Weather, pub rules: GameRules, pub difficulty: Difficulty,
  pub difficulty_locked: bool, pub spawn: BlockPos, pub spawn_angle: f32, .. }
impl World {
  pub fn new(seed: i64, rng: Rng, content: &'static Content) -> World;
  pub fn content(&self) -> &'static Content; pub fn rng(&mut self) -> &mut Rng;
  pub fn insert_chunk(&mut self, chunk: Chunk);                       // # Panics: already present
  pub fn remove_chunk(&mut self, pos: ChunkPos) -> Option<Chunk>;     // # Panics: scheduled ticks remain
  pub fn chunk_positions(&self) -> Vec<ChunkPos>;
  pub fn chunk(&self, pos: ChunkPos) -> Option<&Chunk>; pub fn chunk_mut(&mut self, pos: ChunkPos) -> Option<&mut Chunk>;
  pub fn take_region(&mut self, center: ChunkPos) -> Option<ChunkRegion>;   // None unless all 9 loaded
  pub fn put_region(&mut self, region: ChunkRegion);
  pub fn finish_chunk(&mut self, pos: ChunkPos);                      // initial light, status Full (4.6)
  // Reads return None when the chunk is not loaded. A loaded column reads AIR outside the
  // height range (1.1.2), block light 0, and sky light 15 above the top, 0 below the bottom.
  pub fn block(&self, pos: BlockPos) -> Option<BlockStateId>;
  pub fn set_block(&mut self, pos: BlockPos, s: BlockStateId, f: SetBlockFlags) -> Result<BlockStateId, WorldError>;
  pub fn block_light(&self, pos: BlockPos) -> Option<u8>; pub fn sky_light(&self, pos: BlockPos) -> Option<u8>;
  pub fn brightness(&self, pos: BlockPos) -> Option<u8>;              // max(block, sky - darkening), 1.7.1
  pub fn sky_darkening(&self) -> u8; pub fn is_bright(&self) -> bool; // floor(15 - sky), < 4; 1.4.5, R10
  pub fn height(&self, kind: HeightmapKind, x: i32, z: i32) -> Option<i32>;
  pub fn biome(&self, pos: BlockPos) -> Option<Biome>; pub fn temperature(&self, pos: BlockPos) -> Option<f32>;
  pub fn precipitation(&self, pos: BlockPos) -> Option<Precipitation>;  // 1.5.5
  pub fn is_raining_at(&self, pos: BlockPos) -> bool; pub fn can_see_sky(&self, pos: BlockPos) -> bool;
  pub fn fluid(&self, pos: BlockPos) -> Option<FluidState>; pub fn fluid_flow(&self, pos: BlockPos) -> Vec3; // 5.2.7
  pub fn collisions(&self, area: Aabb) -> Vec<Aabb>;                  // unloaded chunks are solid, R27
  pub fn move_aabb(&self, aabb: Aabb, motion: Vec3, step_height: f64) -> MoveResult; // 5.3.1
  pub fn raycast(&self, from: Vec3, to: Vec3, fluids: FluidMode) -> Option<BlockHit>;
  pub fn is_in_wall(&self, aabb: Aabb) -> bool;                       // suffocation, 9.4
  pub fn place_block(&mut self, ctx: &PlaceContext) -> Result<BlockStateId, PlaceError>;
  pub fn break_block(&mut self, pos: BlockPos, ctx: BreakContext) -> Result<BrokenBlock, WorldError>;
    // never emits BlockEntityLost: its caller removes the block entity entry itself (4.10, R48)
  pub fn can_survive(&self, s: BlockStateId, pos: BlockPos) -> bool;
  pub fn apply_bone_meal(&mut self, pos: BlockPos) -> bool;           // true: the item is used up
    // crops +2..=5 stages [L1690]; sapling stage roll 0.45 [L1679], at stage 1 emits SaplingGrows;
    // grass: about 128 picks, short grass 0.125, flowers 0.10 from BiomeDef.flowers [L1605]
  pub fn tick_clock(&mut self); pub fn tick_weather(&mut self);       // 1.4.1 (game_time += 1 here), 1.5.3
  pub fn tick_blocks(&mut self, ticking: &[ChunkPos], players: &[Vec3]); // section 5 step 6
  pub fn schedule_tick(&mut self, pos: BlockPos, block: BlockId, delay: u32);
  pub fn scheduled_in(&self, pos: ChunkPos) -> Vec<ScheduledTick>;   // copy, for autosave
  pub fn take_scheduled(&mut self, pos: ChunkPos) -> Vec<ScheduledTick>; // removes, for unloading
  pub fn restore_scheduled(&mut self, ticks: Vec<ScheduledTick>);
  pub fn process_light(&mut self, max_steps: usize) -> usize;         // returns queue length left
  pub fn skip_night(&mut self);   // 1.6.2, 9.8.3 [L4121]: day time 0 if advance_time; clear if update_weather
  pub fn drain_events(&mut self) -> Vec<WorldEvent>;
  pub fn plan_explosion(&mut self, e: Explosion) -> ExplosionPlan;    // rays only, 5.6.2
  pub fn explosion_exposure(&self, center: Vec3, target: Aabb) -> f32;
  pub fn apply_explosion(&mut self, plan: ExplosionPlan) -> ExplosionOutcome;
  pub fn section_revision(&self, pos: SectionPos) -> Option<u32>; }
pub enum WorldError { ChunkNotLoaded(ChunkPos), OutOfHeight(BlockPos), Unbreakable(BlockPos) }
pub struct SetBlockFlags(pub u8);  // NEIGHBORS (shape updates, scheduled ticks), LIGHT; DEFAULT = both, RAW = none
pub enum WorldEvent { DropItems { pos: Vec3, drops: Vec<ItemDrop> },
  BlockFalling { pos: BlockPos, state: BlockStateId }, TntPrimed { pos: BlockPos }, // 5.4.2, 5.6.4; block removed
  LightningCandidate { pos: BlockPos }, BlockEntityLost { pos: BlockPos, old: BlockStateId }, // 1.5.6; 4.10
  SaplingGrows { pos: BlockPos, wood: WoodType } }                    // 4.4.6 [L1679]; random tick or bone meal
  // no rain events: the renderer reads World.weather (R56)
pub struct BlockHit { pub pos: BlockPos, pub face: Direction, pub point: Vec3 }
pub enum FluidMode { Ignore, SourcesOnly, Any }
pub struct MoveResult { pub motion: Vec3, pub on_ground: bool, pub hit_x: bool, pub hit_y: bool, pub hit_z: bool }
pub struct PlaceContext { pub block: BlockKind, pub pos: BlockPos, pub against: BlockPos, pub face: Direction,
  pub hit: Vec3, pub yaw: f32, pub pitch: f32, pub sneaking: bool, pub blockers: Vec<Aabb> } // entity boxes
pub enum PlaceError { NotReplaceable, CannotSurvive, Obstructed, OutOfHeight, ChunkNotLoaded }
pub struct BreakContext { pub tool_correct: bool, pub shears: bool, pub drop_items: bool }
pub struct BrokenBlock { pub old: BlockStateId, pub drops: Vec<ItemDrop>, pub xp: u32 }
pub struct Explosion { pub center: Vec3, pub radius: f32, pub fire: bool, pub interaction: ExplosionInteraction,
  pub source: DamageSource }                     // Explosion or PlayerExplosion, attacker for 10.1.1 scaling
pub enum ExplosionInteraction { Keep, Destroy, DestroyWithDecay }     // 5.6.2
pub struct ExplosionPlan { pub explosion: Explosion, pub blocks: Vec<BlockPos> }
pub struct ExplosionOutcome { pub destroyed: Vec<BlockPos>, pub drops: Vec<(BlockPos, ItemDrop)>,
  pub primed_tnt: Vec<BlockPos> }  // TNT blocks already removed; fire (5.6.2 step 5) is set by the world itself
pub struct ScheduledTick { pub pos: BlockPos, pub block: BlockId, pub due: u64 }
pub struct Chunk { pub pos: ChunkPos, pub status: ChunkStatus, pub dirty: bool, .. } // impl ContentCodec
impl Chunk {                                                          // # Panics: lx, lz > 15 or y outside
  pub fn new(pos: ChunkPos, heights: DimensionHeights) -> Chunk; pub fn block(&self, lx: u8, y: i32, lz: u8) -> BlockStateId;
  pub fn set_raw(&mut self, lx: u8, y: i32, lz: u8, s: BlockStateId, c: &Content) -> BlockStateId;
  pub fn section(&self, i: usize) -> &Section; pub fn section_mut(&mut self, i: usize) -> &mut Section;
  pub fn section_count(&self) -> usize; pub fn height(&self, kind: HeightmapKind, lx: u8, lz: u8) -> i32;
  pub fn recompute_heightmaps(&mut self, c: &Content); pub fn biome(&self, lx: u8, lz: u8) -> Biome;
  pub fn set_biome(&mut self, cell_x: u8, cell_z: u8, biome: Biome); }
pub enum ChunkStatus { Terrain, Decorated, Full }
pub struct ChunkRegion { .. }                                         // owns the 9 chunks around center
impl ChunkRegion {                                                    // # Panics: position outside region
  pub fn center(&self) -> ChunkPos; pub fn contains(&self, pos: BlockPos) -> bool;
  pub fn block(&self, pos: BlockPos) -> BlockStateId; pub fn set_block(&mut self, pos: BlockPos, s: BlockStateId) -> BlockStateId;
  pub fn height(&self, kind: HeightmapKind, x: i32, z: i32) -> i32; pub fn biome(&self, pos: BlockPos) -> Biome;
  pub fn center_chunk_mut(&mut self) -> &mut Chunk; pub fn content(&self) -> &'static Content; }
pub struct Section { .. }
impl Section { pub fn empty(sky: u8) -> Section; pub fn is_empty(&self) -> bool; pub fn get(&self, i: usize) -> BlockStateId;
  pub fn set(&mut self, i: usize, s: BlockStateId, c: &Content) -> BlockStateId; pub fn random_tickers(&self) -> u16;
  pub fn states(&self) -> Option<&[BlockStateId; 4096]>;              // None = all air
  pub fn block_light(&self) -> &LightLayer; pub fn block_light_mut(&mut self) -> &mut LightLayer;
  pub fn sky_light(&self) -> &LightLayer; pub fn sky_light_mut(&mut self) -> &mut LightLayer;
  pub fn revision(&self) -> u32; pub fn bump_revision(&mut self); }
pub enum LightLayer { Uniform(u8), Nibbles(Box<NibbleArray>) }
impl LightLayer { pub fn get(&self, i: usize) -> u8; pub fn set(&mut self, i: usize, v: u8); } // # Panics: v > 15
pub struct NibbleArray(pub [u8; 2048]);                               // low nibble = even index
impl NibbleArray { pub fn get(&self, i: usize) -> u8; pub fn set(&mut self, i: usize, v: u8); } // # Panics: v > 15
pub enum HeightmapKind { WorldSurface, MotionBlocking, OceanFloor }  // Heightmap itself is internal
pub struct Clock { pub total_ticks: u64, pub partial: f64, pub rate: f64, pub paused: bool } // 1.4.1
impl Clock { pub fn new() -> Clock; pub fn advance(&mut self, rule_on: bool); pub fn day_time(&self) -> u64;
  pub fn day(&self) -> u64; pub fn set(&mut self, total: u64); pub fn add(&mut self, ticks: u64);
  pub fn next_marker(&self, m: TimeMarker) -> u64; pub fn moon_phase(&self) -> MoonPhase;
  pub fn sky_light_factor(&self) -> f32; pub fn sky_color_factor(&self) -> f32; // keyframes [L200-L201]
  pub fn star_brightness(&self) -> f32; pub fn light_tint(&self) -> (Rgb, f32); // [L206], [L204]
  pub fn sun_angle(&self, partial: f32) -> f32;                       // degrees, eased [L207]
  pub fn horizon_glow(&self) -> Option<(Rgb, f32)>; pub fn monsters_burn(&self) -> bool; } // [L205] APPROX, [L208]
pub enum TimeMarker { WakeUp, Day, Noon, Night, Midnight }            // 0, 1000, 6000, 13000, 18000
impl TimeMarker { pub fn ticks(self) -> u64; pub fn from_name(n: &str) -> Option<TimeMarker>; }
pub enum MoonPhase { FullMoon, WaningGibbous, ThirdQuarter, WaningCrescent, NewMoon, WaxingCrescent,
  FirstQuarter, WaxingGibbous }
impl MoonPhase { pub fn from_day(day: u64) -> MoonPhase; pub fn brightness(self) -> f32; } // 1.8.2
pub struct Weather { pub raining: bool, pub thundering: bool, pub rain_time: i32, pub thunder_time: i32,
  pub clear_time: i32, pub rain_level: f32, pub thunder_level: f32, pub prev_rain_level: f32,
  pub prev_thunder_level: f32 }      // 1.5.2, 1.5.3; Codec decode sets rain_level and prev_rain_level
                                     // to 1.0 if raining else 0.0, thunder likewise [L242]
impl Weather { pub fn new(rng: &mut Rng) -> Weather; pub fn tick(&mut self, rng: &mut Rng) -> Option<bool>; // flip
  pub fn set(&mut self, kind: WeatherKind, duration: Option<u32>, rng: &mut Rng); pub fn clear_now(&mut self);
  pub fn kind(&self) -> WeatherKind; pub fn rain(&self, partial: f32) -> f32; pub fn thunder(&self, partial: f32) -> f32; }
pub enum WeatherKind { Clear, Rain, Thunder }
pub struct GameRules { pub advance_time: bool, pub update_weather: bool, pub random_tick_speed: i32,
  pub sleep_percentage: i32, pub snow_accumulation_height: i32, pub respawn_radius: i32, pub spawn_mobs: bool,
  pub spawn_monsters: bool, pub fire_spread_radius: i32, pub drowning_damage: bool, pub fall_damage: bool,
  pub fire_damage: bool, pub freeze_damage: bool, pub mob_griefing: bool, pub keep_inventory: bool,
  pub immediate_respawn: bool, pub natural_regeneration: bool, pub block_drops: bool, pub mob_loot: bool,
  pub mob_explosion_decay: bool, pub tnt_explosion_decay: bool, pub tnt_explodes: bool,
  pub water_source_conversion: bool, pub lava_source_conversion: bool, pub command_feedback: bool,
  pub death_messages: bool, pub spectators_generate_chunks: bool, pub max_entity_cramming: i32 } // 9.12
impl GameRules { pub fn new() -> GameRules; pub fn get(&self, k: GameRuleKey) -> GameRuleValue;  // defaults
  pub fn set(&mut self, k: GameRuleKey, v: GameRuleValue) -> Result<(), GameRuleError>; }
pub enum GameRuleKey { .. }  // one CamelCase variant per GameRules field, same order (AdvanceTime ..
                             // MaxEntityCramming); name() is the field name, the /gamerule id
impl GameRuleKey { pub const ALL: [GameRuleKey; 28]; pub fn name(self) -> &'static str;
  pub fn from_name(n: &str) -> Option<GameRuleKey>; pub fn bounds(self) -> Option<(i32, i32)>; }
pub enum GameRuleValue { Bool(bool), Int(i32) }
pub enum GameRuleError { WrongType { rule: GameRuleKey }, OutOfRange { rule: GameRuleKey, value: i32, min: i32, max: i32 } }
pub enum Difficulty { Peaceful, Easy, Normal, Hard }                  // ids 0..3, 9.11
impl Difficulty { pub fn id(self) -> u8; pub fn from_id(id: u8) -> Option<Difficulty>;
  pub fn name(self) -> &'static str; pub fn from_name(n: &str) -> Option<Difficulty>; }
```

While a session runs, `World` is authoritative for `game_time`, `clock`, `weather`, `rules`,
`difficulty`, `difficulty_locked`, `spawn`, and `spawn_angle`: `Session::create` copies them from
`LevelData` once, and `save_all` copies them back into `Session.level` before `save_level`.

Internal (`pub(crate)`): `Heightmap`, `TickQueue` (due tick, then insertion order),
`LightEngine` (BFS; loss max(1, opacity); sky light 15 falls without loss through opacity 0, Spec
1.7.1), and the behaviour files `fluid_flow.rs` (5.2), `fire_spread.rs` (5.5), `gravity_blocks.rs`
(5.4), `random_ticks.rs` (4.4 growth, decay, and `apply_bone_meal`), `block_updates.rs` (placement states, neighbour
shapes), `weather_effects.rs` (1.5.5, 1.5.6), `collision.rs`.

### 3.4 haiku_gen (crates/gen/src)

```rust
pub struct Generator { .. }                                           // Send + Sync, shared through Arc
impl Generator { pub fn new(seed: i64, content: &'static Content) -> Generator;
  pub fn generate_terrain(&self, pos: ChunkPos) -> Chunk;             // 2.12 steps 1-4, status Terrain
  pub fn decorate(&self, region: &mut ChunkRegion);                   // feature steps, status Decorated
  pub fn biome_at(&self, x: i32, y: i32, z: i32) -> Biome;
  pub fn climate_at(&self, x: i32, y: i32, z: i32) -> ClimateSample;  // F3 overlay
  pub fn find_spawn(&self) -> BlockPos;                               // dry land near 0, 0
  pub fn grow_tree(&self, world: &mut World, pos: BlockPos, wood: WoodType, rng: &mut Rng) -> bool; }
    // 4.4.6 [L1679]: replaces the sapling with a tree of its wood. Returns false and changes nothing
    // unless world.block(pos) is still Sapling(wood) and every cell the tree would write is loaded,
    // inside the height range, and one a tree may replace (2.10.2); it checks every cell before
    // writing any, so a stale SaplingGrows or a tree reaching an unloaded chunk writes nothing (R52)
pub struct ClimateSample { pub temperature: f64, pub humidity: f64, pub continentalness: f64,
  pub erosion: f64, pub ridges: f64, pub peaks_valleys: f64, pub depth: f64 } // 2.5.1
```

`generate_terrain` is pure: the same seed and position give the same chunk on any thread, in any
order. `decorate` writes only inside the region. Internal types, one file each: `NoiseRouter`
(fields of 2.2, APPROX), `TerrainShaper` (2.3.1 splines through the anchors), `BiomeSource` (2.5.3
tables plus the fold map, R7), `Aquifer` (2.4), `SurfaceBuilder` (2.7), `OreFeature`, `OreHost`,
`HeightDistribution`, `LargeVein` (2.8), `TreeKind` (oak, fancy oak, birch, spruce, pine, acacia,
swamp oak, jungle (R86); 2.10.2; shared by `decorate` and `grow_tree`, checking every position before writing
any), `TreeTarget` (tree_target.rs, R52: the trait through which `TreeKind` reads and writes,
`fn block(&self, pos: BlockPos) -> Option<BlockStateId>` and
`fn set(&mut self, pos: BlockPos, s: BlockStateId)`; implemented for `ChunkRegion`, which reads
None outside the region, and for `World`, which writes through `set_block` with
`SetBlockFlags::DEFAULT`, so light and remesh updates follow, and panics with a message on `Err`
because every cell was checked first), `PlantPatch` (2.10.3, 2.10.4, reading `BiomeDef.flowers`),
`Feature`, and `FeatureStep` with v1 members
`UndergroundOres`, `VegetalDecoration`, `TopLayerModification` in spec order (SHOULD steps join with
their features; structure steps are DEFER, S03 A1).

### 3.5 haiku_items (crates/items/src)

```rust
pub struct ItemStack { pub item: ItemId, pub count: u8, pub damage: u16,
  pub stew_effect: Option<(StatusEffect, u32)> }                      // Suspicious Stew, R23
impl ItemStack {
  pub fn new(item: ItemId, count: u8, c: &Content) -> ItemStack;      // # Panics: 0 or above max stack
  pub fn of(kind: ItemKind, count: u8, c: &Content) -> ItemStack; pub fn def<'c>(&self, c: &'c Content) -> &'c ItemDef;
  pub fn max_stack(&self, c: &Content) -> u8; pub fn stacks_with(&self, other: &ItemStack) -> bool;
  pub fn split(&mut self, n: u8) -> ItemStack;                        // # Panics: n >= count
  pub fn wear(&mut self, amount: u16, c: &Content) -> bool;           // true when broken, 6.1.2
  pub fn encode_slot(slot: &Option<ItemStack>, w: &mut BinWriter, c: &Content);
  pub fn decode_slot(r: &mut BinReader<'_>, ctx: &mut DecodeContext) -> Result<Option<ItemStack>, CodecError>; }
pub struct PlayerInventory { pub selected: u8, .. }                   // 41 slots, impl ContentCodec
impl PlayerInventory { pub const HOTBAR: Range<usize>; pub const MAIN: Range<usize>; // 0..9, 9..36
  pub const ARMOR: Range<usize>; pub const OFFHAND: usize;            // 36..40 head to feet, 40
  pub fn new() -> PlayerInventory; pub fn slot(&self, i: usize) -> Option<&ItemStack>;
  pub fn slot_mut(&mut self, i: usize) -> &mut Option<ItemStack>; pub fn hand(&self, h: Hand) -> Option<&ItemStack>;
  pub fn hand_mut(&mut self, h: Hand) -> &mut Option<ItemStack>; pub fn equipment(&self, s: EquipmentSlot) -> Option<&ItemStack>;
  pub fn insert(&mut self, stack: ItemStack, c: &Content) -> Option<ItemStack>; // leftover; merges first
  pub fn count(&self, item: ItemId) -> u32; pub fn find(&self, item: ItemId) -> Option<usize>;
  pub fn remove(&mut self, item: Option<ItemId>, max: u32) -> u32; pub fn take_all(&mut self) -> Vec<ItemStack>; }
pub struct Container { .. }
impl Container { pub fn new(size: usize) -> Container; pub fn len(&self) -> usize; pub fn is_empty(&self) -> bool;
  pub fn slot(&self, i: usize) -> Option<&ItemStack>; pub fn slot_mut(&mut self, i: usize) -> &mut Option<ItemStack>;
  pub fn take_all(&mut self) -> Vec<ItemStack>; }
pub enum EquipmentSlot { Mainhand, Offhand, Head, Chest, Legs, Feet } // 6.5.1
impl EquipmentSlot { pub fn for_piece(p: ArmorPiece) -> EquipmentSlot; }
pub enum Hand { Main, Off }
pub struct CraftingGrid { pub width: u8, .. }                         // 2 or 3, 7.2.1
impl CraftingGrid { pub fn new(width: u8) -> CraftingGrid;            // # Panics: not 2 or 3
  pub fn cell(&self, i: usize) -> Option<&ItemStack>; pub fn cell_mut(&mut self, i: usize) -> &mut Option<ItemStack>;
  pub fn find_match(&self, c: &Content) -> Option<CraftMatch>;
  pub fn consume(&mut self, m: &CraftMatch, c: &Content) -> Vec<ItemStack>; // remainders, 6.1.7
  pub fn take_all(&mut self) -> Vec<ItemStack>; }
pub struct CraftMatch { pub recipe: RecipeId, pub result: ItemStack, pub mirrored: bool }
pub struct Furnace { pub station: CookingStation, pub input: Option<ItemStack>, pub fuel: Option<ItemStack>,
  pub output: Option<ItemStack>, pub burn_left: u32, pub burn_total: u32, pub progress: u32,
  pub xp_credit: f32 }                                                // 7.4.1
impl Furnace { pub fn new(station: CookingStation) -> Furnace; pub fn tick(&mut self, c: &Content) -> FurnaceTick;
  pub fn cook_total(&self, c: &Content) -> u32; pub fn take_xp(&mut self, rng: &mut Rng) -> u32; } // floor + chance
pub struct FurnaceTick { pub lit: bool, pub lit_changed: bool }
pub enum BlockEntity { Chest(Container), Furnace(Furnace) }          // impl ContentCodec
pub struct BlockEntities { .. }
impl BlockEntities { pub fn new() -> BlockEntities; pub fn positions(&self) -> Vec<BlockPos>;
  pub fn get(&self, p: BlockPos) -> Option<&BlockEntity>; pub fn get_mut(&mut self, p: BlockPos) -> Option<&mut BlockEntity>;
  pub fn insert(&mut self, p: BlockPos, e: BlockEntity);              // # Panics: occupied
  pub fn remove(&mut self, p: BlockPos) -> Option<BlockEntity>;
  pub fn in_chunk(&self, c: ChunkPos) -> Vec<(BlockPos, &BlockEntity)>;
  pub fn take_chunk(&mut self, c: ChunkPos) -> Vec<(BlockPos, BlockEntity)>; }
pub enum MenuKind { Inventory, Crafting, Furnace(CookingStation), Chest { rows: u8 } } // 12.4
pub struct Menu { pub kind: MenuKind, pub targets: Vec<BlockPos>, pub cursor: Option<ItemStack>, .. }
impl Menu { pub fn inventory() -> Menu; pub fn crafting_table() -> Menu;
  pub fn furnace(station: CookingStation, pos: BlockPos) -> Menu; pub fn chest(positions: Vec<BlockPos>) -> Menu;
  pub fn slots(&self) -> Vec<SlotRef>;                                // screen order
  pub fn stack(&self, s: SlotRef, inv: &PlayerInventory, e: &BlockEntities) -> Option<ItemStack>;
  pub fn click(&mut self, a: ClickAction, inv: &mut PlayerInventory, e: &mut BlockEntities, c: &Content,
    rng: &mut Rng) -> ClickResult;                                    // 12.4 slot rules
  pub fn close(&mut self, inv: &mut PlayerInventory, c: &Content) -> Vec<ItemStack>; } // stacks to drop
pub enum SlotRef { Player(usize), Grid(usize), GridResult, Container { target: usize, index: usize },
  FurnaceInput, FurnaceFuel, FurnaceOutput }
pub enum ClickAction { Primary(SlotRef), Secondary(SlotRef), QuickMove(SlotRef),
  HotbarSwap { slot: SlotRef, hotbar: u8 }, OffhandSwap(SlotRef), Drop { slot: SlotRef, whole: bool },
  Gather(SlotRef), SpreadEven(Vec<SlotRef>), SpreadOne(Vec<SlotRef>), DropCursor { whole: bool } }
pub struct ClickResult { pub dropped: Vec<ItemStack>, pub xp: u32, pub crafted: Option<RecipeId> }
pub struct ArmorStats { pub armor: f32, pub toughness: f32, pub knockback_resistance: f32 }
impl ArmorStats { pub fn of(inv: &PlayerInventory, c: &Content) -> ArmorStats;
  pub fn reduce(&self, amount: f32) -> f32; pub fn wear(amount: f32) -> u16; } // 6.5.2, 10.2.3; max(1, a / 4)
```

### 3.6 haiku_player (crates/player/src)

```rust
pub struct Player { pub body: Body, pub inventory: PlayerInventory, pub menu: Option<Menu>,
  pub game_mode: GameMode, pub previous_game_mode: Option<GameMode>, pub abilities: Abilities,
  pub health: f32, pub absorption: f32, pub food: FoodData, pub experience: Experience,
  pub effects: ActiveEffects, pub damage_window: DamageWindow, pub sleep: SleepState,
  pub respawn: Option<RespawnPoint>, pub pose: Pose, pub sprinting: bool, pub sneaking: bool,
  pub perspective: Perspective, pub ticks_since_swing: u32, pub mining: Option<MiningState>,
  pub using: Option<ItemUseState>, pub dead: bool, pub death_ticks: u32, pub score: u32, // xp total [L5479]
  pub last_death: Option<BlockPos>, .. }                              // impl ContentCodec
impl Player {
  pub fn new(feet: Vec3, mode: GameMode, content: &'static Content) -> Player;
  pub fn tick(&mut self, input: &PlayerInput, ctx: &mut PlayerTickContext<'_>) -> Vec<PlayerEvent>;
  pub fn hurt(&mut self, src: &DamageSource, amount: f32, world: &mut World) -> HurtOutcome; // 9.2.3, 10.2;
    // a hurt sleeper wakes (wake_up clears Occupied) [L4657]
  pub fn heal(&mut self, amount: f32); pub fn max_health(&self) -> f32; pub fn eye_pos(&self) -> Vec3;
  pub fn look(&self) -> Vec3; pub fn block_reach(&self) -> f64; pub fn entity_reach(&self) -> f64; // 9.16
  pub fn attack_strength(&self, partial: f32) -> f32;                 // 10.3.1
  pub fn knockback(&mut self, strength: f64, dx: f64, dz: f64);       // 10.4.1
  pub fn set_game_mode(&mut self, mode: GameMode);                    // 9.10
  pub fn start_sleeping(&mut self, bed: BlockPos, monsters_near: bool, w: &mut World) -> Result<(), SleepRefusal>;
    // 9.8.2: first sets `respawn` to the bed, even when it then refuses [L4116]; checks in 9.8.2 order
  pub fn refuse_sleep(&mut self, why: SleepRefusal) -> PlayerEvent; pub fn wake_up(&mut self, w: &mut World);
  pub fn is_deeply_asleep(&self) -> bool;                             // 100 ticks, 9.8.3
  pub fn respawn(&mut self, w: &mut World) -> RespawnOutcome; }       // 9.9.3
pub struct PlayerInput { pub forward: f32, pub strafe: f32, pub jump: bool, pub sneak: bool, pub sprint: bool,
  pub yaw: f32, pub pitch: f32, pub attack: bool, pub use_item: bool, pub pick_block: bool,
  pub hotbar: Option<u8>, pub drop: Option<bool>, pub swap_hands: bool, pub toggle_flight: bool }
pub struct PlayerTickContext<'a> { pub world: &'a mut World, pub block_entities: &'a mut BlockEntities,
  pub target: Option<EntityTarget>, pub entity_boxes: &'a [Aabb], pub rng: &'a mut Rng }
pub enum PlayerEvent { BlockBroken { pos: BlockPos, drops: Vec<ItemStack>, xp: u32 }, // drops include a removed block entity's contents (R48)
  BlockPlaced { pos: BlockPos, state: BlockStateId }, Attacked { target: EntityId, hit: MeleeHit },
  UsedOnEntity { target: EntityId, hand: Hand }, ArrowShot { pos: Vec3, velocity: Vec3, critical: bool },
  ItemDropped { stack: ItemStack, pos: Vec3, velocity: Vec3 }, ItemsSpilled { pos: Vec3, stacks: Vec<ItemStack> },
  SleepRequested { bed: BlockPos }, TntIgnited { pos: BlockPos },     // TNT block already removed
  SpawnEggUsed { mob: MobKind, feet: Vec3, egg: Option<ItemStack> },  // 8.2.10, R67: egg already taken from
    // the hand, None under infinite_materials; feet (p.x + 0.5, p.y, p.z + 0.5), p = hit.pos.offset(hit.face)
  Died { message: String, drops: Vec<ItemStack>, xp: u32 }, Message(String) }
pub struct Body { pub pos: Vec3, pub prev_pos: Vec3, pub velocity: Vec3, pub yaw: f32, pub pitch: f32,
  pub prev_yaw: f32, pub prev_pitch: f32, pub on_ground: bool, pub horizontal_collision: bool,
  pub fall_distance: f64, pub in_water: bool, pub in_lava: bool, pub eyes_in_water: bool,
  pub in_powder_snow: bool, pub fire_ticks: i32, pub frozen_ticks: i32, pub air: i32, pub params: BodyParams }
impl Body { pub fn new(feet: Vec3, params: BodyParams) -> Body; pub fn aabb(&self) -> Aabb;
  pub fn travel(&mut self, w: &World, input: Vec3, speed: f64, flying: bool) -> TravelOutcome; // 5.3.1-5.3.3
  pub fn update_fluids(&mut self, w: &World); pub fn lerp_pos(&self, partial: f32) -> Vec3; } // 5.2.7
pub struct BodyParams { pub width: f64, pub height: f64, pub eye_height: f64, pub gravity: f64,
  pub step_height: f64, pub fall_immune: bool, pub fire_immune: bool }
pub struct TravelOutcome { pub landed: Option<f64>, pub landed_on: Option<BlockStateId>, pub moved: Vec3 }
pub enum Pose { Standing, Sneaking, Swimming, Sleeping, Dying }
impl Pose { pub fn size(self) -> (f64, f64, f64); }                   // width, height, eye; 9.1.2
pub enum GameMode { Survival, Creative, Adventure, Spectator }        // ids 0..3
impl GameMode { pub fn id(self) -> u8; pub fn from_id(id: u8) -> Option<GameMode>; pub fn name(self) -> &'static str;
  pub fn from_name(n: &str) -> Option<GameMode>; pub fn abilities(self) -> Abilities; } // 9.10 table
pub struct Abilities { pub may_fly: bool, pub flying: bool, pub instabuild: bool, pub invulnerable: bool,
  pub may_build: bool, pub infinite_materials: bool }
pub struct FoodData { pub level: i32, pub saturation: f32, pub exhaustion: f32, pub timer: u32 } // 9.3.1
impl FoodData { pub fn new() -> FoodData; pub fn add_exhaustion(&mut self, amount: f32); // 20, 5.0, 0; cap 40
  pub fn eat(&mut self, nutrition: u8, modifier: f32); pub fn can_sprint(&self) -> bool; // level > 6
  pub fn tick(&mut self, health: f32, max: f32, d: Difficulty, regen: bool) -> FoodPulse; } // 9.2, 9.3
pub struct FoodPulse { pub heal: f32, pub starve: f32 }
pub struct Experience { pub level: u32, pub progress: f32, pub total: u32 } // 9.7.1
impl Experience { pub fn needed(level: u32) -> u32; pub fn add_points(&mut self, p: u32);
  pub fn add_levels(&mut self, n: i32); pub fn set_points(&mut self, p: u32) -> Result<(), ExperienceError>;
  pub fn death_drop(&self) -> u32; }                                  // min(7 L, 100), 9.7.4
pub enum ExperienceError { PointsExceedLevel { max: u32 } }           // set_points above needed(level), 9.7.5
pub enum SleepState { Awake, Asleep { bed: BlockPos, ticks: u32 }, Waking { ticks: u32 } }
pub enum SleepRefusal { NotPossibleNow, TooFarAway, Obstructed, Occupied, NotSafe }
impl SleepRefusal { pub fn message(self) -> &'static str; }           // 9.8.2 texts; Display, Error
pub struct RespawnPoint { pub pos: BlockPos, pub angle: f32 }
pub struct RespawnOutcome { pub feet: Vec3, pub used_bed: bool, pub bed_missing: bool }
pub struct ActiveEffects { .. }
impl ActiveEffects { pub fn new() -> ActiveEffects; pub fn add(&mut self, e: EffectInstance) -> bool; // 10.9.1
  pub fn get(&self, e: StatusEffect) -> Option<&EffectInstance>; pub fn remove(&mut self, e: StatusEffect) -> bool;
  pub fn clear(&mut self); pub fn tick(&mut self, undead: bool) -> EffectPulse;
  pub fn resistance_factor(&self) -> f32; pub fn all(&self) -> Vec<&EffectInstance>; } // (25 - 5 L) / 25
pub struct EffectInstance { pub effect: StatusEffect, pub amplifier: u8, pub duration: Option<u32>, // None: infinite
  pub ambient: bool, pub show_particles: bool, pub show_icon: bool, pub hidden: Option<Box<EffectInstance>>,
  pub elapsed: u32 }
pub struct EffectPulse { pub heal: f32, pub magic_damage: f32, pub exhaustion: f32 }
pub struct DamageWindow { pub invul_ticks: i32, pub last_hurt: f32, pub hurt_flash: i32 } // 10.2.2
impl DamageWindow { pub fn admit(&mut self, amount: f32, bypass: bool) -> Option<f32>; pub fn tick(&mut self); }
pub struct HurtOutcome { pub dealt: f32, pub blocked: bool, pub killed: bool }
pub struct MeleeHit { pub source: DamageSource, pub damage: f32, pub knockback: f32, pub critical: bool,
  pub sprint_hit: bool, pub disables_shield: bool, pub strength: f32 } // 10.3.2
pub struct MiningState { pub pos: BlockPos, pub face: Direction, pub progress: f32, pub ticks: u32 }
impl MiningState { pub fn crack_stage(&self) -> u8; }                 // 0..9
pub struct ItemUseState { pub hand: Hand, pub item: ItemId, pub ticks: u32, pub kind: ItemUse }
pub struct EntityTarget { pub id: EntityId, pub point: Vec3, pub distance: f64, pub aabb: Aabb, pub living: bool }
pub enum Perspective { FirstPerson, ThirdPersonBack, ThirdPersonFront } // 12.12
impl Perspective { pub fn next(self) -> Perspective; }
```

Mobs reuse `Body`, `ActiveEffects`, and `DamageWindow` (Spec 5.3.1 and 10.2 apply to every
creature). `interaction.rs` holds the block use rules of Spec 9.16 and 6.2.5: strip, till, path,
buckets, flint and steel (on TNT it removes the block and emits `TntIgnited`; with `tnt_explodes`
off it posts the disabled message instead, 5.6.4), bone meal (through `World::apply_bone_meal`),
spawn eggs (`SpawnEggUsed`, the egg split off the hand at use, R67), beds, containers, crafting
table. Breaking a `HAS_BLOCK_ENTITY` state, `Player::tick` takes the entry with
`ctx.block_entities.remove(pos)` and adds its contents to `BlockBroken.drops`, so a chest broken
and replaced in one tick finds its position free (R48).

### 3.7 haiku_mobs (crates/mobs/src)

```rust
pub struct EntityStore { .. }                                         // BTreeMap<EntityId, Entity>
impl EntityStore { pub fn new(content: &'static Content) -> EntityStore;
  pub fn spawn(&mut self, kind: EntityKind, body: Body, why: SpawnReason) -> EntityId; // ids from 1
  pub fn summon(&mut self, mob: MobKind, feet: Vec3, why: SpawnReason, w: &World, rng: &mut Rng)
    -> Result<EntityId, SummonError>;          // Command, SpawnEgg: no light or biome check [L3462]
  pub fn shoot_arrow(&mut self, pos: Vec3, velocity: Vec3, critical: bool, owner: Option<EntityId>) -> EntityId;
  pub fn throw_item(&mut self, stack: ItemStack, pos: Vec3, velocity: Vec3, thrower: Option<EntityId>) -> EntityId;
  pub fn prime_tnt(&mut self, pos: BlockPos, chained: bool, rng: &mut Rng) -> EntityId;
    // 5.6.4: fuse 80, chained 10..=29; the caller (World or Player) already removed the block
  pub fn get(&self, id: EntityId) -> Option<&Entity>; pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity>;
  pub fn remove(&mut self, id: EntityId) -> Option<Entity>; pub fn ids(&self) -> Vec<EntityId>;
  pub fn len(&self) -> usize; pub fn is_empty(&self) -> bool; pub fn count(&self, category: SpawnCategory) -> u32;
  pub fn tick(&mut self, ctx: &mut MobTickContext<'_>) -> Vec<EntityEvent>; // entities in ctx.ticking
    // chunks only ([L5969], R57), id order, then 8.2.9
  pub fn take_dirty_chunks(&mut self) -> Vec<ChunkPos>;                // R70: chunks whose saved entities changed
  pub fn raycast(&self, from: Vec3, to: Vec3) -> Option<EntityTarget>; // hittable entities only
  pub fn boxes_in(&self, area: Aabb) -> Vec<Aabb>; pub fn monsters_near(&self, area: Aabb) -> bool; // 9.8.2
  pub fn hurt(&mut self, id: EntityId, src: &DamageSource, amount: f32, ctx: &mut MobTickContext<'_>) -> Option<HurtOutcome>;
  pub fn melee(&mut self, id: EntityId, hit: &MeleeHit, ctx: &mut MobTickContext<'_>) -> Option<HurtOutcome>;
  pub fn use_on(&mut self, id: EntityId, hand: Hand, ctx: &mut MobTickContext<'_>) -> bool; // shear, milk, ignite
  pub fn explode_entities(&mut self, plan: &ExplosionPlan, ctx: &mut MobTickContext<'_>); // 5.6.2 step 3
  pub fn on_falling_block(&mut self, pos: BlockPos, state: BlockStateId, ctx: &mut MobTickContext<'_>); // 5.4.2, R69
  pub fn on_lightning_candidate(&mut self, pos: BlockPos, ctx: &mut MobTickContext<'_>); // 1.5.6, R28, R69
  pub fn drop_stacks(&mut self, pos: Vec3, stacks: Vec<ItemStack>, rng: &mut Rng); // 8.10.1
  pub fn drop_xp(&mut self, pos: Vec3, points: u32);                  // orb split, 8.10.2
  pub fn encode_chunk(&self, pos: ChunkPos) -> Vec<u8>; pub fn take_chunk(&mut self, pos: ChunkPos) -> Vec<u8>;
  pub fn load_chunk(&mut self, blob: &[u8], ctx: &mut DecodeContext) -> Result<(), CodecError>; }
pub struct MobTickContext<'a> { pub world: &'a mut World, pub player: &'a mut Player,
  pub ticking: &'a [ChunkPos], pub rng: &'a mut Rng }
pub struct Entity { pub id: EntityId, pub body: Body, pub kind: EntityKind, pub age: u32 }
pub enum EntityKind { Mob(Mob), Item(ItemEntity), ExperienceOrb(ExperienceOrb), PrimedTnt(PrimedTnt),
  FallingBlock(FallingBlock), Arrow(Arrow), LightningBolt(LightningBolt) }
pub struct Mob { pub kind: MobKind, pub health: f32, pub effects: ActiveEffects, pub damage_window: DamageWindow,
  pub brain: MobBrain, pub persistent: bool, pub idle_ticks: u32, pub wool: Option<DyeColor>,
  pub sheared: bool, pub swell: i32, pub charged: bool, pub attack_cooldown: i32, pub egg_timer: i32,
  pub last_player_hit: i32, pub death_ticks: u32,                     // credit window 100 ticks
  pub leader: bool, .. }               // zombie leader, 5 percent at creation, R41; `..`: AI state (paths, timers)
pub enum MobBrain { Idle { cooldown: u32 }, Wander { goal: Vec3, ticks: u32 }, Panic { ticks: u32 },
  Hunt { target: EntityId }, Retreat { from: Vec3, ticks: u32 } }
pub struct ItemEntity { pub stack: ItemStack, pub pickup_delay: i32, pub health: f32, pub no_expire: bool,
  pub thrower: Option<EntityId> }                                     // 8.10.1
pub struct ExperienceOrb { pub value: u32, pub health: f32 }
pub struct PrimedTnt { pub fuse: i32, pub power: f32 }                // 80, 4.0
pub struct FallingBlock { pub state: BlockStateId, pub time: u32, pub hurts_entities: bool }
pub struct Arrow { pub owner: Option<EntityId>, pub owner_is_player: bool, pub critical: bool,
  pub stuck: Option<BlockPos>, pub stuck_ticks: u32, pub pickup: bool, pub burning: bool }
pub struct LightningBolt { pub life: i32, pub struck: bool }
pub struct NaturalSpawner { .. }
impl NaturalSpawner { pub fn new() -> NaturalSpawner;
  pub fn tick(&mut self, s: &mut EntityStore, w: &World, p: &Player, spawnable: &[ChunkPos], rng: &mut Rng) -> u32;
    // each category cap is cap() x spawnable.len() / 289 (integer division), every tick [L3323], R49
  pub fn populate_chunk(&mut self, s: &mut EntityStore, w: &World, pos: ChunkPos, rng: &mut Rng) -> u32; } // 8.2.7
pub enum SpawnReason { Natural, ChunkGeneration, Command, SpawnEgg, Reinforcement } // R64
pub enum EntityEvent { Exploded(Explosion), Message(String) }        // routes: section 5 steps 11, 12
pub enum SummonError { Obstructed, ChunkNotLoaded, OutOfWorld }
```

Entity blobs hold every entity whose feet lie in the chunk, except lightning (never saved, Spec
8.10.7). Ids are not saved; loading assigns fresh ones and arrow owners become player or none (R31).
Internal: `KillContext` (`pub(crate)`, kill_context.rs; `by_player`, `on_fire` for the 8.6.1 loot
conditions, R64).

### 3.8 haiku_save (crates/save/src)

```rust
pub struct SaveLayout { pub saves_root: PathBuf, pub backups_root: PathBuf }
impl SaveLayout { pub fn new(saves_root: PathBuf, backups_root: PathBuf) -> SaveLayout;
  pub fn world_dir(&self, folder: &str) -> PathBuf; pub fn unique_folder(&self, world_name: &str) -> String; // 1.10.1
  pub fn list_worlds(&self) -> Result<Vec<Result<WorldSummary, SaveError>>, SaveError>;
    // one entry per world folder; an unreadable world (no valid level.dat or level.dat_old) is an
    // Err entry naming its path, never a failed list; Err only when saves_root cannot be read (R50)
  pub fn delete_world(&self, folder: &str) -> Result<(), SaveError>;
  pub fn backup_world(&self, folder: &str) -> Result<PathBuf, SaveError>; }
pub struct WorldSave { .. }                                           // holds the session lock
impl WorldSave {
  pub fn create(l: &SaveLayout, folder: &str, level: &LevelData, c: &'static Content) -> Result<WorldSave, SaveError>;
  pub fn open(l: &SaveLayout, folder: &str, c: &'static Content) -> Result<(WorldSave, LevelData, VersionCheck), SaveError>;
  pub fn dir(&self) -> &Path; pub fn save_level(&mut self, level: &LevelData) -> Result<(), SaveError>;
  pub fn save_player(&mut self, p: &Player) -> Result<(), SaveError>;
  pub fn load_player(&mut self) -> Result<Option<(Player, Vec<String>)>, SaveError>; // unknown names
  pub fn save_chunks(&mut self, records: Vec<ChunkRecord>) -> Result<(), SaveError>; // also writes every queued record
  pub fn queue_unloaded(&mut self, records: Vec<ChunkRecord>);        // unload queue, 11.5.2 [L5266], R47
  pub fn queued_len(&self) -> usize;
  pub fn write_queued(&mut self, max: usize) -> Result<(), SaveError>; // up to max queued records, oldest first
  pub fn load_chunk(&mut self, pos: ChunkPos, game_time: u64) -> Result<ChunkLoad, SaveError>;
    // a position with a queued record is decoded from that record, which leaves the queue, and
    // comes back with chunk.dirty set; it is never read from disk (R47)
  pub fn take_notices(&mut self) -> Vec<String>;                      // fallbacks to *_old, section 7
  pub fn close(self) -> Result<(), SaveError>; }                      // writes any record still queued
pub enum ChunkLoad { Missing, Loaded(Box<LoadedChunk>), Quarantined { kept: PathBuf, reason: String } } // section 7, R68
pub struct LevelData { pub world_name: String, pub seed: i64, pub game_time: u64, pub clock: Clock,
  pub weather: Weather, pub spawn: BlockPos, pub spawn_angle: f32, pub default_game_mode: GameMode,
  pub difficulty: Difficulty, pub difficulty_locked: bool, pub commands_allowed: bool, pub rules: GameRules,
  pub last_played_ms: u64, pub version_history: Vec<VersionEntry> } // impl Codec, 11.5.1
pub struct VersionEntry { pub name: String, pub id: String, pub series: String, pub stable: bool, pub data_version: u32 }
pub enum VersionCheck { Current, Older { data_version: u32 }, Newer { data_version: u32 },
  Incompatible { series: String } }          // 11.1; open never returns Incompatible (it errs), WorldSummary may
pub struct WorldSummary { pub folder: String, pub name: String, pub last_played_ms: u64, pub game_mode: GameMode,
  pub commands_allowed: bool, pub version: VersionCheck, pub locked: bool } // 12.2.3
pub struct ChunkRecord { pub pos: ChunkPos, .. }                      // already encoded bytes
impl ChunkRecord { pub fn capture(chunk: &Chunk, block_entities: &[(BlockPos, &BlockEntity)], ticks: &[ScheduledTick],
  game_time: u64, entity_blob: Vec<u8>, c: &Content) -> ChunkRecord; }
pub struct LoadedChunk { pub chunk: Chunk, pub block_entities: Vec<(BlockPos, BlockEntity)>,
  pub ticks: Vec<ScheduledTick>, pub entity_blob: Vec<u8>, pub unknown: Vec<String> } // 11.9; due absolute
pub struct RegionPos { pub x: i32, pub z: i32 }
impl RegionPos { pub fn of(c: ChunkPos) -> RegionPos; pub fn file_name(self) -> String; } // r.X.Z.hcr
pub struct FileHeader { pub magic: [u8; 4], pub data_version: u32 }
pub enum SaveError { Io { path: PathBuf, source: std::io::Error }, Codec { path: PathBuf, source: CodecError },
  WorldLocked(PathBuf), AlreadyExists(PathBuf), NotFound(PathBuf), Incompatible { path: PathBuf, series: String },
  Corrupt { path: PathBuf, reason: String } }
```

Error channels: a wrong magic, a failed checksum, or a `data_version` of 0 in any file is
`SaveError::Corrupt` (never `Codec`); a header `data_version` above 5023 is accepted (the level
reports `Newer`, and Load Anyway decodes with the current codec) and one below 5023 means `Older`
(R54). `Codec` is a payload that passed its checksum but does not decode. In a region file a bad
payload (checksum or decode) is `ChunkLoad::Quarantined` and a bad header or index is handled as
section 7 says, so neither reaches a running session as an error. `open` returns
`Err(Incompatible)` for another series, so its `VersionCheck` is `Current`, `Older`, or `Newer`;
`Newer` is not an error (section 7). `LevelData` decode restores weather through `Weather`'s codec
at full intensity [L242].

Internal: `RegionFile` (section 7), `SessionLock` (R1), and `atomic_write.rs` with
`pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), SaveError>`.

### 3.9 haiku_render (crates/render/src)

```rust
pub struct Renderer { .. }
impl Renderer { pub fn new(c: &'static Content, s: RenderSettings, width: u32, height: u32) -> Renderer;
  pub fn resize(&mut self, width: u32, height: u32); pub fn set_settings(&mut self, s: RenderSettings);
  pub fn draw_world(&mut self, scene: &Scene<'_>);                    // section 8 order
  pub fn clear_gui_background(&mut self, rgb: Rgb);                   // out-of-world screens
  pub fn draw_hud(&mut self, scene: &Scene<'_>, hud: &HudState, gui_scale: u32); // 12.5
  pub fn gui(&mut self, gui_scale: u32) -> GuiPainter<'_>; pub fn framebuffer(&self) -> &Framebuffer;
  pub fn present(&self, out: &mut [u32], width: u32, height: u32);    // nearest-neighbour upscale
  pub fn forget_chunk(&mut self, pos: ChunkPos); pub fn stats(&self) -> RenderStats; }
pub struct RenderSettings { pub fov_degrees: f32, pub render_distance: u32, pub view_bobbing: bool,
  pub fov_effects: f32, pub damage_tilt: f32, pub smooth_lighting: bool, pub fancy_clouds: bool,
  pub gamma: f32, pub render_scale: u32,                              // 12.9.3, 12.12; same-named Settings fields
  pub chunk_fade_seconds: f32 }                // 0.75 [L5973]; the --screenshot mode passes 0 (instant)
pub struct RenderStats { pub sections_drawn: u32, pub sections_meshing: u32, pub triangles: u32,
  pub entities_drawn: u32, pub frame_ms: f32 }
pub struct Scene<'a> { pub world: &'a World, pub player: &'a Player, pub entities: &'a EntityStore,
  pub partial_tick: f32, pub target: Option<BlockHit>, pub show_hitboxes: bool, pub show_chunk_borders: bool,
  pub hide_hand: bool, pub seconds: f64 }    // hide_hand: Game::hand_hidden; seconds: monotonic, for fades
pub struct Camera { pub eye: Vec3, pub yaw: f32, pub pitch: f32, pub roll: f32, pub fov_y_degrees: f32,
  pub near: f32, pub far: f32 }        // near 0.05, 12.12; fov_y_degrees = fov_degrees after FOV effects
impl Camera { pub fn of(scene: &Scene<'_>, s: &RenderSettings) -> Camera; }
pub struct Framebuffer { pub width: u32, pub height: u32, pub color: Vec<u32>, pub depth: Vec<f32> } // 0x00RRGGBB, 1/z
impl Framebuffer { pub fn new(width: u32, height: u32) -> Framebuffer; pub fn clear(&mut self, rgb: Rgb);
  pub fn rgb8(&self) -> Vec<u8>; }
pub struct HudState { pub chat: Vec<ChatLineView>, pub held_name: Option<(String, f32)>,
  pub debug_left: Vec<String>, pub debug_right: Vec<String>, pub hidden: bool } // hidden: F1
pub struct ChatLineView { pub text: String, pub alpha: f32, pub system: bool }
pub struct GuiPainter<'a> { .. }  // canvas units (12.1.1); widgets take r = (x, y, w, h) first
impl<'a> GuiPainter<'a> { pub fn canvas(&self) -> (i32, i32);        // text width: haiku_core::text_width
  pub fn fill(&mut self, r: (i32, i32, i32, i32), argb: u32); pub fn panel(&mut self, r: (i32, i32, i32, i32));
  pub fn text(&mut self, x: i32, y: i32, text: &str, color: Rgb, shadow: bool, scale: u32);
  pub fn button(&mut self, r: (i32, i32, i32, i32), label: &str, hovered: bool, enabled: bool);
  pub fn slider(&mut self, r: (i32, i32, i32, i32), label: &str, fraction: f32, hovered: bool);
  pub fn text_field(&mut self, r: (i32, i32, i32, i32), text: &str, hint: &str, focused: bool, cursor: usize);
  pub fn list_row(&mut self, r: (i32, i32, i32, i32), lines: &[String], selected: bool);
  pub fn slot(&mut self, x: i32, y: i32, stack: Option<&ItemStack>, hovered: bool);
  pub fn item(&mut self, x: i32, y: i32, stack: &ItemStack);
  pub fn furnace_arrow(&mut self, x: i32, y: i32, fraction: f32); pub fn furnace_flame(&mut self, x: i32, y: i32, fraction: f32);
  pub fn tooltip(&mut self, x: i32, y: i32, lines: &[(String, Rgb)]);
  pub fn player_preview(&mut self, r: (i32, i32, i32, i32), p: &Player, look_x: f32, look_y: f32);
  pub fn panorama(&mut self, seconds: f32); pub fn dim(&mut self); }
pub enum ScreenshotError { Io { path: PathBuf, source: std::io::Error }, Encode(String) }
pub fn write_png(fb: &Framebuffer, path: &Path) -> Result<(), ScreenshotError>; // screenshot.rs
```

Internal: `Rasterizer`, `Vertex`, `SectionMesh`, `SectionSnapshot`, `MeshBuilder`, `MeshWorkers`,
`TextureAtlas`, `TextureId`, `LightMap`, `SkyRenderer`, `Fog`, `EntityModel`, `BitmapFont`, and
`hud.rs`.

### 3.10 haiku_game (crates/game/src)

```rust
pub struct GameConfig { pub game_dir: PathBuf, pub saves_dir: PathBuf, pub backups_dir: PathBuf,
  pub gen_threads: usize }                    // window mode: game_dir/saves, game_dir/backups (section 7)
pub struct Game { pub settings: Settings, .. }                        // screens, chat, bindings, session
impl Game { pub fn new(config: GameConfig, content: &'static Content) -> Result<Game, GameError>;
  pub fn handle_input(&mut self, event: InputEvent) -> Result<(), GameError>; // see the error note below
  pub fn frame(&mut self, now: Instant) -> Result<u32, GameError>;   // ticks run, <= 10; never ticks without a session
  pub fn tick(&mut self) -> Result<(), GameError>;                    // one tick: headless, tests; # Errors:
    // NoSession when no world is open; a paused session returns Ok without ticking (R71)
  pub fn partial_tick(&self, now: Instant) -> f32;
  pub fn ui_frame(&self, canvas_w: i32, canvas_h: i32) -> UiFrame;
  pub fn gui_scale(&self, framebuffer_w: u32, framebuffer_h: u32) -> u32; // 12.1.1
  pub fn session(&self) -> Option<&Session>; pub fn session_mut(&mut self) -> Option<&mut Session>;
  pub fn chat_lines(&self) -> Vec<(String, f32, bool)>;               // text, alpha, system
  pub fn system_message(&mut self, text: String);                     // e.g. "Saved screenshot as ..."
  pub fn held_item_name(&self) -> Option<(String, f32)>;              // 12.5.2
  pub fn debug_lines(&self, fps: f32) -> (Vec<String>, Vec<String>); // 12.11.1
  pub fn hud_hidden(&self) -> bool; pub fn hand_hidden(&self) -> bool; pub fn hitboxes_shown(&self) -> bool;
  pub fn chunk_borders_shown(&self) -> bool;
  pub fn create_world(&mut self, o: CreateWorldOptions) -> Result<(), GameError>;
  pub fn open_world(&mut self, folder: &str) -> Result<(), GameError>;
  pub fn save_and_quit(&mut self) -> Result<(), GameError>;
  pub fn run_command(&mut self, line: &str) -> Result<CommandOutput, CommandError>;
  pub fn take_screenshot_request(&mut self) -> bool;                  // F2
  pub fn drain_unloaded(&mut self) -> Vec<ChunkPos>;                  // for Renderer::forget_chunk
  pub fn mouse_grabbed(&self) -> bool; pub fn wants_quit(&self) -> bool;
  pub fn shutdown(&mut self) -> Result<(), GameError>; }              // saves, 11.5.3
pub const SIMULATION_DISTANCE: i32 = 12;     // session.rs; chunks, [L5969] default; capped at render distance
pub const MOB_SPAWN_CHUNK_RADIUS: i32 = 8;   // session.rs; Chebyshev; mob spawning only, not spawn chunks (R38);
                                             // caps scale by spawnable / 289 (17 by 17) [L3323], R49
pub struct Session { pub world: World, pub player: Player, pub entities: EntityStore,
  pub block_entities: BlockEntities, pub spawner: NaturalSpawner, pub generator: Arc<Generator>,
  pub save: WorldSave, pub level: LevelData, pub rng: Rng, pub paused: bool, pub autosave_in: u32,
  pub target: Option<BlockHit>, .. }                                  // chunk loader, stats, chat queue
impl Session { pub fn create(save: WorldSave, level: LevelData, c: &'static Content, threads: usize)
    -> Result<Session, GameError>;           // loads the player; unknown names and save notices go to chat
  pub fn tick(&mut self, input: &PlayerInput) -> Result<Vec<String>, GameError>; // section 5; chat lines out
  pub fn save_all(&mut self) -> Result<(), GameError>; pub fn respawn(&mut self); }
pub struct CreateWorldOptions { pub name: String, pub seed_text: String, pub game_mode: GameMode,
  pub difficulty: Difficulty, pub commands_allowed: bool,             // 12.2.4
  pub folder: Option<String> }          // None: unique folder from the name (1.10.1); Some: exactly this one,
                                        // which must be absent or empty (headless)
pub struct UiFrame { pub prims: Vec<UiPrim> }
pub enum UiPrim { Fill { rect: UiRect, argb: u32 }, Panel { rect: UiRect }, Dim, Panorama { seconds: f32 },
  Label { x: i32, y: i32, text: String, color: Rgb, shadow: bool, scale: u32 },
  Button { rect: UiRect, label: String, hovered: bool, enabled: bool },
  Slider { rect: UiRect, label: String, fraction: f32, hovered: bool },
  TextField { rect: UiRect, text: String, hint: String, focused: bool, cursor: usize },
  ListRow { rect: UiRect, lines: Vec<String>, selected: bool },
  Slot { x: i32, y: i32, stack: Option<ItemStack>, hovered: bool }, Item { x: i32, y: i32, stack: ItemStack },
  FurnaceArrow { x: i32, y: i32, fraction: f32 }, FurnaceFlame { x: i32, y: i32, fraction: f32 },
  Tooltip { x: i32, y: i32, lines: Vec<(String, Rgb)> }, PlayerPreview { rect: UiRect, look_x: f32, look_y: f32 } }
pub struct UiRect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
impl UiRect { pub fn contains(&self, x: i32, y: i32) -> bool; }
pub enum InputEvent { KeyDown { key: Key, repeat: bool }, KeyUp(Key), Text(char), MouseMove { dx: f64, dy: f64 },
  Cursor { x: f64, y: f64 }, Wheel(f32), FocusLost, Resized { width: u32, height: u32 }, CloseRequested }
  // Cursor x, y are canvas units (haiku_craft divides window pixels by render_scale, then gui_scale);
  // MouseMove dx, dy are raw mouse counts; Resized carries the framebuffer size
pub enum Key { A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z, Digit0, Digit1,
  Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10,
  F11, F12, Escape, Enter, Tab, Space, Backspace, Delete, Left, Right, Up, Down, Home, End, PageUp,
  PageDown, LeftShift, RightShift, LeftControl, RightControl, LeftAlt, RightAlt, Slash, Minus, Equal,
  Comma, Period, Semicolon, Quote, LeftBracket, RightBracket, Backslash, Backquote, MouseLeft,
  MouseRight, MouseMiddle }
impl Key { pub fn name(self) -> &'static str; pub fn from_name(n: &str) -> Option<Key>; }
pub struct Settings { pub fov_degrees: f32, pub render_distance: u32, pub gui_scale: u32, pub sensitivity: f32,
  pub invert_x: bool, pub invert_y: bool, pub view_bobbing: bool, pub fov_effects: f32, pub damage_tilt: f32,
  pub reduced_debug_info: bool, pub pause_on_lost_focus: bool,        // 12.9; gui_scale 0 = Auto; R20
  pub advanced_tooltips: bool,                                        // 12.9.8, F3+H; R63, R65
  pub gamma: f32, pub smooth_lighting: bool, pub fancy_clouds: bool, pub render_scale: u32 } // options.txt only
impl Settings { pub fn defaults() -> Settings;
  pub fn load(path: &Path, b: &mut KeyBindings) -> Result<Settings, GameError>; // missing file: defaults;
                                                  // malformed line: GameError::Settings
  pub fn save(&self, path: &Path, b: &KeyBindings) -> Result<(), GameError>;
  pub fn look_factor(&self) -> f32; }                                 // (0.6 s + 0.2)^3 * 8
pub struct KeyBindings { .. }                                         // defaults of 12.10.1
pub struct CommandOutput { pub lines: Vec<String> }
pub enum CommandError { Empty, Unknown(String), PermissionDenied { needed: PermissionLevel },
  Syntax { usage: &'static str }, UnknownItem(String), UnknownMob(String), UnknownRule(String),
  Rule(GameRuleError), OutOfRange { what: &'static str, value: i64 }, NoWorld, Failed(String) }
pub enum PermissionLevel { All, Moderator, GameMaster, Admin, Owner } // 0..4, 11.4.1
pub enum GameError { Io { path: PathBuf, source: std::io::Error }, Save(SaveError),
  Settings { line: usize, reason: String }, NoSession, InvalidOptions(String) }
```

Used only inside haiku_game (public types, shapes are the implementer's): `Screen` (Title,
SelectWorld, CreateWorld, EditWorld, ConfirmDelete, Loading, Pause, WorldOptions, Options, Controls,
Death, Chat, Container, ConfirmQuit, NewerWorld with Back Up and Load, Load Anyway, and Cancel;
state inline), `ChunkLoader` (`request`, `poll`, `shutdown`), `TickStats`, `Chat` and `ChatLine`
(100 lines, Spec 12.7.2; the Chat screen shows the command suggestions popup of [L5658]: valid
continuations, Tab cycles and accepts, Up and Down move the highlight, one colour per argument
kind), `Action` and the `KeyBindings` table (Spec 12.10.1: W A S D, Space, Left Shift, Left
Control, mouse buttons, E, F, Q, 1 to 9, T, /, F1, F2, F3, F5; the 12.10.2 combinations bound in
v1 are F3 with B, C (as in R44), D, G, H, N, P, Q, plus F4 and F6 with their SHOULD rows 12.5.12
and 12.11.2; A, I, L, S, T, V, X, 1 to 4, and Esc are absent, R65), and `Command` with `TimeQuery`, `KillTarget`, `XpOp`, `XpUnit`, `CoordArg` (the
v1 commands of Spec 9.13.2 at level 2, plus `seed` of 9.13.1 at level 0 [L350], [L4293]), plus
`screen_layout.rs` and `debug_overlay.rs`. Layout measures text with `haiku_core::text_width`.

Errors: `handle_input`, `frame`, and `tick` turn the errors a screen can show into an on-screen or
chat message, and the game keeps running: `WorldLocked`, `Incompatible`, `NotFound`,
`AlreadyExists`, and a `Corrupt` or `Codec` error from `WorldSave::open` or `Session::create` (a
level or player file with no valid `_old` copy; the player case reads "invalid player data",
[L5291]), each shown on Select World (R50). A quarantined chunk is `Ok(ChunkLoad::Quarantined)`,
not an error (section 5 step 2). Any other `GameError` (I/O, anything corrupt while a session
runs) is returned, and haiku_craft prints it and exits with status 1 (C6).

### 3.11 haiku_craft (crates/app/src)

No library surface. `Cli` and `CliMode` (`Window`, `Headless`, `Screenshot`, `GenBench`; section 9),
`App` (implements `winit::application::ApplicationHandler`; owns `Game`, `Renderer`, the softbuffer
`Surface`, the FPS counter), `AppError`, and the files `key_map.rs` (winit physical key to `Key`),
`ui_bridge.rs` (each `UiPrim` becomes one `GuiPainter` call; a `UiRect` becomes the tuple
`(x, y, w, h)`), `hud_bridge.rs` (game accessors to `HudState`), `headless.rs`. Units: the
framebuffer is the window size divided by `Settings.render_scale`; `Game::gui_scale` takes the
framebuffer size; the canvas is framebuffer / gui_scale; `Cursor` events are sent in canvas units.
A frame: forward events to `Game::handle_input`, run `Game::frame`, call `Renderer::forget_chunk`
for each `Game::drain_unloaded` position, build `RenderSettings` from `Settings` (plus
`chunk_fade_seconds`), then `draw_world` and `draw_hud` in a world (or `clear_gui_background`),
then `ui_bridge`, then `present` into the softbuffer buffer. After `take_screenshot_request` it
writes the PNG and reports through `Game::system_message`. The winit 0.30 `ApplicationHandler`
callbacks return `()`, so `App` stores the first `GameError` (as an `AppError`), prints it, calls
`event_loop.exit()`, and does not call `Game::shutdown`; `main` then returns `ExitCode::from(1)`.
A clean exit calls `shutdown` and returns `ExitCode::SUCCESS` (R72).

### 3.12 SHOULD extension points

One row per owned SHOULD row of coverage.md (11.5.4 has no owner, R60). The Owner column lists
every crate the row touches, and the matching coverage row repeats those crates with the latest of
their waves (R51). Each crate's implementer adds that crate's members, exactly as listed (each new
type in its own file, named as C4 says), after that crate's MUST gates pass, without first
changing this document; the row is done when every listed crate has added its part and passed its
gates. The closed enums of sections 3.2 to 3.10 are opened only here. Anything else a SHOULD item
needs is a contract change made here first. Members whose consumer is a later SHOULD row are added
with that row.

| SHOULD row | Owner | Members it adds |
|---|---|---|
| 1.9 world border, simple clamp | haiku_content, haiku_world, haiku_player, haiku_save, haiku_game | content: `DamageType::OutsideBorder` (S10). world: `WorldBorder { center_x: f64, center_z: f64, size: f64 }` (world_border.rs), `World.border: WorldBorder`, `World::collisions` adds the border wall. player: `Player::tick` deals `OutsideBorder` damage. save: `LevelData.border`. game: `Session` copies the border between `LevelData` and `World` like the other level fields (3.3 authority note) |
| 2.9.2 carvers; 2.10.5 lakes, springs, disks, boulders; 2.11 underground features | haiku_gen | `FeatureStep::{Carving, Lakes, LocalModifications, UndergroundDecoration, FluidSprings}` in 2.12 order; internal `Carver`, `LakeFeature`, `DiskFeature`, `SpringFeature` |
| 4.4.5 doors, trapdoors, buttons, pressure plates; 4.4.10 anvil | haiku_content, haiku_world, haiku_player, haiku_mobs, haiku_render | content: `BlockKind::{Door(WoodType), IronDoor, Trapdoor(WoodType), IronTrapdoor, Button(WoodType), StoneButton, PressurePlate(WoodType), StonePressurePlate, Anvil, ChippedAnvil, DamagedAnvil}`; `PropertyKey::{Hinge, Powered}`; `DoorHinge { Left, Right }`; `BlockModel::{Door, Trapdoor, Button, PressurePlate, Anvil}`; `DamageType::FallingAnvil`. world: door halves, button timing, and the other state behaviour. player: use toggles in `interaction.rs`. mobs: falling anvils deal `FallingAnvil`. render: the new models (internal) |
| 5.3.5 bubble columns; 5.13.1 sponge; 5.13.4 cauldrons, campfires | haiku_content, haiku_world, haiku_player, haiku_mobs, haiku_render | content: `BlockKind::{BubbleColumn, Sponge, WetSponge, Cauldron, WaterCauldron, LavaCauldron, PowderSnowCauldron, Campfire}`; `PropertyKey::{Drag, SignalFire}`; `BlockModel::{Cauldron, Campfire}`; `DamageType::Campfire`. world: column forming, absorbing, filling. player: bubble push on `Body`, campfire damage, cauldron use in `interaction.rs`. mobs: campfire damage to mobs. render: the new models (internal) |
| 6.3.5 spears; 6.3.6 mace | haiku_content, haiku_player, haiku_render | content: `ToolKind::Spear` (per `ToolMaterial`), `ItemKind::Mace`; `DamageType::{Spear, MaceSmash}`. player: the spear and mace attacks. render: their icons (internal) |
| 7.7.1 to 7.7.3 anvil | haiku_items, haiku_player, haiku_game | items: `MenuKind::Anvil`, `Menu::anvil(pos: BlockPos) -> Menu`, `SlotRef::{AnvilLeft, AnvilRight, AnvilResult}`. player: using an anvil opens the menu (`interaction.rs`). game: the anvil screen (internal) |
| 8.3, 8.9.1 slime, squid, rabbit, bat, cave spider; 8.10.4 boats | haiku_content, haiku_player, haiku_mobs, haiku_game, haiku_render | content: `MobKind::{Slime, Squid, Rabbit, Bat, CaveSpider}`; `SpawnCategory::{Ambient, WaterCreature}`; `SpawnRule::{Slime, WaterAnimal, Bat}`; `ItemKind::Boat(WoodType)`, `ItemUse::PlaceBoat`. player: `PlayerEvent::BoatPlaced { pos: Vec3, yaw: f32, wood: WoodType }`; `Player.vehicle: Option<EntityId>`. mobs: `Mob.size: u8`; `EntityKind::Boat(Boat)` (boat.rs). game: the `BoatPlaced` route and vehicle input. render: the new models (internal) |
| 9.13.2 setblock, fill, effect | haiku_game | `Command` members only (internal) |
| 10.3.3 sweep; 10.3.5 mace smash; 10.9.2 other simple effects | haiku_content, haiku_player, haiku_mobs, haiku_game, haiku_render | content: `StatusEffect::{Speed, Slowness, Haste, MiningFatigue, Strength, Weakness, InstantHealth, InstantDamage, JumpBoost, WaterBreathing, NightVision, Invisibility, Blindness, Wither, HealthBoost, Saturation, Glowing, Levitation, Luck, BadLuck, SlowFalling, DolphinsGrace, Darkness}` (S10 table); `DamageType::Wither`. player: `MeleeHit.sweep: bool`, effect behaviour on the player. mobs: `EntityStore::sweep(&mut self, around: EntityId, hit: &MeleeHit, ctx: &mut MobTickContext<'_>)`, effect behaviour on mobs. game: the sweep route after `Attacked` (step 10). render: the effect icons (internal) |
| 11.3 single-player options | haiku_save, haiku_game | game: `CreateWorldOptions` fields for the S11 single-player options. save: the matching `LevelData` fields, one per option that persists |
| 12.4.2 creative inventory; 12.5.12 and 12.11.3 spectator menu, mode switcher | haiku_items, haiku_game | items: `MenuKind::Creative`; `ClickAction::CreativeTake { item: ItemId, whole: bool }`. game: `Screen::{CreativeInventory, GameModeSwitcher, SpectatorMenu}` |
| 12.11.2 Debug Options screen | haiku_game | `Screen::DebugOptions` |
| 12.5.7 titles, action text; 12.5.11 player list; 12.8.1 formatting codes; 12.12 smoothing | haiku_render, haiku_game, haiku_craft | render: `TitleView` (title_view.rs); `HudState.{title: Option<TitleView>, action_text: Option<(String, f32)>, player_list: Option<Vec<String>>}`; `GuiPainter::text` parses formatting codes. game: `Game::title(&self) -> Option<(String, String, f32)>` (title, subtitle, alpha; R59), `Game::action_text(&self) -> Option<(String, f32)>`, `Game::player_list(&self) -> Option<Vec<String>>`; `Settings.smooth_camera: bool`, `Action::SmoothCamera`. craft: `hud_bridge` builds the `TitleView` and fills the new `HudState` fields |
| 13.2 slab, stair models; 13.3 animated water, lava; 13.4.4 outline, glow; 13.5 break, smoke, flame particles; 13.6.2 underwater tint | haiku_world, haiku_render, haiku_craft | world: `ParticleCue::{BlockBreak { pos: BlockPos, state: BlockStateId }, Smoke(Vec3), Flame(Vec3)}` (particle_cue.rs), `World::drain_particle_cues(&mut self) -> Vec<ParticleCue>` (cues since the last call; at most 4,096 kept, oldest dropped first, so a run that never draws stays bounded). render: `Scene.particles: &'a [ParticleCue]`; the rest is internal render code. craft: each frame drains the cues through `Game::session_mut` into `Scene.particles` |

## 4. Data model decisions

- **4.1 Block state encoding.** One global `BlockStateId(u16)`. Each block owns the contiguous range
  `first_state .. first_state + state_count`. `BlockDef.properties` fixes the property order (the
  schema); the local index is mixed radix over it, last property fastest:
  `local = sum((value_i - min_i) * stride_i)`. The default state is `first_state + local(defaults)`,
  computed once from each
  `PropertySpec.default`. Air is block 0 without properties, so state 0 is air and zeroed memory is
  an empty world (glossary [L6374]). The build panics above 65,536 states; v1 needs about 11,400 (80
  per stair over 38 stairs; 324 per wall, up 2 x three-way sides 3^4 x waterlogged 2 [L1600], over
  the 18 v1 walls; R75). Reason: 2 bytes per block keeps a section at 8 KiB, and one `StateInfo`
  lookup answers opacity, emission, shape, fluid, and flags on the light, mesh, and physics hot
  paths. Fence, wall, pane, and stair connections are stored state because they change collision
  (Spec 4.3); fire stores only `Age`, its look is derived when meshing.
- **4.2 Block and item ids.** `BlockId` and `ItemId` are registration indices in code order; they
  are not stable across builds and never reach disk. Code names content through `BlockKind` and
  `ItemKind` (typed, with family parameters such as `Wool(DyeColor::Red)`). Disk and commands use
  snake_case names from display names (S14 A1), and states as
  `oak_stairs[facing=north,half=bottom,...]`. Reason: typos fail at compile time, and later builds
  may add or reorder content freely.
- **4.3 Section and chunk storage.** `Chunk` holds one `Section` per 16 blocks of height (24 in the
  Overworld, index 0 at y -64), the status, a dirty flag, three heightmaps, and 16 biome cells.
  `Section` holds `Option<Box<[BlockStateId; 4096]>>` (None = all air, so empty sky costs nothing),
  counts of non-air and random-ticking states (random ticks skip sections without tickers, Spec
  1.1.3 [L76]), block and sky light as `LightLayer` (`Uniform(v)` until a write differs, then a
  2,048-byte nibble array, low nibble = even index), and a revision counter. The index is `(y<<8)|(z<<4)|x`.
  Heightmaps are `WorldSurface` (top non-air), `MotionBlocking` (top
  motion-blocking or fluid), and `OceanFloor` (motion-blocking, no fluid), 256 `i16` each holding
  top y + 1 or `min_y`. Biome cells are 4 by 4 columns of 4 by 4 blocks; the surface biome applies
  at every depth (no cave biomes, S02a item 20). The revision rises on any block or light change in
  the section or on its border, so the renderer remeshes by comparing numbers.
- **4.4 Coordinates and units.** `BlockPos` uses `i32`; a block fills `[x, x+1)` (Spec 1.1.1).
  `ChunkPos` = floor(block / 16); `SectionPos.y` = block_y >> 4 (absolute, -4..=19). Entities use
  `Vec3` in `f64` blocks, velocities in blocks per tick. The spec fixes no orientation (R12): +X
  east, +Z south, +Y up, North is -Z. Yaw in degrees, 0 faces +Z, 90 faces -X; pitch +90 looks down;
  `from_angles` = `(-sin(yaw) cos(pitch), -sin(pitch), cos(yaw) cos(pitch))`.
- **4.5 Entity ids.** `EntityId(u32)`, handed out from 1 and never reused in a session;
  `EntityId::PLAYER` is 0, so damage credit and arrow owners can name the player. Ids are not saved
  (R31).
- **4.6 Time and chunk lifecycle.** Absolute times are `u64` ticks (`World::game_time`, clock
  totals); countdowns that may go negative are `i32` (air, fire ticks, fuse); durations in data are
  `u32`. Seconds appear only in text ([L23]). A chunk is `Terrain` after shaping (any thread),
  `Decorated` after its own features, and `Full` once all eight neighbours are `Decorated` (then
  lit, populated, ticked, and drawn). Decorating writes only into neighbours that are not yet
  `Full`, so a `Full` chunk never changes without light and remesh updates.
- **4.7 Numeric types.** Simulation positions and velocities are `f64`; health, damage, saturation,
  exhaustion, attributes, and chances `f32`. Rendering is `f32` in camera-relative space (world
  minus eye, taken in `f64`), so precision does not decay far from the origin. Light is `u8` 0..=15;
  colours are `Rgb` and `0x00RRGGBB` in buffers.
- **4.8 Health and hunger (Spec 9.1 to 9.4, 9.7).** Health is `f32` points, 2 per heart, player max
  20.0 ([L3946]); absorption is a separate `f32` lost first. `FoodData.level` is `i32` 0..=20 (new
  20), saturation `f32` 0..=level (new 5.0), exhaustion `f32` 0..=40 ([L3978-L3980]). Air is `i32`
  ticks, max 300, drowning at -20. Experience: level `u32`, progress `f32` 0..1, total `u32` capped
  at `i32::MAX`.
- **4.9 RNG and per-chunk seeding.** `Rng` is xoshiro256** seeded through splitmix64; `mix64` is the
  splitmix finalizer and `hash_block` hashes (seed, salt, x, y, z). Noise fields are seeded from
  `Rng::new(mix64(seed as u64 ^ salt))`. Every per-chunk generation choice draws from
  `Rng::for_chunk(seed, salt, pos)` with one `salt` constant per feature, never from a shared
  stream, so output is independent of order and thread (S03 recommendation, tested). The simulation
  has two streams seeded at load with `Rng::new(mix64(seed as u64 ^ game_time ^ salt))`: salt 1
  for the one owned by `World` (block ticks, weather, explosions) and salt 2 for the one in
  `Session`, lent by `&mut` to player, mobs, and `grow_tree`. Neither is saved (replay determinism
  is a non-goal). Render variants use `hash_block`.
- **4.10 Content, block entities, events.** `Content` is built once behind `LazyLock` and injected
  as `&'static Content`. Block entities live in `BlockEntities` (haiku_items) inside `Session`; a
  state with `HAS_BLOCK_ENTITY` must have an entry. The world emits `BlockEntityLost` only when
  `set_block` (or an explosion, fluid, fire, or gravity path) replaces such a state with a state of
  a different block (`block_of` differs), so the game spills the contents (Spec 4.4.12, inferred);
  property changes (`Lit`, `ChestType`, `Facing`, `Waterlogged`) keep the entry. `break_block`
  never emits it: its caller, `Player::tick`, removes the entry and drops the contents itself
  (R48). Cross-crate effects travel as `WorldEvent`,
  `PlayerEvent`, and `EntityEvent` values that only `Session::tick` routes.

## 5. Tick order

`Session::tick` runs once per game tick, 20 per second (Spec 11.2.2 [L5075]). Nothing runs while the
pause menu is open; opening it saves once ([L5083]). Order:

1. Input: `Game::tick` builds `PlayerInput` from key states and mouse deltas since the last tick
   (Spec 12.10), then calls `Session::tick`, which runs steps 2 to 16 and returns the chat lines or
   the first `GameError`.
2. Chunks: take finished terrain from the loader; decorate chunks with a loaded 3 by 3 neighbourhood
   (Spec 2.12 order inside `decorate`); `finish_chunk` and `populate_chunk` (8.2.7) for new `Full`
   chunks; request missing chunks in render distance, reading a saved one with
   `WorldSave::load_chunk(pos, game_time)` (`Loaded`: insert it with its ticks, block entities,
   and entities; `Quarantined`: chat and log notice, then generate; `Missing`: generate). A
   position whose unload record is still queued is served from that record, never from disk, and
   comes back dirty (R47). Chunks beyond render distance plus 2 are captured with
   `take_scheduled`, `BlockEntities::take_chunk`, and `EntityStore::take_chunk` into a
   `ChunkRecord`, removed with `remove_chunk`, handed to `WorldSave::queue_unloaded`, and reported
   through `Game::drain_unloaded`.
3. Clock: `tick_clock`, which increments `game_time` and advances the clock (Spec 1.4.1 [L178]).
4. Night skip: enough sleepers, enough deeply asleep: `skip_night` and wake all (Spec 1.6.2, 9.8.3
   [L4121]). It runs after the clock, so the tick that skips ends on day time 0, which
   `spec_1_6_2_night_skip_sets_day_time_zero` asserts. With `sleep_percentage` above 100 the night
   never skips, and "No amount of rest can pass this night" is posted once per sleep start [L4123].
5. Weather: `tick_weather` (1.5.3). A rain flip needs no event: [L239] informs clients, and the
   renderer reads `World.weather` (R56).
6. Blocks, in the ticking set (loaded `Full` chunks within Chebyshev simulation distance, which is
   min(`SIMULATION_DISTANCE`, render distance), of the player, [L5969]): due scheduled ticks (fluids
   5.2.2, gravity 5.4.2, fire 5.5.2; due order, then insertion order); then per chunk the lightning
   roll (1.5.6), the ice and snow roll (1.5.5), and random ticks per section (1.1.3, including
   sapling growth, which emits `SaplingGrows`).
7. Spawning: `NaturalSpawner::tick` over the spawnable chunks (loaded `Full` chunks within
   Chebyshev min(`MOB_SPAWN_CHUNK_RADIUS`, simulation distance) of the player, so every spawnable
   chunk also ticks); each category cap is `cap() x spawnable.len() / 289` (integer division),
   recomputed every tick [L3323] (R49); the Creature category only when `game_time % 400 == 0`
   (Spec 8.2.1 [L3323]).
8. Block entities: `Furnace::tick` for the block entities in the step-6 ticking set only
   ([L5969], R57); a lit change sets `Lit` (7.4.1; a property change, so the entry stays, 4.10);
   any change marks the chunk dirty (section 7).
9. Player: `Player::tick` with `EntityStore::raycast` as target. Inside: effects (10.9.1), pose and
   movement (5.3, 9.6), fall damage on landing (9.5), interaction (4.1.1, 9.16, 10.3), food with
   exhaustion drain before regeneration (9.3, S09a), air (9.4), burning and freezing (5.5.4,
   5.13.3), damage window (10.2.2).
10. Player events, in emission order:
    - `Attacked` to `EntityStore::melee`; `UsedOnEntity` to `EntityStore::use_on` (shear, milk,
      ignite a creeper).
    - `ArrowShot` to `shoot_arrow` (owner `EntityId::PLAYER`); `ItemDropped` to `throw_item`
      (thrower the player); `ItemsSpilled` to `drop_stacks`.
    - `BlockBroken`: `drops` (with the contents of any block entity the player removed, R48) to
      `drop_stacks` at the block centre, `xp` to `drop_xp`. `BlockPlaced` needs no route (the
      player created any block entity through its context).
    - `TntIgnited` to `prime_tnt(pos, false, rng)`.
    - `SpawnEggUsed` to `summon(mob, feet, SpawnReason::SpawnEgg, ..)`, which skips light and biome
      checks [L3462]. The egg left the hand at use, so on `Ok` nothing more happens; on `Err` the
      `egg` (if any) goes back through `PlayerInventory::insert`, and any leftover goes to
      `drop_stacks` at the player (R67).
    - `SleepRequested`: `start_sleeping(bed, entities.monsters_near(..), world)`, then post
      "Respawn point set" [L4116]; on `Err`, `refuse_sleep`.
    - `Died`: `drop_stacks(drops)` and `drop_xp(xp)` (both empty under `keep_inventory`); the
      message goes to chat when `death_messages` is on; the Death screen opens unless
      `immediate_respawn` is on, which calls `Session::respawn` at once (9.9).
    - `Message` to chat.
11. Entities: `EntityStore::tick` over the entities in the ticking set (`MobTickContext.ticking`,
    R57), in id order, then despawn (8.2.9). `EntityEvent::Message` goes to chat; `Exploded` goes
    to step 12.
12. Explosions from `Exploded` events (creepers, primed TNT), in spec order: `plan_explosion`
    (rays), `explode_entities` (blocks still present; damage type and attacker from
    `Explosion.source`), `apply_explosion` (Spec 5.6.2 [L2093-L2100]); the outcome's `drops` go to
    `drop_stacks` at each position, and each `primed_tnt` position to `prime_tnt(pos, true, rng)`
    (chain fuse, 5.6.4).
13. World events from `drain_events`: `DropItems` to `drop_stacks`; `BlockFalling` to
    `on_falling_block` and `LightningCandidate` to `on_lightning_candidate` (lightning target per
    Spec 1.5.6 [L261], R69); `TntPrimed` to `prime_tnt(pos, false, rng)`; `BlockEntityLost` to
    `BlockEntities::remove`, its contents to `drop_stacks` (Spec 4.4.12); `SaplingGrows` to
    `generator.grow_tree(&mut world, pos, wood, &mut rng)` (4.4.6; a stale event grows nothing,
    R52).
14. Light: `process_light` within the step budget of section 6.
15. Save: once `save.queued_len()` reaches 200, `write_queued(200)` writes the 200 oldest unload
    records (11.5.2 [L5266], R47). Then `autosave_in -= 1`; at 0 `save_all` (which also writes the
    rest of the queue), then reset to max(100, 300 x 20) = 6,000 ticks (Spec 11.5.3 [L5270]).
16. Stats: tick time into `TickStats` (smoothing 0.8, [L5079]).

The spec fixes the order only where cited; the rest is our decision (R25), pinned by integration
tests.

## 6. Threading and performance

- The simulation is single-threaded: every mutation of `World`, `Player`, `EntityStore`, and
  `BlockEntities` happens on the main thread, inside `Session::tick` or `Game::handle_input` (menu
  clicks, commands, the pause save), never concurrently, and without locks (R58).
- Terrain workers: `ChunkLoader` runs `clamp(cores - 2, 1, 4)` threads that turn a `ChunkPos` from
  an `mpsc` channel into a `Terrain` chunk using the shared `Arc<Generator>`. Decoration, light, and
  spawning stay on the main thread.
- Mesh workers: `MeshWorkers` runs `clamp(cores - 2, 1, 4)` threads on owned `SectionSnapshot`
  copies (18 cubed states and light) and return `SectionMesh` values. No worker ever reads `World`.
- Raster bands: the rasterizer may split the framebuffer into bands drawn by `std::thread::scope`
  threads (render only).
- Frame loop: fixed-step accumulator, at most 10 ticks per frame; the rest of a backlog is dropped
  and counted as behind (Spec 11.2.2 overload at 20 ticks [L5078]).

Budget per frame for 60 FPS (16.7 ms) at render distance 8 and an internal 960 by 540; the floor is
30 FPS at the spec default distance 12 (Spec 12.9.3). Measured by `RenderStats.frame_ms`,
`TickStats`, and `--gen-bench` (target under 8 ms per chunk for terrain plus decoration).

| Work | Budget |
|---|---|
| Tick, amortized (one tick per 3 frames) | 4.0 ms |
| Chunk integration and decoration, per tick | 2.0 ms |
| Light propagation, per tick (step cap) | 1.5 ms |
| Mesh upload and section culling | 1.0 ms |
| World raster: sky, terrain, entities, translucent | 8.0 ms |
| GUI and HUD | 1.0 ms |
| Present (scale to window, softbuffer) | 1.5 ms |

## 7. Save layout and file format

```text
<game_dir>/options.txt               settings and key bindings (12.9)
<game_dir>/command_history.txt       last 50 command lines (12.7.1)
<game_dir>/screenshots/<stamp>.png   F2 and headless screenshots
<game_dir>/backups/<folder>_<stamp>/ "Make Backup" copies (12.2.3; SaveLayout.backups_root)
<game_dir>/saves/<folder>/session.lock          OS lock held while open
<game_dir>/saves/<folder>/level.dat, level.dat_old       LevelData
<game_dir>/saves/<folder>/players/player.dat, player.dat_old
<game_dir>/saves/<folder>/overworld/region/r.<rx>.<rz>.hcr
```

- Folder names come from the world name, made unique with " (1)", " (2)" (Spec 1.10.1 [L342]).
- Version header: `FileHeader` = 4-byte magic (`HCLV` level, `HCPL` player, `HCRG` region) and
  `data_version: u32` = 5023 (Spec 11.1 [L5046]). Level and player files then hold the payload
  and its FNV-1a 64 checksum. `SaveError::Corrupt` means only a wrong magic, a failed checksum, or
  a `data_version` of 0, and is never repaired in place. A header `data_version` above 5023 is
  accepted (the level reports `Newer`; Load Anyway decodes it with the current codec), and one
  below 5023 means `Older` (R54).
- Codec: big-endian fixed-width numbers, `u32` length prefixes (Spec 11.5.5 order, own layout, R3),
  no compression. A chunk starts with `min_y: i32` and the section count `u32` (so decode can build
  `DimensionHeights`). A section stores a palette of state names plus bit-packed indices (1 to 16
  bits); a light layer starts with a tag `u8`: 0 then one value byte (uniform), 1 then 2,048 raw
  nibble bytes.
- Region file: header, 1,024 index entries (offset `u32`, length `u32`, written `u32`, checksum
  `u64` = FNV-1a 64 of that payload; index = lz * 32 + lx), one FNV-1a 64 checksum over header and
  index, then payloads. A payload is one `ChunkRecord`: chunk, block entities, scheduled ticks,
  and the entity blob, each length-prefixed. `ScheduledTick.due` is absolute in memory and
  relative on disk: `capture` stores `due - game_time`, and `load_chunk(pos, game_time)` adds it
  back. A payload that fails its checksum or does not decode is quarantined (next item); a region
  whose header or index fails is renamed to `r.<rx>.<rz>.hcr.<unix_ms>.broken`, a notice goes
  through `take_notices`, and its chunks load as `Missing`, so one bad chunk never fails its
  region and a bad region never stops the session (R54).
- Unreadable records (Spec 11.5.6 [L5291]: logged, then skipped or defaulted). A corrupt
  `level.dat` or `player.dat` is replaced by its `_old` copy when that one validates; the fallback
  is reported through `take_notices` (chat and log). With no valid copy, either file fails as
  `Corrupt` and the world does not open (for the player, the spec's "invalid player data"); Select
  World shows the message and the game keeps running (R50). A missing `player.dat` only means a
  first join (new player at spawn). A chunk payload that fails its checksum or does not decode is
  appended, with its position, to `r.<rx>.<rz>.hcr.corrupt` beside the region file and returned
  as `ChunkLoad::Quarantined`; the session reports it and generates the chunk afresh.
- Atomic writes (Spec 11.5.6 [L5291]): write `<file>.tmp`, `sync_all`, rename the current file to
  `<file>_old` (level and player only), then rename the temp into place. Regions are rewritten
  whole, unchanged payloads copied as raw bytes (R2).
- Session lock: `session.lock` stays `try_lock`ed while open; a held lock is
  `SaveError::WorldLocked` ([L5251]); the OS frees it on exit.
- Version check: another series is `Incompatible` (refused); higher is `Newer` (a corruption warning
  with Back Up and Load, Load Anyway, or Cancel, [L5056], [L5444]); lower is `Older` (no upgrade
  steps in v1). Each open appends this build to
  `version_history` (Spec 11.1, 11.9 [L5377]).
- Unknown names on load (11.9 [L5378]): blocks become air, stacks are removed, every name is
  reported in chat and the log (R13).
- Autosave (Spec 11.5.3 [L5270]): first after 6,000 ticks, then every max(100, 300 x tick rate) =
  6,000 ticks: level, player, dirty loaded chunks. Also on opening the pause menu (dirty chunks), and
  on "Save and Quit to Title" and shutdown, which save every loaded chunk. Unloaded chunks wait in
  the `WorldSave` unload queue, which serves them back if they are requested again; once 200 are
  queued, 200 are written in one tick, and every save writes the rest (11.5.2 [L5266], R47).
- Dirty marking: a block change sets `Chunk.dirty`; `Session` also marks a chunk dirty when a block
  entity in it changes (a `Menu::click` on a chest or furnace, a `Furnace::tick` that changes
  anything). `EntityStore` records the chunk of every entity it adds or removes (spawn, summon,
  throw, drop, pickup, death, despawn), both chunks of a border crossing, and the chunk of an item
  entity whose stack changes (partial pickup, merge); `load_chunk` and `take_chunk` record
  nothing. `save_all`, the autosave, and the pause save mark every loaded chunk that
  `take_dirty_chunks` returns as dirty before capture, so no entity is lost or duplicated on
  reload (R70).

## 8. Rendering pipeline

- Target: a software rasterizer into `Framebuffer.color` (`u32` `0x00RRGGBB`, the softbuffer format)
  with an `f32` 1/z depth buffer, at window size / `render_scale`, upscaled by nearest neighbour.
- Camera (12.12): eye interpolated by partial tick; F5 cycle with the 4-block third-person distance
  cut short by a raycast; FOV 30..110 (70) plus sprint and flight effects times `fov_effects`; hand
  at a fixed 70; near plane 0.05; view bobbing and hurt tilt.
- Light map (13.1.3 [L5999]): 16 by 16 colours per frame indexed by (block, sky) light:
  `bright(x) = x / (4 - 3x)`, dark ambient, sky colour times the clock and weather factor, warm block tint,
  gamma. Vertices keep raw light levels, so time of day never remeshes.
- Chunk meshes (13.1.2): per section, layers solid, cutout, translucent; a face is culled when its
  neighbour is `FULL_CUBE`. Face shade top 1.0, bottom 0.5, N/S 0.8, W/E 0.6 ([L6014]); smooth light
  averages the four corner cells and darkens 0.2 per solid neighbour (AO, APPROX). A section mesh
  drawn for the first time fades in from the fog colour over `RenderSettings.chunk_fade_seconds`
  (0.75 s, [L5973]), timed by `Scene.seconds`.
- Frame order (13.1.6 [L6045], the default order): sky gradient, stars, sun, moon (8 phases),
  horizon glow; opaque sections front to back; cutout (alpha below 0.5 discarded); translucent
  back to front (no depth write); entities; particles (SHOULD, 3.12); weather within 10 blocks;
  clouds at y 192.33 (flat or 4 thick, about 80 percent opaque); outline and mining cracks;
  first-person hand.
- Fog (13.1.5 [L6034]; start [L6039], inferred, APPROX): max of a 3D distance ramp and a
  max(horizontal, vertical) ramp from 0.9 to 1.0 of render distance, in biome fog colour times the
  fog timeline; water and lava fog when the eye is inside.
- Entities (13.4): code-built boxes for the player and the eight v1 mobs, extruded sprites or mini
  cubes for items, orbs, TNT, falling blocks, arrows, jagged lightning beams. Hurt mixes red at 0.7;
  dying tips 90 degrees over 20 ticks; creepers flash white with the fuse.
- Procedural art: each `BlockKind` maps to 16 by 16 tiles generated at startup from seeded patterns
  (speckle, grain, rings, ore spots, leaf holes, glass frames); grass, foliage, and water tint
  greyscale tiles by blended biome colours (13.1.7). Item icons are isometric mini cubes for blocks
  and drawn silhouettes otherwise.
- Text: a built-in 5 by 7 ASCII bitmap, advance 6, shadow at (1, 1) and 25 percent brightness, a box
  for unknown glyphs (12.8). The HUD follows 12.5 (hotbar 182 by 22, hearts, armor, hunger, air, XP
  bar, crosshair, attack indicator, effects, chat); `GuiPainter` works in canvas units (12.1.1). F2
  and `--screenshot` write PNG via png 0.17.

## 9. Testing and verification

- Unit tests sit in the Tests banner of their type's file (C9); every numeric rule gets one named
  after its section, for example `spec_1_4_3_full_daylight_between_133_and_11867`,
  `spec_9_7_1_level_10_to_11_needs_27_points`, `spec_5_6_2_explosion_casts_1352_rays`. The worked
  examples of Spec 9.17 ([L4539-L4542]) are required tests in haiku_player. Every `Codec` and
  `ContentCodec` type has a round-trip test; haiku_content tests that every README combination
  resolves.
- Integration tests in `crates/game/tests/` (five banners, temp saves):
  `spec_2_12_generation_is_order_independent`, `spec_11_5_save_and_reload_round_trip`,
  `spec_1_6_2_night_skip_sets_day_time_zero`, `spec_11_5_3_autosave_after_6000_ticks`,
  `spec_8_2_9_far_monsters_despawn`, `spec_5_6_2_tnt_damages_then_destroys`,
  `spec_9_13_give_and_clear_commands`, `spec_4_4_6_sapling_grows_into_tree`,
  `spec_8_2_10_spawn_egg_summons_and_is_consumed`. haiku_player has
  `spec_9_5_fall_of_4_5_blocks_costs_1` (R42).
- Headless modes of haiku_craft (no window, exit 0 on success, 1 on any error):
  - `--headless --world <dir> [--seed <s>] --ticks <n>`: folder = basename of `<dir>`,
    `saves_dir` = its parent, `backups_dir` = `<parent>/backups`, `game_dir` = the parent (a
    missing options.txt gives defaults). With `level.dat` present it opens the world, and exits 1
    when `game.session()` is still `None` after `open_world` (a `Newer`, `Incompatible`, locked, or
    corrupt world, each of which only shows a screen; R50); otherwise it creates one into exactly that folder
    (`CreateWorldOptions.folder`, an existing empty folder is allowed). Then it ticks, saves, and
    prints a summary line.
  - `--screenshot <out.png> [--seed <s>] [--size WxH] [--time <t>]`: creates a fresh world under
    `std::env::temp_dir()/haiku_craft_shot_<pid>`, applies `--time` with `Clock::set`, waits until
    the 3 by 3 chunks around spawn are `Full` and meshed, renders one frame with
    `chunk_fade_seconds` 0, writes the PNG, and deletes the temp world.
  - `--gen-bench <n> [--seed <s>]` (ms per chunk, `Generator` only, no world folder).
- Gates for each crate of a wave (section 11): `cargo test -p <crate>`,
  `cargo clippy -p <crate> --all-targets -- -D warnings`, `cargo fmt -p <crate> --check`,
  `scripts/check-style.sh`. W6 adds two
  smoke runs that must exit 0: `cargo run -p haiku_craft --release -- --headless --world <tmp>
  --seed 1 --ticks 2400` (twice: create, then reopen) and `-- --screenshot <tmp>/shot.png --seed 1`.

## 10. Conventions

C1. Lines are at most 77 characters, comments and doc comments included. Indentation is two spaces. No tab characters.
C2. Never write em dashes (U+2014) in code, comments, docs, or markdown. Use a comma, colon, or parentheses.
C3. Every .rs file has five section banners in this order: Imports, Constants, Types, Implementation, Tests. Each banner stays even when its section is empty. A banner is three lines: a dash line, the title line, and a dash line. The dash line is two slashes and a space, followed by 74 hyphens (77 characters in all). scripts/check-style.sh enforces this.
C4. One struct, enum, or trait definition per file. Name the file after the type in snake_case (BlockPos lives in block_pos.rs). Its impl blocks and unit tests stay in that file. Free functions may share a file with the one type they serve. Use foo.rs plus a foo/ folder for submodules. Do not use mod.rs files.
C5. Every public item has a doc comment (///). Prefer a one-line doc when it fits in 77 characters. Otherwise write a summary line, a blank line, then details. Add a '# Panics' or '# Errors' section where it applies. Plain prose only.
C6. Fail fast. Never hide a broken invariant. Use Result with a named error enum for input that may be wrong (files, commands, parsing). Use expect with a reason, or panic with a message, for internal invariant violations. Never use unwrap_or or unwrap_or_default to hide missing data, and never discard a Result with let _ =.
C7. Explicit over implicit. Name every magic number as a constant whose doc cites its spec section, for example 'Spec 9.2.1'. Give every function explicit types. Avoid clever abstractions that hide behaviour.
C8. No todo!(), unimplemented!(), or dbg!() in committed code. A feature is either implemented or absent. No stubs and no placeholder enums that do nothing.
C9. Tests live in the Tests banner. Every numeric rule in the spec that a crate implements gets a test. Name each test after its spec section, for example spec_1_4_3_full_daylight_between_133_and_11867.
C10. Rust edition 2021 on the stable toolchain. No unsafe code (the workspace forbids it).
C11. The Python-only conventions in the user's guidelines (the __future__ import, Python 3.7 compatibility, NumPy docstrings) do not apply. Keep their spirit: explicit types, explicit docs, no silent fallbacks.

## 11. Build waves and gates

W1: haiku_core, then haiku_content.
W2: haiku_world and haiku_items, in parallel.
W3: haiku_gen and haiku_player, in parallel.
W4: haiku_mobs and haiku_save, in parallel.
W5: haiku_render and haiku_game, in parallel.
W6: haiku_craft.
Gate for every crate: cargo test -p <crate>, cargo clippy -p <crate> --all-targets -- -D warnings, cargo fmt -p <crate> --check (rustfmt.toml: width 77, two spaces), and scripts/check-style.sh on the whole tree must all pass. Implementers use -p only, never --workspace, so parallel crates do not block each other.

When a crate is done its implementer updates the crate README:
implemented sections, APPROX deviations, DEFER items, and test count,
and sets its rows in `docs/coverage.md` from `pending` to `done`.

## 12. Risks and open questions

Where a digest conflicts with scope-v1.md, scope-v1.md wins; such rows say "conflict". Rows R47
onward record the round 2 review: 2S n is finding n of the spec reviewer, 2U n finding n of the
feasibility reviewer. Where a row departs from the proposed fix, it says why.

| ID | Risk, conflict, or open question | Decision taken |
|---|---|---|
| R1 | The session lock needs a lock the OS frees on exit; `File::try_lock` needs Rust 1.89, the given manifest said 1.75. A floating `stable` channel can add clippy lints between waves. | `rust-version = "1.89"` (also allows `LazyLock`); stable toolchain 1.100.0 installed and verified. `rust-toolchain.toml` keeps `channel = "stable"` (an exact pin would make rustup fetch a second toolchain); after any toolchain update all gates are re-run before work continues, and a new lint is fixed in the crate it fires in. |
| R2 | Region saves rewrite the whole file; cost grows with explored chunks. | Accept for v1 (raw copy of unchanged payloads). If one batch exceeds 200 ms, move to the spec's sector layout (11.5.2) behind the same `WorldSave` API. |
| R3 | No compression crate is allowed, so the 11.5.2 codes (gzip, deflate) are unused. | Palette plus bit packing plus uniform light layers; APPROX recorded in the save README. |
| R4 | The fixed graph forbids haiku_game -> haiku_render, yet game owns screen state. | `UiFrame` and `UiPrim` in game, `GuiPainter` in render, 1:1 glue in haiku_craft; HUD layout in render, HUD state in game. |
| R5 | Scope 4.4 lists whole families ("wood families of 4.4.5", "stone and rock"). | Superseded by R75. (Was: only blocks the v1 generator, recipes, or smelting produce: woods Oak, Spruce, Birch, Acacia; no Red Sand, Mud, Calcite, Podzol, Dripstone, other woods.) |
| R6 | Push reaction (4.1.4) and enchantability (6.1.4) are MUST data whose only consumers (pistons, enchanting) are DEFER. | Omitted under C8 (data that does nothing); coverage rows have no owner. |
| R7 | Conflict: scope says "about 12" biomes; S02a picked 14; S02b proposed another list. | S02a's 14 with its fold map (S02a item 20); the scope defers to "the digest" for the subset. |
| R8 | Conflict: S09a marks entity cramming SHOULD; scope 8.2 MUST covers "all rules" (8.2.11). | MUST: `max_entity_cramming` and `DamageType::Cramming`. |
| R9 | Conflict: S08a marks spawn eggs SHOULD; scope 8.2 MUST covers 8.2.10. | MUST for v1 mobs, obtainable through `give` until the creative inventory (SHOULD). |
| R10 | Darkening rounding is ambiguous [L221]. | floor(15 - sky) with night factor 4/15 (S01): night 11, rain 3, thunder 5. |
| R11 | Mob sizes and eye heights are not in the spec. | Our own values in `MobDef`, proportioned to the player box (0.6 by 1.8, 9.1.2); APPROX in the content README. |
| R12 | Spec 1.1.1 fixes no compass orientation. | +X east, +Z south, North = -Z; yaw 0 faces +Z (section 4.4). |
| R13 | Spec 11.9 removes unknown stored content; C6 forbids silent repair. | Remove as the spec says, but report every name in chat and the log. |
| R14 | Save commands are level 4 (11.4.1) and outside the 9.13 subset. | Absent; saving happens by autosave, pause menu, Save and Quit, shutdown. |
| R15 | Single-player permission with cheats off is unspecified (S09b A4). Conflict: scope makes all of 11.4 MUST, but 11.4.2 (operator list) and 11.4.5 (spam limits, confirmation dialog) concern servers and click events. | "Allow Commands" flag (12.2.4), off for Survival, on for Creative (1.10.1); level 2 with it, 0 without ([L5224]). No operator list and no safeguards: the 11.4.2 and 11.4.5 rows stay MUST with owner "-". |
| R16 | 1.4.4 (villager schedule) and 8.2.6 (structure spawn lists) sit under MUST items, but villagers and structures are DEFER. | Nothing to build; their coverage rows have no owner. |
| R17 | Conflict in numbering: scope says "12.5.3 action text and titles" (SHOULD); titles are 12.5.7. | 12.5.3 (hearts, armor, hunger, air) MUST, 12.5.7 SHOULD (S12a). |
| R18 | Bow examples contradict the bow formula [L2601]. | Formula `(p^2 + 2p) / 3`, no shot below 0.1. |
| R19 | 9.6.2 movement checks, 11.2.3 synchronization, 11.2.4 latency and trust, 12.7.4 secure chat (network), and 9.7.2 level-up sound (audio) sit under MUST items. | Not built (one process, no network, no audio); rows stay MUST with owner "-". |
| R20 | Sensitivity: percent display versus slider fraction [L5802] ("0 to 200%, default 50%"). | Store fraction s in 0..1, shown as s x 200 percent, default s = 0.25 (shown 50 percent, as [L5802] says); look factor (0.6 s + 0.2)^3 x 8 times 0.15 degrees per mouse count, the 0.15 being APPROX and tunable in the game README. |
| R21 | Spec 13 colours are mostly qualitative. | Own palette, recorded in the render README (APPROX). |
| R22 | A software rasterizer may miss 30 FPS at the spec default render distance 12. | Keep 12; internal render scale, raster bands, frustum and section culling; raise the default `render_scale` to 2 above 1080p if the floor is missed. |
| R23 | Suspicious Stew grants SHOULD effects for most flowers. | v1 stew recipes only for Allium, Oxeye Daisy, Lily of the Valley (MUST effects); the rest join with their effects. |
| R24 | Straw Bed appears in 1.6 and 9.8 but S06 lists it as DEFER (6.11). | DEFER. |
| R25 | The spec gives no full per-tick order. | Section 5 order, pinned by integration tests. |
| R26 | Mace smash (10.3.5) sits under MUST 10.3; the mace (6.3.6) is SHOULD. | SHOULD. |
| R27 | Physics near unloaded chunks. | Unloaded chunks collide as solid, so bodies never fall into missing terrain. |
| R28 | Lightning targeting (1.5.6) needs entity positions the world cannot see. | World emits `LightningCandidate`; mobs picks a target within 3 blocks and rechecks rain, keeping spec order. |
| R29 | Ore and tree rows that need DEFER content: Infested Stone, bee nests, monster rooms, fossils. | Omitted, listed in the gen README. |
| R30 | Foods and items without a v1 source (Cod, Salmon, Honey Bottle, Chorus Fruit, Turtle Shell). | Defined, reachable through `give`; the chorus teleport is DEFER. |
| R31 | Entity references across save and load. | Ids are session-local; owners reload as player or none. |
| R32 | The binary must compile before W6. | The skeleton's empty `fn main` is the only body allowed; W6 replaces it. |
| R33 | Cargo 1.100 warns on declared but unused dependencies; the gate needs zero warnings. | Crate roots hold `use <dep> as _;`; an implementer deletes each line once a real import exists. |
| R34 | C4 with large behaviours (fluids, fire, meshing). | Function-only files serving one type, defining no types (section 2). |
| R35 | `Cargo.lock` is generated at the root by the gates. | Commit it (binary workspace). |
| R36 | Copper waxing needs honeycomb; bees are DEFER. | Four stages with axe scraping; waxed copper DEFER. |
| R37 | Digest error: S10 says per-type exhaustion is not given; Spec 9.3.6 [L4022-L4025] gives it. | `DamageType::exhaustion` follows 9.3.6 (S09a table). |
| R38 | Spawn chunk radius has no default (1.1.3 [L75]). | No spawn chunks; only chunks around the player load. |
| R39 | Frosted Ice, Soul Sand, Powder Snow are MUST (5.13) but rare or unobtainable in v1. | Catalog entries and behaviour, reachable through `give`. |
| R40 | Peaceful numeric id is unspecified [L160]. | 0, matching 9.11 order. |
| R41 | Zombie reinforcements [L3452]: base chance 0; a new zombie is a leader at 5 percent with "more reinforcement chance and extra health", both unquantified; baby zombies unspecified (S08a 7). | `Mob.leader` rolled at creation. A leader calls with chance 0.25 per hurt and has max health x 1.5 (both APPROX, mobs README); a non-leader never calls. A call makes up to 50 attempts in a 7 to 40 block ring on a valid monster spot, `SpawnReason::Reinforcement`. Adults only. |
| R42 | Fall damage rounding: [L1939] says rounded up; [L4039] and [L4583] say rounded down. | floor((d - 3) x landing-block factor x fall multiplier), per 9.5; test `spec_9_5_fall_of_4_5_blocks_costs_1`. |
| R43 | Coverage labels where scope and spec numbering disagree (coverage check). | 2.1.2 presets DEFER (scope 1.10 defers presets and superflat); 2.2 MUST as the noise input of MUST 2.3; 4.4.5 wood families MUST, its doors, trapdoors, buttons, plates SHOULD; 4.4.14 ladder, cobweb, TNT MUST (climbing, fall reset, 5.6.4 need them); 8.2.8 other spawners DEFER (their mobs are DEFER); 12.5.4 XP bar MUST, locator and jump bar DEFER; 11.1 owned by save and game (title). |
| R44 | F3+C copies the location as a teleport command [L5878], but winit 0.30 and softbuffer 0.4 give no clipboard and the dependency list is fixed. | APPROX: F3+C opens the Chat screen with `/tp <x> <y> <z>` (the player's position, in the form the v1 `tp` accepts) typed in; no clipboard request API. The hold-for-10-seconds deliberate crash is not built (no v1 use, C6). F3+I (copy looked-at data) is absent for the same reason (R65). |
| R45 | 12.7.5 links and click actions; v1 text has no components. | MUST as "Web Links off": URLs show as plain text, no click or hover actions (APPROX). |
| R46 | Bone meal on grass places flowers "nearby" without a list [L1605]. | Flowers drawn from `BiomeDef.flowers`, the 2.10.3 lists the generator uses (APPROX). |
| R47 | 2S1: unloaded chunks waited for autosave while a new request read the stale disk copy, losing edits and duplicating entities; "200 per tick" had no tick step. | `WorldSave` owns the unload queue (`queue_unloaded`, `queued_len`, `write_queued`); `load_chunk` serves a queued position from its record (the record leaves the queue, the chunk comes back dirty), never from disk. Step 15 writes the 200 oldest once 200 are queued, and every `save_chunks` and `close` writes the rest. Departure: not "up to 200 every tick", since with whole-region rewrites (R2) that rewrites a region on most chunk-border crossings; 200 stays the per-tick ceiling of [L5266], and the eager saves of 11.5.2 are not built (APPROX, save README). |
| R48 | 2S2, 2U2: any replacement of a `HAS_BLOCK_ENTITY` state emitted `BlockEntityLost`, so a `Lit` or `ChestType` change spilled the contents; breaking and replacing a chest in one `Player::tick` hit the occupied-entry panic. | `BlockEntityLost` only when the new state is a different block (`block_of` differs); property changes keep the entry (4.10). `break_block` never emits it; `Player::tick` removes the entry itself and adds its contents to `BlockBroken.drops` (3.6, step 10). |
| R49 | 2S3, 2S15: caps were called unscaled, yet fewer than 289 chunks qualify below render distance 8 and while loading, and radius-8 chunks could lie outside the ticking set; `SPAWN_CHUNK_RADIUS` read like the absent spawn chunks (R38). | Spawnable = loaded `Full` chunks within Chebyshev min(`MOB_SPAWN_CHUNK_RADIUS`, simulation distance) of the player; each cap = `cap() x spawnable.len() / 289`, integer, every tick [L3323] (step 7, `NaturalSpawner::tick`). The constant is renamed `MOB_SPAWN_CHUNK_RADIUS` in 3.10, step 7, and SP12. |
| R50 | 2S4, 2U7, 2U15: a level or player file with no valid `_old` copy exited the process, unlike the "invalid player data" disconnect of [L5291]; one corrupt `level.dat` failed the whole world list; a quarantined chunk was listed as an error; headless could not see `VersionCheck`. | `Corrupt` or `Codec` from `WorldSave::open` or `Session::create` is shown on Select World and the game keeps running; corruption inside a running session stays fatal. `list_worlds` returns one `Result` per world, an unreadable world being an `Err` entry. Departure: no `WorldSummary.corrupt: bool`, since its other fields would have no data to hold (C6). Quarantine is `Ok`. Headless exits 1 when `game.session()` is `None` after `open_world`. |
| R51 | 2S5: section 3.12 named one owner per row although the members span crates, so coverage waves were early; 14 rows stood against 13. | The 3.12 Owner column and the coverage rows list every touched crate, wave = the latest; each crate adds its own members after its own MUST gates pass. Coverage gives 12.11.2 its own row; 11.5.4 has no owner (R60), so 3.12 has one row per owned SHOULD row. |
| R52 | 2S6, 2U4, 2U11, 2U16: a stale `SaplingGrows` grew a tree where the sapling was gone (duplicating it); a tree reaching an unloaded chunk could be half written; `decorate` and `grow_tree` had no shared write path; step 13 omitted the receiver. | `grow_tree` returns false and changes nothing unless `world.block(pos)` is still `Sapling(wood)` and every cell is loaded, in height, and replaceable by a tree; it checks all cells before writing any. Internal trait `TreeTarget` (tree_target.rs, in the skeleton) for `ChunkRegion` and `World`. Step 13 calls `generator.grow_tree(&mut world, pos, wood, &mut rng)`. |
| R53 | 2S7, 2U17: coverage rows omitted crates that do part of their work. | Rows split and owners added: 4.4.6 sapling growth (world, gen, game; W5, leaf decay stays world W2); 8.2.10 (content, player, mobs, game; W5); 11.5.3 (save, game; W5); 1.6.2 and 9.8.3 night skip (player, world, game; W5); 1.5.6 (world, mobs; W4); 9.7.3 (player, mobs; W4); 6.5.1 to 6.5.4 add content (W2). |
| R54 | 2S8, 2U8: "a bad data-version field" was undefined and could fail every `Newer` header, so Load Anyway could never work; a single checksum per region file would fail a whole region for one bad chunk, fatally. | `Corrupt` = wrong magic, failed checksum, or `data_version` 0; above 5023 is accepted (`Newer`, Load Anyway), below 5023 is `Older`. Each region index entry carries its payload's FNV-1a 64 checksum, plus one checksum over header and index; a bad payload (checksum or decode) is `Quarantined`; a bad header or index renames the file to `.broken`, posts a notice, and its chunks load as `Missing` (section 7, 3.8). |
| R55 | 2S9, 2U6, 2U12: the derive rule gave `EntityId` no `Ord` (map key, id order), left `Aabb` and `BlockHit` non-Copy though passed by value, made the 32-byte `Rng` Copy, and printed the whole catalog through derived `Debug`. | 3.0 exceptions: `EntityId` adds `PartialOrd, Ord`; `Aabb`, `BlockHit`, `TravelOutcome`, `EntityTarget` derive `Copy`; `Rng` derives `Clone, Debug, PartialEq, Eq`, never `Copy`; `Content` implements `Debug` by hand (counts only). |
| R56 | 2S10: `RainStarted` and `RainStopped` went to chat, but [L239] only informs clients (a network update); the spec has no chat line and the variants had no other consumer (C8). | Both variants, the step 5 emit, and the step 13 route removed; the renderer reads `World.weather`. |
| R57 | 2S11: every loaded furnace ticked, though beyond simulation distance "nothing in them changes" [L5969]. | `Furnace::tick` (step 8) and `EntityStore::tick` (step 11, `MobTickContext.ticking`) cover the step-6 ticking set only. |
| R58 | 2S12: section 6 placed every mutation inside `Session::tick`, but `Game::handle_input` runs menu clicks, commands, and the pause save. | Reworded: on the main thread, inside `Session::tick` or `Game::handle_input`, never concurrently. |
| R59 | 2S13: `Game::title` would name the render type `TitleView`, which haiku_game cannot see (R4). | `Game::title(&self) -> Option<(String, String, f32)>` (title, subtitle, alpha); `hud_bridge` builds the `TitleView` (3.12). |
| R60 | 2S14: `LevelData.spawn_protection` would be data that does nothing (C8, as R6 and R15): [L5278] disables protection when a server has no operators, and v1 has no operator list. | Member dropped; 11.5.4 stays SHOULD with owner "-" (R15). |
| R61 | 2S16: four coverage labels departed from the scope with no recorded decision. | 12.11 MUST is 12.11.1 (the scope's "F3 debug overlay"); 12.11.2 Debug Options screen is SHOULD. 12.8.4 splash lines in our own phrases are MUST (APPROX, the spec's text files are not ours); credits and end poem are DEFER (no end game). 6.8.5 villager food values and 12.10.3 tutorial hints (shown as toasts, 12.5.10 DEFER) are MUST with owner "-", the R16 pattern. Recorded here rather than as an R43 clause. |
| R62 | 2S17: 12.5.13, 1.11, 4.5, 4.7, and 9.18 had no coverage rows. | 12.5.13 nausea wobble (Nausea is a v1 effect), powder-snow freeze overlay (5.13.3), and sleep darkening (9.8) are MUST (APPROX), haiku_render, read from `Scene.player`. Departure: the autosave indicator is DEFER with the vignette, portal, pumpkin, spyglass, and demo overlays, since saves run on the main thread (no frame is drawn while one runs) and the scope's 12.5 list does not name it; its debug overlay entry is 12.11.1. 1.11 and 4.5 are Reference only; 4.7 and 9.18 DEFER (read only). |
| R63 | 2S18: remainders of subset sections and the `Settings` fields beyond the subset had no label. | DEFER rows: 12.9.1, the other options of 12.9.3 to 12.9.6 and 12.9.8; 9.13.1 help, list, msg, teammsg, me, trigger, version; every 9.13.2 command outside the subset and the SHOULD row. The options `Settings` holds beyond the subset (brightness, smooth lighting, clouds, invert mouse, view bobbing, FOV effects, damage tilt, reduced debug info, pause on lost focus, and `advanced_tooltips` for F3+H) are MUST (APPROX), haiku_game and haiku_render. |
| R64 | 2S19, 2U19: `SpawnReason::Triggered` had no spec reason and no producer (C8); `KillContext` was pub but in no pub signature. | `Triggered` removed; `KillContext` is `pub(crate)` and listed as internal (3.7). |
| R65 | 2S20: "F3 combinations of 12.10.2" named no keys, and F3+I needs the clipboard as F3+C does. | Bound: F3 with B, C (R44), D, G, H, N, P, Q, plus F4 and F6 with their SHOULD rows (12.5.12, 12.11.2). Absent, as DEFER: A (chunk reload), I (no clipboard, R44), L (profiler), S (texture dump), T (resource packs), V (version print, R63), X (improved transparency), 1 to 4 (charts), Esc (pause without menu); none has a feature behind it in v1. |
| R66 | 2S21: DEFER and owner "-" rows had status `pending`, which no crate can ever set to `done`; the scope says to list such items "as deferred". | DEFER rows have status `deferred`; Reference-only and owner "-" rows have `n/a`; only owned rows go from `pending` to `done`. |
| R67 | 2U1, 2U3: the egg stayed in the hand until after `Player::tick`, so a death in the same tick (`take_all`) or a later hotbar change made `consume_in_hand` panic or take the wrong item; "at the hit face" could place the mob inside the clicked block. | `SpawnEggUsed { mob, feet, egg: Option<ItemStack> }`: the egg is split off the hand at use (`None` under `infinite_materials`); `feet` = (p.x + 0.5, p.y, p.z + 0.5) with p = `hit.pos.offset(hit.face)`. `consume_in_hand` deleted. On `Err` from `summon` the egg returns through `PlayerInventory::insert`, any leftover to `drop_stacks` at the player. SP3 updated. |
| R68 | 2U5: clippy `large_enum_variant` may fire on `ChunkLoad::Loaded` and `EntityKind::Mob`, and the fix would be a contract change across crates. | `ChunkLoad::Loaded(Box<LoadedChunk>)`; boxing an enum payload for that lint is pre-approved (3.0), candidate `EntityKind::Mob`. |
| R69 | 2U9: `on_world_event` took any `WorldEvent`, but only two variants are routed to it. | Split into `on_falling_block(pos, state, ctx)` and `on_lightning_candidate(pos, ctx)`, so no variant is left without behaviour. |
| R70 | 2U10: entity adds and removals inside a chunk never marked it dirty, so after a crash killed mobs came back and picked-up items were duplicated. | `EntityStore::take_dirty_chunks`: every add, remove, border crossing (both chunks), and item stack change records its chunk (`load_chunk` and `take_chunk` record nothing); every save marks those chunks dirty before capture (section 7). |
| R71 | 2U13: `Game::tick` with no session or while paused was undefined. | `Err(NoSession)` with no world open; a paused session returns `Ok` without ticking; `frame` never calls `tick` without a session. |
| R72 | 2U14: winit 0.30 `ApplicationHandler` callbacks return `()`, so a `GameError` had no way out. | `App` stores the first `GameError`, prints it, calls `event_loop.exit()`, skips `shutdown`, and `main` returns `ExitCode::from(1)` (3.11). |
| R73 | 2U18: `ItemStack::new` panics on count 0, and a `Crop` loot entry with `seed_min` 0 can roll a zero-count drop. | `block_drops` never returns a zero count; a roll of 0 is left out. |
| R74 | C7 says "name every magic number", but read literally it also covers structural literals that carry no rule or tunable. | Every game-rule value and every algorithm tunable (noise fade coefficients, RNG mixing constants, and the like) is a named constant whose doc cites the spec line or section, or the architecture section, that gives its value. Exempt and left unnamed: array indices, halving or midpoint arithmetic (`/ 2.0`, `* 0.5`, `+ 0.5`), bit shifts in hashing, and length or size literals that the code makes self-evident. |
| R75 | R5 cut the families that scope 4.4 names as MUST: every wood family of 4.4.5, and the stone and rock (4.4.1) and soil and sand (4.4.3) families. Scope-v1.md wins over a narrower decision (section 12 header), so R5 is superseded. | `WoodType` has the ten tree woods of [L1644] (Oak, Spruce, Birch, Jungle, Acacia, Cherry, Dark Oak, Pale Oak, Mangrove, Poplar), each with log, wood, stripped forms, planks, stairs, slab, fence, and fence gate, plus Mangrove Roots. `LeafType` holds the 12 leaf blocks (Poplar has three colours, [L1675]), so `Leaves(LeafType)`. `Sapling(WoodType)` keeps `SaplingGrows` and `grow_tree` unchanged, and haiku_gen grows every wood with its 2.10.2 shape. `RockKind` holds every overworld rock of 4.4.1, adding the Red Sandstone family, Smooth Red Sandstone, Calcite, Dripstone Block, and Mud Bricks; stairs, slabs, and walls follow [L1600-L1601]. 4.4.3 adds Mycelium, Podzol, Mud, Packed Mud, Muddy Mangrove Roots, and Red Sand. Woods and blocks without a v1 biome can be had through `give` (the R39 pattern). Still absent: Bamboo (it has no logs, leaves, or saplings, and its plant grows only outside the v1 biomes); Crimson and Warped (4.4.15 DEFER); the Azalea family and Rooted Dirt (lush caves, no v1 source); Bone Block (4.4.14 decorative DEFER); the Nether, End, infested, coral, amethyst, sulfur, cinnabar, and resin rows of 4.4.1; Reinforced Deepslate and Heavy Core; Suspicious Sand and Gravel, Soul Soil, and the Honey and Slime Blocks. |
| R76 | The scope labels doors, trapdoors, buttons, and pressure plates (4.4.5) and the anvil SHOULD, so the MUST catalog must not carry them. | DEFER for the MUST catalog. No `BlockKind`, `ItemKind`, model, or property member exists for them until the 3.12 row adds its listed members after the MUST gates pass; the wood family rows stop at the fence gate. Waxed copper stays DEFER (R36). |
| R77 | The catalog has to be const data that fillers write row by row, one file per family. The 3.2 defs held `String` and `Vec` fields, which a const row cannot hold. | The tables live in `crates/content/src/catalog/<group>/<family>.rs`; the content README gives the row format. `BlockDef`, `ItemDef`, `MobDef`, `BiomeDef`, and `FoodDef` hold `&'static str` and slices. The internal row types are `BlockRow`, `ItemRow`, `RecipeRow`, `CookingRow`, `FuelRow`, `ToolConversionRow`, `BlockTagRow`, and `ItemTagRow`; `MobDef`, `BiomeDef`, `ToolMaterialDef`, `ArmorMaterialDef`, `DamageTypeDef`, and `StatusEffectDef` are their own rows, and the enum methods read them through `def()`. `BlockDef` gains `mineable`, `bounce`, and `item_stack`. In `BlockLoot`, `ShearsOr` replaces `ShortGrass` (and serves cobwebs, dead bushes, and tall grass), `Leaves.sapling` becomes an `Option` (Mangrove), `SnowLayers` names its item, and `Crop` gains `rare` (Poisonous Potato). `CollisionRule` is new. `StateFlags` splits into row flags and derived flags. The mineable, needs-tool, `Replaceable`, and `Climbable` tags derive from block rows. `Content::build` panics until every member of the closed enumerations has its row. |
| R78 | Catalog integration: the fillers read some spec lines in ways that disagree with other lines or break a MUST loop. "shovel" after a soil block was read as a tool requirement, though Dirt and Concrete Powder carry the same word without one; "(pickaxe)" on the furnace family [L1716] was read as speed only, though Iron Bars on the same line needs the pickaxe; "Deepslate Tiles from Bricks" and "Cut Red Sandstone: 4 sandstone" [L2841] were read literally, which made two shapeless recipes for 4 Sandstone; ripe Wheat dropped no seed, so a field could not replant itself. | Requires a tool: blocks the spec marks "need", "(pickaxe)", or "correct tool" (stone and ore rows, Iron Bars, furnace family, ice, Snow and Snow Block [L1611]); Grass Block, Podzol, Muddy Mangrove Roots, Sand, and Red Sand drop with any tool [L1444]. Deepslate Tiles come from Deepslate Bricks, Cut Red Sandstone from Red Sandstone. Ripe Wheat drops 1 Wheat and 0 to 3 seeds (APPROX). The Dirt tag holds the v1 part of the three L1606 dirts (Dirt, Coarse Dirt; Rooted Dirt DEFER), not a guessed Podzol. The Powder Snow Bucket has no craft remainder ([L2389] names only Water, Lava, and Milk). `tool_and_armor_recipes` also holds the five v1 items of the [L2825] equipment list (55 rows). No recipe in 7.2 makes Ladder or Jack o'Lantern, so both are reachable only through `give` (the R39 pattern). `content.rs` tests check one row per closed-enumeration member, one row per tag, and that `Content::build` succeeds. |
| R79 | Spec checks (`crates/content/tests/spec_checks.rs`) read the whole-game catalog: every 4.4.1 and 4.4.5 row, the full 7.4.2 fuel table, the 8.3 roster, and the 51 damage types of [L4566]. v1 holds only the scope's subset, and R75 and R76 do not name every row they leave out. | The closed enumerations of 3.2 (`BlockKind`, `ItemKind`, `MobKind`, `DamageType`) are the v1 catalog. A spec row with no member is absent (no member, no row, no stub), and the spec checks assert it absent and cite the decision; a SHOULD row (R76, 3.12) keeps its spec values there and moves to the value checks when its member is added. Absent rows that R75 and R76 do not name: Smooth Quartz Block (quartz is Nether); Basalt, Polished Basalt, Smooth Basalt (Nether, or the geodes of 2.11); Crying Obsidian; the Prismarine family (monuments and Guardians are DEFER); Pointed Dripstone (dripstone caves, 2.11); shelves (the wood rows stop at the fence gate) and the Shelf Mushroom; wool slabs (4.4.2 is MUST for stone and wood only); Short and Tall Dry Grass and Leaf Litter (outside the 2.10 MUST list; superseded by R80, which adds them); Dried Kelp Block and Scaffolding (4.4.14 DEFER); Blaze Rod (Nether); Fishing Rod (the 6.2.7 MUST row covers flint and steel and buckets); Crossbow (6.6.3 DEFER); Wooden Spear (6.3.5 SHOULD); boats and rafts (8.10.4 SHOULD; Bamboo, R75); the stations and containers of [L2915] other than Bookshelf, Chest, Crafting Table, and Ladder (4.4.12 to 4.4.14, redstone, End; no MUST system uses them). The tags follow: logs 40 (the "logs that burn" of [L1788]), planks 10, fences 10. Suspicious Stew returns a Bowl [L2390], although its [L2682] table note leaves it out. |
| R80 | Scope-gap audit of the catalog (audits A1 to A5 over [L607-L681], [L1439-L2941], [L3284-L3700], [L4558-L4968]): MISSING members marked ADD, SHOULD-LATER, DEFER, or REVIEW; several ADD rows conflict between audits. The README said never to add a variant (contract change). | Rule: a member of a scope-MUST family (4.4, 6, 10) is added when a v1 system places, grows, crafts, smelts, or names it (a v1 biome's 2.10 feature or tree, growth or bone meal of a v1 plant, a MUST recipe or smelting row, or a MUST rule of 1.5.6, 5.5, 10.2.4); it stays absent (no member, no row, the R75 and R79 pattern) when its only sources or uses are DEFER or SHOULD content. No variant is renamed. **Added, 68 blocks:** Soul Fire [L2012][L1730]; Petrified Oak Slab [L1599]; Bush [L1687][L855]; Firefly Bush [L1687][L868]; Short and Tall Dry Grass [L1687][L854] and Leaf Litter [L1685][L825][L859] (Desert and Forest are v1, so this supersedes their R79 clause; fuel [L2919]); Wildflowers [L1685][L857]; Cactus Flower [L1687][L864]; Sweet Berry Bush [L1687][L866]; Vine [L1687][L801]; Lily Pad [L1561][L867]; Seagrass, Tall Seagrass, Kelp, Kelp Plant [L1687][L870]; Cocoa [L1687][L808]; Brown and Red Mushroom Block and Mushroom Stem [L1687][L819]; Golden Dandelion [L1685][L2853]; 16 Glazed Terracotta [L1707][L2935]; Block of Netherite [L1640][L2843]; Iron Chain [L1716]; Chiseled Copper, Copper Grate, Copper Bars, Copper Chain, Lightning Rod, Copper Lantern in 4 stages [L1718][L1457][L261]; Soul Torch, Soul Wall Torch, Soul Lantern [L1730][L1716]; Copper Torch, Copper Wall Torch [L1718][L1726]. **Added, 5 items:** Netherite Ingot, Netherite Scrap [L2381][L2856]; Turtle Scute [L2569][L2825]; Cocoa Beans [L1687][L2853]; Totem of Undying [L4692]. **Added, damage type:** Sweet Berry Bush [L4615]. **Added rows:** recipes [L2825] Turtle Shell, [L2841] Chiseled Deepslate and Chiseled Copper, [L2842] mossy blocks from Vine, [L2843][L2856] netherite, [L2847] lighting, chain, bars, grate (a diamond; Cut Copper [L2841] becomes the 2 by 2 square so the two differ), rod, [L2853] Cookie and Golden Dandelion, [L2854] dyes from Cocoa Beans, Golden Dandelion, Wildflowers, Cactus Flower; cooking [L2934] Kelp (smelting, smoking), [L2935] glazed terracotta and leaves to Leaf Litter; axe scraping [L1719] of the six new copper families; tags [L1784][L1802]. **Deferred:** lush caves (as R75's Azalea family): Moss Block and Moss Carpet [L1683][L1558], Cave Vines [L1495], Spore Blossom, Big and Small Dripleaf, Big Dripleaf Stem [L1492], Hanging Roots [L1487]; only biomes outside R7 place them: Red Shrub [L856], Pink Petals [L857], Open and Closed Eyeblossom [L857][L1685], Sea Pickle [L870] (coral, R75), Pale Moss Block, Carpet, Hanging Moss [L1493][L816] (the Pale Garden variants of the Pale Oak tree; haiku_gen grows the plain tree, the R29 pattern); mobs outside the 8.3 roster: Torchflower, Torchflower Crop and Seeds, Pitcher Plant and Crop [L1685][L1689][L1692] (sniffers), Wither Rose [L1685] and the Wither damage type [L4593] (the Wither, 8.8; the Wither effect is SHOULD), Turtle Egg and Sniffer Egg [L1561][L1687], Frogspawn and the three Froglights [L1687][L1725], and every creature, drop, and variant of A4 [L3301-L3700] (R79); Nether and End: Glowstone [L1725] (as Smooth Quartz, R79), End Rod [L1726][L2853], Fire Charge [L2011][L2853] (Blaze Powder; 6.6.4 DEFER); other DEFER content: Tinted Glass [L1696] (amethyst, R75), Sea Lantern [L1725][L2841] (Prismarine, R79), Conduit and Beacon [L1716][L2853], Bell [L1716] (villagers, raids, redstone), Creaking Heart [L1751], Copper Chest family [L1718] and Composter [L1741] (R79), Candles and Candle Cakes [L1709] (the scope's dye list names wool, carpet, concrete, terracotta only), Wool Stairs [L1702] and Concrete Stairs and Slabs [L1704] (as R79's wool slabs), Cake [L1564] (not in the 6.8.3 table), Glow Lichen [L1491][L1687] (it joins the SHOULD 2.11 features), Polished Blackstone Button and Plate [L2135] (Nether, R76), Mob Attack No Aggro [L4622] (no v1 source). **SHOULD-LATER (3.12):** Haste and Mining Fatigue [L1446], Dolphin's Grace [L1947], Sponge [L1751], Cauldron [L1741], Bubble Column [L1763], and the R76 set. **Contract:** `PropertyKey` adds Down, FlowerAmount, SegmentAmount; `BlockModel` adds Chain, Rod, Vine, LilyPad, Cocoa (Fire needs no key, Soul Fire has no age); `BlockLoot::Amount`; a non-Fluid row with `fluid: Some(Water)` always holds a water source (Seagrass, Kelp). Counts: 540 blocks, 180 non-block items, 23 damage types; APPROX values in the content README. |
| R81 | Content review: `BlockRegistry::by_name` and `ItemRegistry::by_name` returned `Option` for name text that comes from outside the code (state text, commands, saves) and may be wrong, which C6 gives a `Result` with a named error. R80 added Soul Fire [L2012][L1730], but the scope's 5.5 MUST is "ordinary fire" (the 5.5.2 heading), and the spec places Soul Fire only through Nether generation [L910] (2.13 DEFER); [L2011] names no Overworld source and `setblock` is SHOULD (9.13.2). | Changed: lookups of external text return `Result` under C6: `by_name` returns `Result<BlockId, UnknownBlockName>` and `Result<ItemId, UnknownItemName>`, each a named error in its own file carrying the rejected text and implementing `Display` and `Error`; `parse_state` maps the block error to `StateParseError::UnknownBlock`. `BlockRegistry::value` and `BlockDef::property_index` keep `Option`: they answer a presence question the code asks itself (does this block have the key), so `None` is an answer, not invalid input. Removed: `BlockKind::SoulFire`, its `technical_and_fluids` row, and its light check, under R80's own rule (only DEFER content places it); the Soul Fire clauses of 1.5 [L256], 5.5.4 [L2056], 5.13.5 [L2330], and In Fire [L4603] act on no v1 block (C8, the R6 pattern). Soul Torch, Soul Wall Torch, and Soul Lantern stay (crafted, [L2847]). Counts: 539 blocks. |
| R82 | The haiku_items spec checks (`crates/items/tests/spec_checks.rs`) failed on whole-game values that no v1 member holds: enchantability and repair items [L2403][L2561], the equip sound and the Body unit durability 16 [L2559][L2561], the enchantment protection cap [L2556], the Chorus Fruit cooldown [L2656], the recipe and cooking counts and the other recipe kinds, stations, and Crafter [L2805-L2806], 7.4.2 fuel rows [L2909-L2924], and 7.4.3 smelting rows [L2928-L2936]. The spec's own figures disagree: 107 cooking recipes, but its parts 73 + 25 + 9 + 9 sum to 116 [L2806]. | The checks were wrong; no haiku_items code changes. The R79 pattern applies: a catalog row outside v1 is checked absent by name with its decision, and a value no member holds is named in a comment. No member: enchantability (R6); repair items (grid repair 7.2.4 DEFER, anvil 7.7 SHOULD); the equip sound (audio out, section 1); the protection cap, which is step C of 10.2.3 (haiku_player) and caps only points of the DEFER enchantments of 10.7. The Body slot and animal armor are DEFER (6.5.1, 6.5.6): `ArmorPiece` keeps four pieces, and wolf, horse, and nautilus armor are absent. Counts: [L2806] counts the game's data files and v1 holds one cooking row per input group (content README), so each v1 count is checked as at most the spec count, smoking exactly 9 (every [L2941] input is v1), the total against 107. Exhaustive matches on `Recipe` (7.2.4 DEFER) and `CookingKind` (campfire DEFER, 7.4.4) fail to compile if a kind is added; Stonecutter, Smithing Table, Brewing Stand (7.3, 7.5, 7.6 DEFER) and Crafter (redstone out) are absent. Absent smelting inputs and results that no earlier row names: Popped Chorus Fruit (an End material, section 1; Chorus Fruit is defined for its food row only, R30, so it has no smelting row); Netherrack, Nether Brick, Nether Bricks, Polished Blackstone Bricks, Nether Gold Ore, Nether Quartz Ore, Quartz, Ancient Debris (Nether, R75); Resin Clump and Resin Brick (R75); Sea Pickle (R80); Wet Sponge and Sponge (SHOULD, 3.12); copper, golden, and iron spears (6.3.5 SHOULD). The Mangrove Propagule is `Sapling(Mangrove)`, so its 100 ticks are value-checked. Open for haiku_content and haiku_player, not a haiku_items rule: 6.1.6 gives Chorus Fruit a 20-tick item cooldown, and the contract has no cooldown member; those owners decide it (the teleport stays DEFER, R30). |
| R83 | Constants with no spec or architecture value in haiku_items. Architecture 4.2 names items in snake_case but gives no name length. The crate README's Disk layout note gives the block entity tags (0 chest, 1 furnace) and the shape of the slot and furnace records, but no number for the furnace station codes or the stew effect codes. | Our own values, given one row for the crate: `MAX_NAME_BYTES` = 256, the longest item name a slot record may hold, in bytes; furnace station codes 0 Furnace, 1 Blast Furnace, 2 Smoker; stew effect codes 0 Regeneration, 1 Absorption, 2 Resistance, 3 Fire Resistance, 4 Poison, 5 Hunger, 6 Nausea. The tags 0 and 1 follow the README note and are cited here as well. Each constant cites R83. A changed value changes saved worlds, so it needs its own row. |
| R84 | C7 names every magic number, and a named tunable should cite its source. Fifteen tunables in haiku_world have no spec or architecture value: `MUSHROOM_CROWD` and `MUSHROOM_RANGE` (random ticks), `FROSTED_AGE_ROLL` and `FROSTED_AGES` (the frosted ice roll and its 1 in 4 melt step), `LAPSE_NOISE_WAVELENGTH`, `FROZEN_PATCH_THRESHOLD`, `FROZEN_PATCH_WAVELENGTH` and `FROZEN_PATCH_OFFSET` (weather noise), `FACE_EPS` and `CELL_EPS` (box tolerances), `EASING_STEPS` (sun easing bisection), `MAX_SECTIONS` and `MAX_NAME_BYTES` (decode caps), and `MAX_SCHEDULED_PER_TICK` and `MAX_UPDATES_PER_CHANGE` (per-tick caps). | Our own tunables, values unchanged, one row for the crate. Each doc says it is our own value and cites R84, and it names the spec line that gives the nearby rule where one exists (Spec 5.13.2 [L2317] for the frosted ice ages). Changing a value changes behaviour; the two decode caps also decide which saves load. |
| R85 | C7 asks every named constant to cite a spec line, an architecture section, or a row here, but some constants have no value to cite. Variant tables (`ALL`), direction and index tables (`SIDES`, `WALL_SIDES`), light-layer indices (`BLOCK`, `SKY`), the unit helper `HALF_TURN`, and the sentinel `NO_UPPER_LIMIT` are structural. Three own values in haiku_world have no spec line and no other row: `LEAF_UPDATE_DELAY`, `DEFAULT_BIOME`, and `KELP_MAX_AGE`. | Structural constants are exempt from the citation rule of C7, and each one's doc cites this row. The exempt names, by file: `difficulty.rs` `ALL`; `heightmap_kind.rs` `ALL`; `moon_phase.rs` `ALL`; `game_rule_key.rs` `ALL` and `NO_UPPER_LIMIT`; `block_updates.rs` `SIDES` and `WALL_SIDES`; `light_engine.rs` `BLOCK` and `SKY`; `clock.rs` `HALF_TURN`. The three own values are our own tunables with no spec line, so they cite this row too. The four `SetBlockFlags` constants cite architecture section 3.3 instead. The fifteen tunables of R84 keep their citation. Values unchanged. |
| R86 | Conflict: 3.4 lists the `TreeKind` families without jungle, but 2.10.2 gives the Jungle Tree (trunk 4 + 0 to 8, blob radius 2) and 4.4.6 says a jungle sapling grows a tree; R75 says haiku_gen grows every wood with its 2.10.2 shape. `spec_2_10_2_jungle_height` failed: no jungle sapling grew. | Spec followed: `TreeKind::Jungle` is a straight trunk of 4 + 0 to 8 with a blob crown of radius 2 and height 3 (APPROX: the spec gives no crown height; 3 matches the oak crown), grown by jungle saplings. `decorate` does not plant it (no v1 biome lists jungle trees; Jungle folds to Swamp, R7), so generated terrain is unchanged. Left out, for the same reason: the 2 by 2 mega jungle tree (2.10.2, 4.4.6) and the cocoa, trunk vine, and leaf vine notes. |
| R87 | 4.4.6 lists a fancy oak among the oak sapling variants but gives no chance (4.7 Unverified lists the fancy oak chance). `spec_2_10_2_oak_height` required every oak sapling to give a straight trunk of 4 to 6, and failed on 4 of 48 fancy oaks (trunk 3 + 0 to 11). | The check was wrong: fancy oaks are a spec variant. The check now holds a tree with a log beside its trunk to the fancy range of 3 to 14, and every other oak to 4 to 6. The 1 in 10 fancy chance stays (APPROX, `FANCY_SAPLING_ONE_IN`). |
| R88 | 14 of the 23 spec checks in `crates/gen/tests/spec_checks.rs` failed on biome names alone. Their expected biomes are 2.5 biomes outside the v1 set (cold, lukewarm, and warm oceans, deep oceans, mushroom fields, old growth taiga, dappled forest, pale garden, windswept gravelly hills, flower forest, grove, jagged peaks, snowy beach, dripstone caves, deep dark, and others), while the generator only produces the 14 v1 biomes. | The v1 biome set is the 14 biomes of `Biome::ALL` (`crates/content/src/catalog/biomes/overworld_biomes.rs`; R7): the scope asks for about 12 Overworld biomes, and this set is the decision. No biome logic in src changed. Rules whose expected biomes all lie outside the set are removed: `spec_2_5_2_mushroom_fields` (Mushroom Fields, [L517]); `spec_2_5_2_deep_ocean_by_temperature` (deep oceans and Warm Ocean, [L518]); `spec_2_5_3_peaks_biomes` (Jagged Peaks, Stony Peaks, Badlands, [L569] and the peaks slice [L574]); `spec_2_5_3_slope_biomes` (Snowy Slopes, Grove, and the plateau biomes, [L568]; the scan reaches no in-set cell of it); `spec_2_5_4_dripstone_caves` ([L602]); `spec_2_5_4_deep_dark` ([L605]). Rules with some in-set expectations stay, and `check_rule` skips each column whose expected biome is outside `Biome::ALL`. The skipped expectations are: `spec_2_5_2_ocean_by_temperature` (Cold, Lukewarm, and Warm Ocean, [L519]); `spec_2_5_3_basic_middle_table` (Snowy Taiga, Old Growth Spruce Taiga, Flower Forest, Dark Forest, Jungle, [L541-L545]); `spec_2_5_3_variant_middle_table` (Ice Spikes, Snowy Taiga, Dappled Forest, Old Growth Pine Taiga, Sunflower Plains, Old Growth Birch Forest, Sparse Jungle, Bamboo Jungle, [L547-L550]); `spec_2_5_3_plateau_table` (Snowy Taiga, Meadow, Old Growth Spruce Taiga, Pale Garden, Savanna Plateau, Jungle, Badlands, Wooded Badlands, [L553-L557]); `spec_2_5_3_slice_edges` (the plateau and middle-or-badlands cells, [L576], [L583], [L589]); `spec_2_5_3_middle_or_badlands_far_inland` (Badlands, Wooded Badlands, [L562-L564]); `spec_2_5_3_shattered_table` (Windswept Gravelly Hills, Windswept Forest, [L559]); `spec_2_5_3_beach_at_coast` (Snowy Beach, [L566]). |
| R89 | R75 expects cherry, dark oak, pale oak, mangrove, and poplar saplings to grow, but `TreeKind` had no shape for them and `grown_from` returned `None` for those woods. | Five variants added: `TreeKind::Cherry`, `DarkOak`, `PaleOak`, `Mangrove`, and `Poplar`. `grow_tree` grows each from its sapling through `grown_from`, which now returns `TreeKind` (no `Option`), since all ten v1 woods have a tree. The spec's numbers are used where 2.10.2 gives them: Cherry trunk 7 + 0 to 1, crown radius 4 and height 5 [L813]; Dark Oak and Pale Oak trunk 6 + 0 to 2 + 0 to 1 [L812], [L816]; Mangrove trunk 2 + 0 to 1 + 0 to 4, spread radius 3 [L814]; Poplar trunk 7 + 0 to 4, crown height 5 + 0 to 1, crown radius 5 to 8 weighted 5, 5, 1, 1 [L817]. APPROX, as each doc says: Cherry has no branches, corner holes, or hanging leaves; Dark Oak and Pale Oak are one log wide, not a 2 by 2 trunk, with a swamp oak sized crown (radius 3, 3 layers), since [L812] and [L816] give no crown size, and Pale Oak has no Pale Moss or creaking heart; Mangrove has no upward branches or stilt roots, and its crown is 3 layers high; Poplar has no branches or side holes, and each tree takes one of its three colours at random (one draw in three). Each variant has a unit test in `tree_kind.rs` that grows its sapling. `decorate` plants none of the five, since no v1 biome lists them (R7), so generated terrain is unchanged. |
| R90 | C7 asks every named constant to cite a spec line, an architecture section, or a row here. These have no value in the spec, so they are our own tunables or stream indices: `aquifer.rs` `LEVEL_SPREAD`, `LAVA_THRESHOLD`, `BARRIER_WAVELENGTH`, `SPREAD_WAVELENGTH`, `DRAW_EXISTS`, `DRAW_X`, `DRAW_Y`, `DRAW_Z`, `DRAW_LEVEL`; `large_vein.rs` `VEININESS_WAVELENGTH`, `RIDGE_WAVELENGTH`, `GAP_WAVELENGTH`; `noise_router.rs` `PATCH_OCTAVES`, `PATCH_WAVELENGTH`, `FROZEN_WAVELENGTH`; `ore_feature.rs` `BLOB_LENGTH_PER_SIZE`, `BLOB_JITTER`, `BLOB_TILT`; `terrain_shaper.rs` `FAR_INLAND_CONTINENTALNESS` (the spec gives no edge past the far inland row, [L479]); `tests/spec_checks.rs` `SEED`, `SCAN_HALF`, `SCAN_STEP`, `MARGIN`. | Our own values, unchanged, and each doc says "own tunable, R90". Changing one changes generated terrain or, for the test constants, which samples are checked, so a change needs its own row. The spec gives values for the two test tables `BASIC_MIDDLE` and `PLATEAU`, so they cite [L541-L545] and [L553-L557] and stay as they are. |
| R91 | C7 asks every named constant of haiku_player to cite a spec line, an architecture section, or a row here. These have no value in the spec, so they are our own tunables, tolerances, or test fixtures: `body.rs` `GROUND_ACCEL`, `AIR_ACCEL`, `SUPPORT_PROBE`, `TOUCH_INSET`, `CELL_EPS`, and `ZERO_INTENT_SQ`; `effect_instance.rs` `PHASE_PERIOD`; `experience.rs` `PROGRESS_SLACK`; `player.rs` `THROW_SPEED`, `FALL_POINT_SLACK`, and `VICTIM_NAME`; `tests/spec_checks.rs` `FLOOR_Y` and `FLOOR_TOP`; and the test tolerance `EPS` in `active_effects.rs`, `body.rs`, `experience.rs`, and `food_data.rs`. | Our own values, unchanged. Each doc cites this row, since an APPROX note alone is not a citation. Changing a value changes behaviour (the physics, the cycle of periodic effects, the death text, the drop speed), and for the test constants what the tests accept, so a change needs its own row. `PHASE_PERIOD` cited R85, which lists only haiku_world constants; it now cites this row. |
| R92 | Item physics has no spec numbers: hazard damage, drags, ground slide, spawn spread, and the stationary test (8.10.1 gives the behaviour only). | Our own values in `item_entity.rs`, APPROX: 1 hazard damage per tick, drags 0.98 (air), 0.99 (water), 0.95 (lava), ground slide 0.98, spawn spread 0.2 sideways and 0.2 up, stationary below 1e-6 squared speed. |
| R93 | The spec does not say how long a player keeps a thrown item from picking it up again. | The thrower mark ends after 40 ticks (`THROWER_HOLD_TICKS`); the store merges stacks every 40 ticks. |
| R94 | The spec gives no rate for an experience orb drifting to a player. | APPROX: a pull of 0.02 blocks per tick squared within 8 blocks (`ATTRACT_PULL`, `ATTRACT_RADIUS`). |
| R95 | A TNT entity has no owner in v1, so the player-attributed explosion damage type cannot apply. | TNT blasts use the plain `Explosion` damage type with no attacker. |
| R96 | Lightning, falling blocks, and bolt values are not all in the spec: bolt life, the fire rule, pistons, and anvils. | Bolt life 2 ticks (APPROX); fire on the strike cell when it is air (L2011); creepers are charged by a direct strike only and the 15 block detection radius is absent; pistons are absent from the catalog, so no piston bounce; no v1 block hurts entities it lands on (anvils absent), so falling blocks never hurt. |
| R97 | Entity box sizes, eye heights, and the TNT launch spread are not in the spec. | Our own values beside each entity: item 0.25 box, orb 0.5, TNT 0.98, falling block 0.98, arrow 0.5, bolt 1.0; TNT launches up by 0.2 and sideways by up to 0.02 (L2114 gives the rise). |
| R98 | Enchanting is out of v1 (see R6), so its effects on items, orbs, and arrows are absent. | Mending, Power, Punch, Piercing, and Flame change nothing; looting adds nothing. |
| R99 | Conflict: 6.6.2 removes an arrow 1200 ticks after spawning, while 8.10.6 says 1200 ticks after landing. | We follow 8.10.6: a stuck arrow lives `STUCK_LIFE` (1200) ticks from its stick. |
| R100 | The spec gives no path finding, so a mob's goal is reached in a straight line. | APPROX: mobs steer straight at their goal, so a wall stops a mob until the goal moves. Idle, wander, and panic values are our own (`mob_brain.rs`, `mob.rs`). |
| R101 | The spec gives no tick count between a hostile mob's melee hits. | Our own cooldown in `mob.rs` (`MELEE_COOLDOWN`). |
| R102 | The spec gives no skeleton range or strafing values, and no line of sight rule for noticing a target. | APPROX: skeletons notice and shoot with no line of sight check; the back-off, closing, retreat, arrow speed, and strafe values are our own (`mob.rs`). |
| R103 | The spec gives no spider climb speed, neutral light, or chicken egg timer range. | Our own values in `mob.rs`: climb speed, the neutral light level, and the egg timer range. |
| R104 | 3.6 gives `impl ContentCodec for Player` but no record layout and no saved-field list. Spec 11.5 (L5254) lists record contents without the death flag or the hidden effect chain. | Own layout in `player_codec.rs`, big-endian, in code order. Saved: the 3.6 fields except `menu`, `damage_window`, `mining`, `using` (not on the L5254 list). Body: all public fields and params; its private `sprinting`, `sneaking`, `flying` are not saved, since `Player::tick` sets them each tick from saved state. Not saved: `death_reported`, which decode sets to `dead`, so a loaded dead player emits no second `Died` and never needs `last_hurt` (a record written after a killing hit and before the next player tick loses that `Died`, and its drops stay in the record). Effect tags are positions in `StatusEffect::ALL`; a hidden chain is at most 256 deep (amplifiers fall strictly along it, see `absorb`); `elapsed` must be below 300; a repeated effect is refused. |
| R105 | Six APPROX choices in haiku_mobs had no decision row: the use_on rules (shears take the sheep's own loot range for their count, milk replaces the bucket, a creeper's ignition sets its fuse), the chunk blob layout, loaded mobs having no spawn reason, a saved hunt becoming idle, the player's blast push using player knockback, and the absence of the skeleton horse trap (1.5.6). | APPROX, each cited in `crates/mobs/src`: (1) use_on, `entity_store.rs` `apply_use` and `wool_range`: shears roll the count from the sheep's wool loot range; a bucket on a cow is replaced by milk in the hand, or a stack of buckets gives its milk to the ground; flint and steel sets a creeper's fuse to its full length (`Mob::ignite`, `mob.rs`). (2) Chunk blob layout, `entity_store.rs` `encode_chunk` and `entity.rs` `encode`: a big-endian u32 count, then per entity a u8 tag, a u32 age, the kind payload, and the body fields; ids are not written and lightning is left out. (3) `entity_store.rs` `reason`: a mob read from a blob has no spawn reason. (4) A saved hunt is written as an idle goal with no cooldown (`mob_brain.rs` `encode`; R31). (5) `entity_store.rs` `explode_entities`: the player's blast push uses `Player::knockback` with the TNT blast strength and zero resistance. (6) No skeleton horse trap is built (Spec 1.5.6): a strike spawns no horse (`lightning_bolt.rs`). |
| R106 | The spec-check helpers in `crates/save/tests/spec_checks.rs` discarded the result of removing their scratch folders with `let _ =`, and read a file name with `unwrap_or("")`, so a cleanup failure or a missing name stayed silent. | Each removal is a `match`: a missing folder is not an error, any other failure prints the path and the error with `eprintln!`, and `Drop` never panics. A file name that is missing or not UTF-8 fails the test with a reason. |
| R107 | Two spec checks expect the original game's format, which the scope replaces: `spec_11_5_5_level_record_is_gzip_compressed` (spec 11.5.5, L5285: level and player files gzip-compressed) and `spec_11_5_2_region_file_uses_4096_byte_sectors` (spec 11.5.2, L5263: 4,096-byte sectors). | Both checks removed from `crates/save/tests/spec_checks.rs`, with their helpers. v1 uses our own binary format: no compression and no sector layout (section 7, R2, R3). APPROX. |
| R108 | C7 asks every named constant to cite a spec line, an architecture section, or a row here. The haiku_mobs tag keys (`TAG_*` in `entity.rs` and `mob_brain.rs`) and the full-turn helper `FULL_TURN_DEGREES` (`entity_store.rs`) have no spec value: they name record tags and a unit. R85 lists only haiku_world constants. | Structural constants of haiku_mobs (the tag keys and the full-turn helper) fall under the same exemption from the citation rule of C7 as R85. Each one's doc cites this row. Values unchanged. |
| R109 | The chat fade time (L5663) says lines fade "a few seconds" after arrival. The spec gives no value, and its own estimate of about 10 seconds is unverified (L5942). The game needs both values for `ChatLine::alpha` in haiku_game. | Our own values in `chat_line.rs`: 180 ticks opaque, then a fade of 20 ticks to invisible, about 9 seconds and 1 second. Both constants cite this row. |
| R110 | Spec 12.7.3 (L5674) shows a sender name before a say message, but the single-player world stores no display name. | Our own sender name `Player` (`SAY_SENDER` in `command.rs`). |
| R111 | Spec 9.12 (L4270) caps bulk commands but the `give` count limit is not given per command. | Our own `give` count cap of 32,768 (`BULK_MAX` in `command.rs`), the same value as the `fill` block limit of Spec 9.12.7 (L4270). |
| R112 | Architecture section 6 gives light propagation a time budget of 1.5 ms per tick, not a step count. | Our own step count of 2,048 light queue steps per tick (`LIGHT_STEPS_PER_TICK` in `session.rs`), which stands in for that budget. |
| R113 | haiku_game has own values with no spec line: the palette and layout geometry of `screen_layout.rs` (written as R-UI), the notice and suggestion colours and placement, the slot hit size of `ui_frame.rs`, the F3 shortcut text, the relative-coordinate prefix `~` and the `unbound` key token. | Our own values, chosen for the 320 by 240 canvas (L5409) and for legibility; each doc cites this row. The structural bounds (pitch limit, chunk ring, type range) stay under R85. |
| R114 | Spec 9.9 (L5479) says the death buttons wait "a short delay" before they work, with no number (written as R-DEATH). | Our own delay of 20 ticks (`DEATH_DELAY_TICKS` in `screen_layout.rs`), one second. |
| R115 | Spec check triage (`crates/game/tests/spec_checks.rs`): seven 9.13.1 checks failed because `help`, `list`, `tell`, `w`, `msg`, `tm`, `me`, `trigger`, and `version` are not registered. R63 labels them DEFER (help, list, msg, teammsg, me, trigger, version). | DEFER rule, so its checks are removed: `spec_9_13_1_help_lists_and_explains`, `spec_9_13_1_list_players_runs_at_level_0`, `spec_9_13_1_private_message_aliases_tell_and_w`, `spec_9_13_1_team_message_alias_tm`, `spec_9_13_1_emote_me_posts_action_line`, `spec_9_13_1_trigger_command_exists`, and the `version` half of `spec_9_13_1_seed_and_version_at_level_0`. The MUST seed rule (9.13.1 seed, [L4293]) keeps `spec_9_13_1_seed_at_level_0`. |
| R116 | Spec check triage: `spec_12_10_1_multiplayer_bindings` and `spec_12_10_1_miscellaneous_bindings` expected bindings whose feature is not in v1. Friends Screen O (12.3.6) and Social Interactions P (12.3.5) sit in the DEFER row for 12.3.3 to 12.3.9; Advancements L (12.3.3) is DEFER; Toggle Fullscreen F11 is a 12.9.3 video option, DEFER under R63; Toggle Spectator Shader Effects F4 toggles the spectator creeper, spider, and enderman post-processing of 13.6.2, DEFER with the other post-processing; Quick Actions G is named only in the 12.10.1 table, with no feature described. 12.10.1 binds "default bindings whose feature exists", and 3.10 lists the v1 bindings without these keys. | Checks removed for O, P, L, F11, F4, and G: the features are absent in v1, so their keys stay unbound with no `Action` member (the R65 pattern). No coverage row names Quick Actions, so its owner should add a label. The remaining 12.10.1 checks (T, /, F1, F2, F5) stay. |
| R117 | `find_spawn` in `crates/gen/src/generator.rs` searched square rings only out to 256 blocks. About 9.5 percent of seeds (57 of 600 tried) have no dry column that near the origin, so the spec check `spec_1_10_1_blank_seed_world_is_created` failed intermittently. The spec requires a spawn (section 1.10) but gives no search radius. | Our own bound (APPROX): `SPAWN_SEARCH_RADIUS` is 1,024 blocks. The search order is unchanged (square rings outward from the origin, first dry column wins), so every seed that found dry land within 256 keeps its spawn. A seed with no dry column within 1,024 fails through `expect` with the reason `SPAWN_NOT_FOUND`. The 57 seeds that failed at 256 all found dry land by radius 650. |
| R118 | Spec check triage (`crates/game/tests/spec_checks.rs`): `spec_12_10_1_creative_and_spectator_bindings` expected Save Hotbar Activator (C), Load Hotbar Activator (X), and Select On Hotbar (middle mouse). The first two belong to saved hotbars in 12.4.2 (L5543, binding rows L5861 and L5862); the third belongs to the spectator menu in 12.5.12 (L5618, binding row L5864). All three are SHOULD rows (coverage rows for 12.4.2 and 12.5.12), and no `Action` member exists for them. | Deferred for v1: SHOULD waits until the MUST gates pass. The three checks are removed, the test that held only them is replaced by a comment, and the keys stay unbound with no `Action` member (the R65 pattern). |
| R119 | C7 asks every named constant to cite a spec line, an architecture section, or a row here. R85 exempts the structural constants of haiku_world only, and R108 those of haiku_mobs, so the structural constants of haiku_game (variant tables and bounds set by a type or an API) have no exemption. Six `ALL` tables cited R85 in error. | Structural constants of haiku_game are exempt from the citation rule of C7, as R85 and R108 exempt the other crates. The exempt names, by file: `ALL` in `action.rs`, `key.rs`, `kill_target.rs`, `time_query.rs`, `xp_op.rs`, and `xp_unit.rs`; `NEIGHBOUR_RADIUS` in `session.rs`; and `DURATION_MAX_TICKS` in `command.rs`. Each one's doc cites this row. Values unchanged. |
| R120 | Seven own render tunables in `camera.rs` have no spec line and no row. Their docs said "Decision row requested (architecture section 8)", but section 8 gives the pipeline order only and no row existed: `HURT_TILT_DEGREES` (the hurt roll at a full flash), `SPRINT_FOV_DEGREES` and `FLIGHT_FOV_DEGREES` (field widening), `BOB_HEIGHT_BLOCKS`, `BOB_CYCLE_BLOCKS`, and `BOB_FULL_SPEED` (view bob), and `FAR_SPAN_FACTOR` (far plane). | Our own values, unchanged, one row for these camera tunables. APPROX: the spec names these settings (L5975 and L5978) but gives no tuning values. Each doc says it is an own tunable and cites R120. |
| R121 | Three constants with no spec line: `EPS` in `fill_triangle` (`entity_model.rs`), the slack of the edge tests; `CENTRE` in the rasterizer tests (`rasterizer.rs`), the pixel index of the centre of a 16 by 16 framebuffer; and `PNG_SIGNATURE` in the screenshot tests (`screenshot.rs`), the eight bytes that open every PNG file. `PNG_SIGNATURE` is the PNG file format, an external standard: PNG Specification version 1.2 (W3C, 2003), section 5.2, also ISO/IEC 15948. | Own values, unchanged. `EPS` (-1e-9) is our own tolerance: a pixel whose weight is at least that far below zero is kept, so shared edges leave no gap. `CENTRE` is our own test fixture index (8 times 16 plus 8). `PNG_SIGNATURE` is the external standard's value (137 80 78 71 13 10 26 10), which the writer test checks. Each doc cites this row. |
| R122 | R21 covers only our own palette, but six render layout and art constants cite it: `OFFHAND_SIDE`, `BLINK_PERIOD`, and `CHAT_RISE` in `hud.rs`, `SLOT_SIDE` in `gui_painter.rs`, and `STAR_COUNT` and `SUN_RADIUS_DEG` in `sky_renderer.rs`. They are own sizes, offsets, blink periods, a star count, and a disc radius. | Own values, unchanged, one row for the render crate's layout and art tunables, including `TILES_PER_ROW` (`texture_atlas.rs`), the sheet width in tiles. R21 stays for the palette colours. APPROX: their docs cite no spec line. Each doc says it is an own layout or own art value and cites R122. |
| R123 | C7 asks every named constant to cite a spec line, an architecture section, or a row here. R85 names only haiku_world and haiku_content, R108 haiku_mobs, and R119 haiku_game, so the structural constants of haiku_render (variant and index tables, bit layouts, unit helpers, and bounds set by a type) have no exemption, yet R85 is cited for them. | Structural constants of haiku_render are exempt from the citation rule of C7, as R85, R108, and R119 exempt the other crates. The exempt names, by file: `ATTRS`, `CORNER`, `MAX_CLIP_CORNERS`, `CHANNEL_MAX`, and `HALF_TURN_DEGREES` in `rasterizer.rs`; `HALF_TURN_DEGREES` and `FULL_TURN_DEGREES` in `camera.rs`; `PAT_PLAIN`, `PAT_GRAIN`, `PAT_RINGS`, `PAT_SPOTS`, `PAT_HOLES`, `PAT_PANE`, `PAT_WAVE`, `PAT_BLADE`, `PAT_BRICK`, and `PAT_GRASS_EDGE`, `OPAQUE`, and `CHANNEL_BITS` in `texture_atlas.rs`; `ROLE_SIDE`, `ROLE_TOP`, `ROLE_BOTTOM`, and `ROLES_PER_BLOCK` in `texture_id.rs`; `SAMPLES`, `CROSS_PLANES`, `CROSS_UV`, `QUAD_FRONT`, `QUAD_BACK`, `CROSS_SIDES`, and `FACE_CORNERS` in `mesh_builder.rs`; `FACES`, `EDGES`, and `FRACTION_DIVISOR` in `entity_model.rs`; `FRACTION_DIVISOR` in `sky_renderer.rs`; `BYTE_MAX` and `BOX_CORNERS` in `renderer.rs`; `BYTE_MAX` in `light_map.rs`; `CORNERS` in `section_mesh.rs`; and `CELLS` in `section_snapshot.rs`. Each one's doc cites this row. `COLUMN_SEED` is not structural: it is our own seed and cites R127, with `KEY_X` and `KEY_Z`. Values unchanged. |
| R124 | C7 asks every named constant to cite a spec line, an architecture section, or a row here. R85 covers haiku_world only, so the direction and face tables of haiku_gen have no exemption, yet `HORIZONTAL` (`plant_patch.rs`) and `FACES` (`tree_kind.rs`) cite R85 as structural. | The direction and face tables of haiku_gen are structural constants, exempt from the citation rule of C7 as R85 exempts those of haiku_world. The exempt names: `HORIZONTAL` in `plant_patch.rs` and `FACES` in `tree_kind.rs`. Each one's doc cites this row. Values unchanged. |
| R125 | C7 asks every named constant to cite a spec line, an architecture section, or a row here. `SURFACE_AMPLITUDES` (`surface_builder.rs`) cited L460, but L460 gives only the octave count of the surface noises (three octaves, first 2^6) and the spec gives no amplitude for any octave. | The three amplitudes 1.0, 0.5, and 0.25 are our own tunables (APPROX), since the spec gives none. `SURFACE_AMPLITUDES` cites this row, and its doc keeps L460 for the octave count. Values unchanged. |
| R126 | The spec gives no look limit. Spec 12.9.4 [L5802] gives the look speed only, and no line bounds the player's pitch. R113 does not cover the pitch limit. | APPROX: the pitch is clamped to plus or minus 90 degrees (`PITCH_LIMIT` in `game.rs`), so the view stops at straight up and straight down. Our own value; the doc cites this row. |
| R127 | C7 asks every named constant to cite a spec line, an architecture section, or a row here. `COLUMN_SEED` (`mesh_builder.rs`) is the seed mixed into the per-column colour noise, and `KEY_X` and `KEY_Z` (`sky_renderer.rs`) are the hash multipliers of the cloud cell key. The spec gives no value for any of them: they are seeds and multipliers we chose. R123 cited `COLUMN_SEED` as structural, but a value we chose is not a fixed fact of a type or a format. | Own values, unchanged, one row for these seeds and multipliers. Changing one changes the rendered colour noise or the cloud pattern, so a change needs its own row. Each doc says "own value, R127" and cites this row. |
| R128 | C6 requires a panic with a message for each broken internal invariant, and the text of such a message is ours, with no spec value. `EYE_CHUNK_MESSAGE` (`renderer.rs`) is the panic text for a frame drawn while the eye's chunk is not loaded, an invariant of the chunk loading in architecture section 5, step 2. | Own text, unchanged. The message states the invariant, so a broken one names itself. Its doc says "Own text, R128" and cites this row. |
| R129 | C7 asks every named constant to cite a spec line, an architecture section, or a row here. Sections 3.11 and 9 give no value for the window size, the redraw rate, the FPS span, the wheel notch, the background, the title, the screenshot size and waits, or the bench seed. Their docs said only "our choice" or "ours". `TITLE`, `START_WIDTH`, `START_HEIGHT`, `BACKGROUND`, `FRAME_INTERVAL`, `FPS_SPAN`, and `PIXELS_PER_NOTCH` (`app.rs`); `DEFAULT_SHOT_WIDTH`, `DEFAULT_SHOT_HEIGHT`, `MAX_SHOT_TICKS`, `MAX_SHOT_DRAWS`, `SHOT_POLL`, and `BENCH_DEFAULT_SEED` (`headless.rs`). | Own values, unchanged, one row for the haiku_craft tunables: a 854 by 480 start window and default screenshot, redraws about 60 per second, a one-second FPS span, 40 pixels per wheel notch, a black background, a screenshot wait of 12,000 ticks and 600 draws polled every 2 ms, bench seed 1, and the window title. APPROX: sections 3.11 and 9 give none of them. Each doc says "Own value, R129" or "Own text, R129" and cites this row. |
| R130 | Sections 3.11 and 9 list the command line without `--help`, and a request named `--simulate 20` as the headless smoke run. Section 9 names the smoke runs with `--headless --world` and `--ticks`, and `--simulate` is in neither section. | `--help` is an own addition (`CliMode::Help`): it prints the usage text and exits 0, and `HELP_FLAG` cites this row. `--simulate` is not added, since C8 allows no feature outside the contract. The section 9 smoke runs stand: `--headless --world <tmp> --seed 1 --ticks 2400` exits 0 on create and again on reopen, and `--screenshot <tmp>/shot.png --seed 1` writes an 854 by 480 PNG. |
| R131 | Some task briefs list haiku_items, haiku_mobs, and haiku_save as dependencies of haiku_craft. The crate graph row of section 2 lists core, content, world, gen, player, game, render, winit 0.30, and softbuffer 0.4, and the app imports nothing from the other three. | The manifest follows section 2. The three `use <dep> as _;` lines of `main.rs` go, as R33 says for a dependency with a real import: `app.rs` imports winit and softbuffer, `ui_bridge.rs` imports haiku_player. |
| R132 | C7 asks every named constant to cite a spec line, an architecture section, or a row here. The test-only constants `USAGE` (the usage line of the `coord_arg.rs` tests) and `EPS` (the float tolerance of `tests/spec_checks.rs`) have no spec value. | Test-only fixtures and tolerances are our own values, not spec facts. Each one's doc cites this row. Values unchanged. |
| R133 | C7 asks every named constant to cite a spec line, an architecture section, or a row here. The spec gives no command-line flag names, so the flag constants and their value lists in `crates/app/src/cli.rs` have no spec value: `USAGE`, `HEADLESS_FLAG`, `WORLD_FLAG`, `SEED_FLAG`, `TICKS_FLAG`, `SCREENSHOT_FLAG`, `SIZE_FLAG`, `TIME_FLAG`, `GEN_BENCH_FLAG`, `SWITCH_FLAGS`, `VALUE_FLAGS`, `MODE_FLAGS`, and `SIZE_EXPECTED` (the size text the usage error names). | Our own command-line values: the flag names, the usage text, the switch, value, and mode lists, and the size text. Sections 3.11 and 9 of this document define them. `HELP_FLAG` keeps its own row, R130. Each one's doc cites this row. Values unchanged. |
| R134 | Players at 1080p and below saw a laggy frame at full render scale, the trigger R22 names. | Default `render_scale` is 2 at every window size: the frame has a quarter of the pixels and is scaled up. Players can set 1 in options. Our own default, not a spec value. |
| R135 | The CPU rasterizer draws the sky, terrain, entities, and fog per pixel on one core. Measured in the screenshot world at 1080p, one world draw takes 311 ms on the CPU and 7.3 ms on the GPU, so the window is unplayable on the CPU. | The window draws the world on the GPU with wgpu 30 over Vulkan. The frame goes to an offscreen target at frame size and is read back into the CPU framebuffer, so the HUD, the screens, and the softbuffer presentation are unchanged. The window needs a GPU adapter: when none is found it reports an error and does not start, with no silent CPU fallback. The headless modes stay on the CPU. `--screenshot` takes the switch `--gpu` to draw on the GPU; `GPU_FLAG` cites this row. |
| R136 | The GPU needs positions it can store exactly, and a depth buffer that keeps precision at distance. | Positions reach the shaders relative to the eye, in single precision, with a per-draw offset per section; the view matrix is a rotation. Depth is reversed: a point at view depth z lands at near / z, the buffer clears to 0, and the test is Greater. Clouds write their depth in the sky shader. The overlay lines move each vertex 0.003 blocks toward the eye along its ray (`LINE_NUDGE`, own value), so an outline on a block face passes the depth test. |
| R137 | The GPU must reproduce the CPU per-pixel rules. | The shaders follow the CPU steps: nearest texel from the sheet, tint on tinted tiles, the light map at the vertex light levels sampled linearly (texel centres at level + 0.5 reproduce `LightMap::sample`), the face shade, the chunk fade toward the overworld sky colour, and the distance fog (cylinder and environment ramps). The fog reaches terrain and entities but not the hand or the overlay lines, as on the CPU. The 64-bit cloud hash is `mix64` on u32 pairs, tested against `haiku_core::mix64`. Known differences: a translucent texel takes the fog before its blend (the CPU fogs after); the outline lines differ by a pixel along their diagonals; one cloud cell of the screenshot scene at pixel (180, 8) shows on the GPU and not the CPU, not yet traced; the screen effects (freezing, sleep, nausea) still run on the CPU after the readback; the `triangles` statistic counts recorded triangles, not the ones left after clipping. |
| R138 | The CPU sky projects the sun, moon, and stars as if the eye sat at the origin, so with the eye elsewhere they land in the wrong place. | `draw_stars` and `draw_disc` pass `cam.eye + direction` to `project`, which subtracts the eye. The GPU sky already uses the true direction. Our own correction; the spec places the celestial bodies by direction. |
| R139 | The loading screen of a new world closed once the chunk under the player was generated, so the player had control while the terrain around was still being meshed. | The loading screen closes once every chunk within render distance is generated (`Full`) and every section in range has its current mesh, with nothing pending. Until then its status reads "Building terrain...". The renderer forgets the previous world's meshes when the game opens a new one. Our own gate and text, not a spec value. Known: after the screen closes, the outer ring keeps generating, and edge sections re-mesh for minutes; the gate does not cover that. |
| R140 | Holding the attack button to mine played one arm swing and then stopped: the swing restarted only on a press, and the renderer draws a swing over 6 ticks. | While the button is held and a block is being mined, the swing restarts every `MINING_SWING_TICKS` (6) ticks, so the arm keeps swinging. Own value, not a spec value; the renderer's `HAND_SWING_TICKS` is also 6. Mining itself is unchanged. |
| R141 | Right-clicking with a block in hand placed nothing and used nothing. Block items carry `ItemUse::Place`, and the held-item rule had no arm for it, so the use fell through to "no effect". | The rule places the block named by the item's `places` against the clicked face, through the same `place_against` the buckets use, and uses one item unless materials are infinite. Known gap: the placement passes yaw and pitch of 0, so blocks whose orientation depends on the look (stairs, slabs) face a fixed way until the orientation rule is written. |
| R142 | Walking and flying went the wrong way once the view was turned: the player turned the input by the yaw, and then the body turned it by the yaw again, so the walk ran at twice the yaw. Facing north hid it; turned by 90 degrees, forward walked backwards. | `apply_movement` passes the input in the body's own frame (strafe on x, forward on z, jump or sneak on y when flying), and the body turns it once in `intent`. Tests in `crates/game/tests/input_path.rs` walk at eight yaws, strafe, and check that a mouse move right turns the view right. |
| R143 | The loading screen of a world that is meshing gave no sign of progress, so a long load looked hung. | The loading screen shows a bar under its status line: the share of the sections the render distance needs that have their current mesh. The denominator is the full render-distance square of chunks times the sections of one column, so the bar does not jump back when a chunk loads. The bar's size and colours are our own values. |
| R144 | Water was invisible: the mesher had no arm for the fluid model, so water and lava produced no geometry. The same empty arm also skips the slab, stair, fence, torch, bed, chest, and other models, so those are invisible too. | Fluids are meshed as full cubes into the translucent layer, which the cube rule already does for the block's render layer, so faces against water or solid stone are hidden. The surface sits at the top of the cell, not at the fluid level (APPROX). The other models stay unmeshed for now and need their own rows before they show. |
| R145 | The terrain was spiky, not hilly: the surface changed about 3 blocks per block, and a quarter to a third of the steps were 4 blocks or more (seeds 2 to 4). The fine 3D base noise had its first octave 4 blocks wide, so its shift of the surface was steep at that scale. | The base noise's first-octave wavelength is 8 (`BASE_WAVELENGTH`), which is about 32 blocks across and 64 blocks up.  APPROX: the spec gives the scale and factor of the base noise but not this octave mapping. The base noise has two octaves, not four: with four, the finer octaves made a busy foreground of 1 and 2 block steps. With two, seeds 2 to 5 average 0.28 to 0.39 blocks per step, with the largest step 2 to 5 blocks and the heights from about 61 to 100. The jagged mountain tops (spec 2.3.1) are unchanged and still read as spikes at distance. Covered by `crates/gen/tests/terrain_shape.rs`. |
| R146 | The player spawned underground. The spawn search picked a column from the simplified surface, which leaves out the fine 3D base noise, so the real terrain could stand several blocks above the spawn. Measured: seed 1 started with its feet in stone, and seed 6 started 10 blocks under the real surface. | A column is still a candidate only when its simplified surface is above sea level, but then the generated terrain decides: the spawn is the real top solid block, which must be dry land above sea level, with two blocks of air above it. The search generates the chunks it checks. Own rule; the spec does not say how the spawn is chosen. Seed 1 now spawns about 250 blocks from the origin, because the land nearest the origin is ocean. Covered by `spawn_stands_on_dry_ground_for_several_seeds`. |
| R147 | The procedural tiles were per-texel white noise, so every texture looked like static, and the patterns did not match their blocks. | The patterns use smooth value noise that tiles without seams, with a fine layer on top. Blotches shape stone, dirt, and planks; clusters shape ores and leaf holes; the rings of a log end wobble; the grass top has a ragged edge. Own art; the constants are ours (R21). |
| R148 | Block icons in the hotbar and inventory were flat isometric cubes in one colour per name, so they did not show the blocks' textures. | A block icon draws the block's own atlas tiles on its three visible faces (top, north, and east), darkened by the face shade. Tiles that are biome-tinted get the fixed grass green `GRASS_ICON_TINT`, since icons have no biome. Item icons that are not blocks stay flat discs. |
| R149 | Only the built-in tiles exist, so no resource pack (spec 11.7) could replace a block's look. | A pack is a folder. Its block textures are read from `assets/minecraft/textures/block/` only; other namespaces are not read. `<block>_top.png`, `<block>_side.png`, and `<block>_bottom.png` replace those face roles, and `<block>.png` replaces every role that has no file of its own. A texture is a square of 16 times a power of two, up to 512 wide, averaged down to 16 by 16 texels (a 32 by 32 texture averages each 2 by 2 block, per channel and not premultiplied, so semi-transparent edges can darken). A texture that is a strip of square frames uses its first frame. A texture of any other shape, or one that does not decode, stops the load and names its file. Files that name no block are counted, not used. APPROX: the spec names the parts of a pack (11.7) but not these paths; they follow the layout of the Faithful 32x pack, so that pack needs no edits. Measured with that pack: 954 of 1617 tiles replaced, 910 files name no block. The pack's own alpha is used, so an opaque pack water texture gives opaque water; not checked against the pack. Covered by `texture_pack.rs`, `texture_pack_image.rs`, `texture_pack_source.rs`, and `texture_atlas.rs`. |
| R150 | Nothing names a resource pack, and the screenshot runs in a fresh folder that never reads the options file. | Superseded in part by R195: the options key is now `resource_packs`, a list. The old single-folder form `resource_pack=<folder>` still loads, as a one-pack stack. Earlier text: `resource_pack=<folder>` in the options file, read by `Settings`; empty means the built-in tiles. A relative folder is taken from the game folder. `--resource-pack <folder>` names one for a screenshot, relative to the working directory. Own choice; the pack screen of 12.9.7 is not built. The app loads the pack before the window opens, so a bad pack stops the start with its error. Covered by the settings round-trip test and the CLI tests. |
| R151 | Dropped items were hard to pick up: an item had to overlap the player's box exactly, so a stack one block away stayed on the ground. | An item is picked up when it touches the player's box grown by 1 block to each side and 0.5 up and down (`PICKUP_REACH_SIDE`, `PICKUP_REACH_UP`), once its pickup delay is over. Own choice: the spec gives no pickup reach (8.10.1 gives the delay and the thrower hold only). Covered by `a_stick_a_block_away_is_picked_up` and `a_stick_past_the_reach_is_left_on_the_ground` in `item_entity.rs`. |
| R152 | Tools and other non-block items showed as flat discs in the hotbar and inventory, so a pickaxe looked like a circle. | When the texture pack has `assets/minecraft/textures/item/<item>.png`, the item's 16 by 16 sprite is drawn in its icon, with its holes left open. The sprites are kept by item id in the atlas and are not uploaded to the GPU. Items the pack does not name keep the disc. Own layout, as R149: the spec gives no item texture paths. Measured with the Faithful 32x pack: 194 sprites, including all 35 pickaxe, axe, shovel, hoe, and sword names; 637 item files name nothing. Covered by `a_pack_sprite_is_drawn_in_the_item_icon` and `an_item_file_becomes_the_items_sprite`. Dropped items and the item in hand still draw as coloured boxes. |
| R153 | The view shook while walking on flat ground. The bob's phase was the absolute feet position projected onto the heading, so a small turn or wobble of the heading far from the origin shifted the phase by many cycles per tick. | The bob's phase is the distance walked on the ground: `Player.walked` grows by the horizontal distance of each tick spent on the ground, and the camera interpolates it with `walked_prev`. The amplitude and cycle are unchanged (R120). Covered by `walking_adds_the_distance_walked_for_the_bob` and `bob_depends_on_the_distance_walked_not_the_heading`. Sprint was measured, not changed: on flat ground the sprint test covers 1.30 times the walking distance (0.286 against 0.220 blocks a tick; walking is about 4.4 blocks a second, the spec's about 4.3). The spec's walk and sprint figures are at lines 4048 and 4049. |
| R154 | Maximising the window made the game run at about 2 fps in dev builds. | The frame loop walks every pixel of the window several times (the GPU readback, the conversion to the CPU framebuffer, the present), and dev builds ran those loops unoptimised. Measured at 2560 by 1440, render scale 1, render distance 6: debug `draw_world` 220 ms and `present` 138 ms; with `[profile.dev]` at opt-level 1 and dependencies at 3, 26 ms and 3 ms. Release: 60 ms and 3 ms at scale 1, 17 ms at scale 2. The GPU wait is about 30 ms at this size whatever the scene, since skipping the sky and terrain passes still left 35 ms, so scale 1 stays slow on a large window. Own choice; the spec has no frame budget. |
| R155 | A block showed no sign of being broken, so the player could not see the progress of mining. | The pack's `destroy_stage_0` to `destroy_stage_9` (block folder) are the ten stages a block shows, picked by `MiningState::crack_stage`. Each stage is an atlas tile after the block tiles. Without a pack a procedural crack pattern is used (`CRACK_SHARE`, own art). The overlay is a box 0.002 blocks around the mined block, with the stage on every face, drawn over the terrain (R156). APPROX: the spec does not give these file names; they follow the pack. Covered by `each_destroy_stage_covers_more_of_the_tile`. |
| R156 | The held item and dropped items were coloured boxes, so a pickaxe in the hand or on the ground looked like a box. | Textured geometry (`TexturedBatch`, world-space triangles) is drawn over the sections with the terrain cutout pipeline on the GPU, and with the same texel shading on the CPU. A held block is a box with its face tiles. A held item with a sprite is a flat sprite on the front of the arm, placed by hand and matched to where the arm projects (own numbers). A dropped block is a spinning textured cube, and a dropped item with a sprite a spinning sprite. Items without a tile keep the flat box or cube. Light comes from the cell, and an unloaded cell is dark. A dropped sprite spins, so it is edge-on to the viewer at times. Covered by `a_box_is_twelve_triangles_with_one_tile_per_face`, `a_quad_in_front_of_the_camera_covers_the_centre_pixel`, `each_corner_is_one_terrain_vertex_relative_to_the_eye`, and `a_turned_point_keeps_its_height_and_distance`. |
| R157 | The atlas had one tile per block face and no room for the stages or the item sprites. | Tiles after the block tiles: the ten destroy stages, then one tile per item whose sprite the pack gives (`item_tile`). The GUI icons read the same tiles, so the hotbar and the held item use one copy of each sprite. Tile count is block tiles plus 10 plus the sprites. Covered by `atlas_has_one_tile_per_block_and_role` and `a_pack_sprite_is_drawn_in_the_item_icon`. |
| R158 | A held item still showed the arm, and a tool was held as a flat box or a flat sprite, which does not look like a tool in a hand. | Holding any item hides the arm: the arm box is drawn only with an empty hand. A tool with a sprite is drawn as a handheld sprite, mirrored so its handle sits at the bottom right of the view and its head points up and away (`HELD_TOOL_SPRITE`). Other sprites face the viewer. Own placement, set from screenshots at 1280 by 720. Covered by `a_cube_and_a_sprite_are_different_shapes`. Superseded for sprites by R161; the code for it was removed. |
| R159 | Opening a furnace crashed the game. The furnace screen asserted that a furnace block entity sat at the block, and nothing creates one when a furnace is placed, so a placed furnace panicked on opening. Chests had the same assert. | Opening a chest or furnace with no block entity adds an empty one (27 slots for a chest, the station's own furnace for a furnace) before its screen opens. Own rule. A chest or furnace from before block entities existed gets the same treatment. The asserts are gone from the open path. Covered by `opening_a_furnace_with_no_entity_adds_an_empty_one` and `opening_a_chest_with_no_entity_adds_an_empty_one`. |
| R160 | Maximising the window made the game very slow. Each frame is read back from the GPU to the CPU, and at 4K that readback took about 50 ms against 4.6 ms for the GPU frame itself, with a further 25 ms to convert the pixels in an optimised dev build. | The internal frame is capped at 2,100,000 pixels (`MAX_FRAME_PIXELS`). A larger window renders at the next whole scale that fits: 2560 by 1440 uses 1280 by 720, and 3840 by 2160 uses 1920 by 1080. A window of 1920 by 1080 or smaller keeps the requested scale. Own budget. The real fix is to present from the GPU, which avoids the readback; that is not done yet. Covered by `frame_is_the_window_over_the_render_scale`. |
| R161 | Held tools and dropped items were flat sprites, so a pickaxe in the hand had no depth and looked like a sheet of paper. | Each sprite item is extruded into a solid one texel thick (`ItemModel`, built once per item in the atlas): a front and a back face, and a side face wherever the texture has an edge. A held item uses the spec's first-person display for flat items, which handheld tools use too: rotated (0, -90, 25), translated (1.13, 3.2, 1.13) sixteenths, scale 0.68 (spec 13.2.5, lines 6119 to 6121), about a hand anchor of (0.44, -0.36, 0.72) in view space (own placement). A tool was mirrored, so its handle sat at the bottom right; R164 removes the mirror and sets the anchor (0.52, -0.55, 0.72). A held item swings with the arm, which is the attack or mining swing. A dropped item uses the ground display (scale 0.5, lifted 2 sixteenths, spec 13.2.5 line 6120) and spins. Covered by `a_single_solid_texel_is_a_thin_box`, `a_two_by_two_block_has_one_side_per_outer_edge`, `the_model_stays_inside_the_sprite_and_its_thickness`, `the_identity_pose_keeps_a_point`, and `a_quarter_turn_about_y_moves_x_to_minus_z`. |
| R162 | The inventory showed the player as one flat colour, so it did not look like the player. | The player's skin is fetched from Mojang's servers for the user name in the options (`skin_user=`, default empty, which keeps the plain colours). The profile id comes from `api.mojang.com`, the skin address from `sessionserver.mojang.com` (a base64 `textures` value), and the PNG over HTTPS from `textures.minecraft.net`; the address must be on that host. The requests carry only the chosen name and the generic agent `haiku-craft`. The PNG is kept in `skins/<name>.png` in the game folder, so a later start makes no request; delete the file to fetch again. Only 64 by 64 skins are read. The skin is drawn over the preview model with the box layout of the skin format (`skin_region.rs`, `skin_faces.rs`): six boxes, each with a base and an outer layer drawn half a texel outside it (`draw_preview_skin`). A failed fetch prints its reason and keeps the plain colours. The new dependencies, the only ones added for this, are `ureq` for HTTPS, `serde_json` for the server answers, and `base64` for the textures value. Covered by `a_user_name_is_letters_digits_and_underscores`, `the_skin_address_is_read_and_moved_to_https`, `a_cached_skin_is_read_without_a_request`, `a_skin_paints_the_preview_in_its_own_colours`, and `a_skin_triangle_paints_the_texel_it_samples`. The layout was checked by eye on a 240 by 180 preview of the user's skin; the left and right of the body were not checked closely. |
| R163 | Worn armour did not show on the inventory model. | Worn armour is drawn over the preview as boxes around the body parts (`armour_parts`): a helmet over the head, a chestplate over the body and arms, leggings over the legs, and boots over the lowest four texels of the legs. The helmet and leggings stand off the body by one texel; the chestplate and boots stand off by one and a half, so that their faces do not share a plane with the leggings they meet at the hips and the boots (own art). Each piece takes the colour of its material (own art: leather brown, copper, chainmail grey, iron, gold, diamond, turtle shell, netherite). The armour is drawn in the inventory only; the world model is unchanged. Covered by `worn_iron_armour_covers_the_body_in_grey`. |
| R164 | A held tool was mirrored (R161), so its handle sat at the bottom right. The user's reference clip (`tmp/tool_usage.mp4`) shows the head at the upper right with its point to the left, and the handle running down to the left of the view. | The mirror is removed. Spec 13.2.5 gives no mirror for the first-person right hand, and the unmirrored sprite matches the clip. The model is not centred before its display turn. The hand anchor is (0.52, -0.55, 0.72) in view space, set by matching the point and the head top against frames of the clip at 1920 by 1080: the point sits at about 0.75 across and 0.6 down the frame, against 0.76 and 0.66 in the clip. Own placement; it supersedes the mirror and the anchor of R161. Not matched: the swing. In the clip the tool sweeps toward the middle of the view on a hit, and ours turns about the arm pivot where it is. Checked by screenshots of the GPU path; no unit test pins the placement. |
| R165 | Four player-visible faults in one place. The health and hunger icons were drawn with colours that had no alpha byte, so the blend treated them as fully transparent and nothing showed. A change of GUI scale moved the buttons on screen, but the clicks were still hit-tested against the canvas of the last window resize, so buttons stopped working. The screenshot path also drew no HUD. | The HUD sprite draws each texel opaque (`OPAQUE`), so the hearts, hunger, armour, and bubble icons show. The game no longer stores the canvas: it keeps the framebuffer size and works out the canvas from the GUI scale the settings give now (`canvas()`), the same canvas the frame is drawn on, so a click always hits the button drawn there. Screenshots draw the HUD as the window does. Covered by `a_click_presses_the_button_drawn_at_the_new_gui_scale` (the mutation that ignores the scale fails it). |
| R166 | Dying after a far teleport crashed on respawn: the spawn columns were not loaded, so the safe-spot search hit its `expect`. The loaded chunks follow the player, so a teleport leaves the spawn area out of them. | A respawn waits until the chunks it reads are `Full`: the 3 by 3 chunks around the world spawn, and around the bed when one is set. While it waits, a ring of 7 by 7 chunks stays loaded and requested, because a chunk becomes `Full` only after its neighbours are decorated, which needs a further ring. The death screen stays open meanwhile, since the player is still dead. Own design; the spec gives no loading rule. Covered by `a_respawn_after_a_far_teleport_waits_for_the_spawn_area`, which fails with the same panic when the wait is removed. |
| R167 | Torches were invisible in the world, drawn as cubes in hand and on the ground, and drawn as an orange square in the icons. | A standing torch is drawn as the crossed planes that plants use, so the pack's torch texture shows its stick and flame. A wall torch is a stick leaning out from its wall (base 0.3 blocks out, leaning 22.5 degrees as it rises), drawn as two crossed planes like a standing torch (own placement). A wall torch uses the texture of its standing torch, since the pack has none for the wall form. A block that is not a cube, such as a torch, is held, dropped, and shown in the icons as its item sprite; with no pack sprite, its block texture is used (`block_sprite`). Covered by `a_torch_is_meshed_as_two_planes_in_the_cutout_layer` and `a_wall_torch_is_one_quad_on_its_wall_in_the_cutout_layer`. Without a pack the torch texture is a plain orange square, so torches are still plain there. |
| R168 | Right click used only the main hand, so a block held in the off hand could not be placed. | Right click tries the main hand first and the off hand when the main hand does not apply. The spec does not say which hand comes first; this is own choice. Covered by `right_click_places_a_block_held_in_the_off_hand`, which fails when only the main hand is tried. |
| R169 | The inventory model only looked up, whatever the pointer did. The screen layout already gives the pointer as an offset from the rectangle's centre, but `player_preview` subtracted the centre again, so the offset was always clamped to the same extreme. | The offset is only scaled by the span (`PREVIEW_SPAN`), so the head tilts and the model turns with the pointer. The yaw sign is checked by eye only. Covered by no test; the look was rendered at four pointer positions with the preview example. |
| R170 | Worn armour was not drawn on the third-person player (F5). | `draw_player` draws the worn armour over the same body parts, so it swings with the body. Superseded by R173: the armour is textured now. Covered by no test; checked by a screenshot in third person on land. |
| R171 | With a block close to the eye, the terrain hid the held tool. The eye sees the wall, which is nearer than the hand, and the hand was drawn with the world's depth. | The hand is drawn into its own framebuffer, cleared first, and composited over the finished frame where it covers pixels, so no block hides it. The GPU path reads the frame back before the hand is drawn, and the HUD is drawn after it. Own choice, as Minecraft draws the hand with a cleared depth. Covered by no test; checked by a screenshot with a wall one block ahead. |
| R172 | The inventory armour was flat grey boxes that looked awful, and the chestplate's arms fought the body for depth. The resource packs in use carry no armour textures. | Each armour material has a procedural texture in the skin's layout (`armour_texture.rs`): the base colour, a lit top and left edge, a shadowed bottom and right edge, and a soft noise over 2 by 2 texels. The inventory draws the worn armour with it, over the skin. The chestplate's arms stand 2 texels off the arms (`ARM_GROW`), in front of the body, so the faces do not share a plane. The preview camera is 4.0 blocks away (was 3.6) so the helmet fits. Own art throughout. Covered by `the_bottom_edge_is_darker_than_the_top_edge` and `texels_outside_the_boxes_are_transparent`. |
| R173 | The third-person model was a grey mannequin: the body was 0.55 blocks tall against a skin laid out with 12 texels of body, the limbs were off, and the skin was never drawn on it. | The model is laid out in texels: one texel is 1.8 divided by 32 blocks, so the 32 texels of the height are the player's height and the skin sits on the body at its own scale. Each visible texel of the skin, and of the armour texture, is one flat quad with the light of its face, so the world model and the inventory preview share one path (`draw_model`) and the textured preview path was removed. The 'texel quads' cost about 8000 triangles for a player with armour, which is acceptable for one player. Own design; the spec gives no model layout. Covered by `a_third_person_player_wears_its_skin`, `worn_armour_shows_on_the_third_person_model`, and `the_model_is_as_tall_as_the_player`. Checked on screenshots from behind; the front and the bare skin were not yet checked. |
| R174 | The inventory had only single clicks: no Shift click, no double click, no dragging, and Q always dropped one item. | Shift and Control are tracked. A left press with Shift moves the stack under the cursor to the other side and starts a quick drag, which moves each slot the cursor crosses. A press with nothing carried picks up (left takes the stack, right takes half). With a stack carried, a press starts a drag: released on one slot it places as before, over several slots a left drag spreads the stack evenly and a right drag deposits one item in each. A second left press on the slot just picked up, while carrying, gathers the matching stacks (double click; the window is 10 ticks, own choice). Q drops one item, Control-Q drops the whole stack, and a click outside the window drops the carried stack. The slots of a drag are marked in the window. The item rules are the existing menu actions (`ClickAction`). Covered by `shift_click_moves_a_stack_to_the_other_side`, `a_left_drag_spreads_the_carried_stack_evenly`, `a_right_drag_deposits_one_item_in_each_slot`, `a_double_click_gathers_the_matching_stacks`, `ctrl_q_drops_the_whole_stack_under_the_cursor`, and `a_click_outside_the_window_drops_the_carried_stack`; the first three fail when the drag or the Shift state is broken. The drag highlight is not tested and was not checked on screen. |
| R175 | The third-person head tilted against the look, because the body's pitch (positive looking down) was passed to the head with the wrong sign and the head's argument is positive looking up. The head also used the pitch without interpolating it with the partial tick, unlike the camera. The camera could also clip the head when a wall was close, since it stopped short of the wall by the near plane only. | The head's argument is `-pitch`, interpolated with the partial tick (`draw_player`), so a look down nods the head forward. The camera stops short of the first block on its ray by the near plane plus `MODEL_CLEARANCE` (0.25 blocks, the head's depth). Own choices; the spec gives no model. Covered by `a_head_that_looks_down_nods_forward`. |
| R176 | The skin's top and bottom faces read mirrored left to right, and the texel lighting took its normal in model space, so the light did not turn with the body. | The top and bottom faces take their corners so that across times down points against the outward normal, as for the other four faces; `every_face_reads_upright_from_outside` checks all six. The texel normal is taken from the placed corners and oriented outward, so the light turns with the model. Own choice on lighting; the flat boxes already light from the placed normal. |
| R177 | Boots stretched the whole leg texture (12 texel rows) over the 4 texel rows they cover. | The boots take the lowest four rows of the leg texture (`boot_texels`), so the front, back, and sides read at texel scale. The boots' bottom face takes rows that belong to the leg, a known small error that is rarely visible. The boots stand from the feet to `BOOT_HEIGHT`, and their growth goes on the sides, not below the feet (an audit finding). Own choice. |
| R178 | The right arm and leg were built at -X, but `place()` sent -X to the player's left, and the skin's right side was also on -X, so the whole skin was mirrored in third person and in the inventory. | `place()` negates the model's x, so model -X is the player's right, which is world -X at yaw 0 (`feet - right * r.x`). This makes the transform a proper rotation and matches the skin's layout. Checked on screen: the skin's gold sleeve stripe and red tie pin now sit where the texture puts them. Covered by `the_right_limbs_stand_on_the_players_right` (fails with the old placement) and `zero_yaw_faces_plus_z_and_right_is_minus_x`. Mob and item parts use the same `place()`; the mob parts are mirror-symmetric, so their look is unchanged. |
| R179 | The armour texture was one flat plate: the edge bevel ran round the outside of the whole net, so the arms, the chest, and the boxes read as one grey slab, and the 2 by 2 noise read as speckle. | Each face of every box has its own edges: a seam (`SEAM`, 0.70) along its bottom and right, and a lit edge (`BEVEL_LIT`) along its top and left (`face_texel`, `plate_share`). Each piece has its own trim and detail (`feature`): a belt on the chest and a waistband on the legs, a cuff on the arms, a brim and a visor slit on the helmet, a centre ridge and rivets on the chest, a knee plate and a sole on the legs. The grain is per texel (4 percent), not 2 by 2 blocks. The part indices are now shared with `entity_model`. Own art; the packs in use have no armour textures. Covered by `every_texel_of_a_net_lies_on_exactly_one_face`, `the_chest_has_a_belt_darker_than_its_plain_plate`, and `the_chest_has_a_lighter_centre_ridge`. Checked on a zoomed preview screenshot and an F5 front screenshot at seed 7, not on a live window. The coverage, the belt, the cuff, and the visor slit are superseded by R181. |
| R180 | The first-person hand was one flat colour (`HAND_RGB`), so the skin did not show on the arm, which is the default view. | With no item in the main hand, the arm is drawn as the skin's right arm, one flat quad per texel, in its base and outer layers (`push_hand_skin`). The view's axes turn the arm inside out, so the arm is reflected across its own box (`mirror - p.x`); without that the outer side faces the left of the screen. The held item still hides the arm and is flat. Own choice. Covered by `the_first_person_arm_shows_its_outer_side_on_the_right`, which fails without the reflection (checked by removing it). The arm was checked on a first-person screenshot at seed 7; the user's skin is one tone on the arm, so the texel pattern does not show there. |
| R181 | The armour covered the whole body: the helmet the whole head, the chest plate the whole torso and the arms, so no skin showed. The reference picture (`tmp/voxel_armor.png`, named by the user) shows the helmet on the crown only, the plate on the front of the torso, shoulder pads on bare arms, and the face and forearms bare. | Each piece has its own texture for each material (`armour_skin(piece, material)`), and a texel the piece does not cover is transparent (`covered`). The helmet covers the top face and the top `HELMET_ROWS` (3) rows of its sides, so the eyes show. The chest plate covers the torso down to `CHEST_ROWS` (10) rows, so the bottom two rows show. Each shoulder pad covers the top `PAD_ROWS` (4) rows of an arm, so the forearms show. The leggings and boots still cover the legs. The growth of each piece is unchanged. The belt, cuff, and visor slit of R179 went with the coverage; the chest and the pads have a lower lip instead. Own choice, from the reference picture. Covered by `the_helmet_leaves_the_eyes_bare`, `the_chestplate_leaves_the_waist_bare`, `a_shoulder_pad_leaves_the_arm_bare_below_it`, and `a_chestplate_covers_part_of_the_skin_not_all_of_it`. Checked on a preview screenshot and an F5 front screenshot at seed 7, not on a live window. The leggings' coverage is superseded by R182. |
| R182 | The leggings covered the whole leg down to the boots. The user asked for them to reach only the knees. | The leggings cover the rows of the leg above the knee: `LEGGING_ROWS` (6) of the 12 leg rows, since the knee is halfway down the leg (`covered`). The shin shows between the knee and the boots, which still cover the bottom four rows (R177). The thigh has a lower lip at the knee and a centre ridge, and the boots keep their sole. Own choice, as the user asked. Covered by `the_leggings_end_at_the_knee`. Checked on a preview screenshot and an F5 front screenshot at seed 7, not on a live window. |
| R183 | Held, dropped, and inventory slabs and stairs were drawn as the flat item sprite of their north texture (R167), not as their boxes. | `is_box_model` (Cube, Column, Fluid, Slab, Stairs) chooses the models drawn as boxes with the block's face tiles. `block_boxes` gives their boxes in cell units: the shape of the default state for slabs and stairs (L1552, L1553), the whole cell for the others. The held block (`push_held_boxes`), the dropped block (`push_dropped_boxes`), and the icon (`icon_boxes`, `icon_face`) draw every box, the icon back to front. Box faces take the mesher's texture coordinates in cell units (`push_cell_box`, `cell_uv`), so a slab side shows the lower half of its texture. The held and dropped full cubes take the same coordinates; the old fixed corner order had their side textures flipped against the world (read from the code, not seen on screen). The icon of a whole cell should keep its pixels; the agent reported a matching hash of the icons of 278 cube and column blocks before and after the change, and that was not re-run here. The top of an icon keeps the diamond mapping of R148. Own choice. Covered by `a_slab_side_takes_the_lower_half_of_the_texture`, `a_top_face_takes_its_cell_x_and_z`, `a_dropped_stairs_block_has_six_textured_faces_per_box`, `a_dropped_stairs_item_is_drawn_as_textured_boxes`, `a_held_stairs_block_has_six_textured_faces_per_box`, `a_bottom_slab_icon_is_shorter_than_a_block_icon`, and `a_stairs_icon_has_its_step_and_a_cut_back_corner`. The hotbar icons of a slab and of stairs were checked on screen (a short box and a stepped box); the held and dropped boxes were not. |
| R184 | Stairs always faced south, because `place_against` passed yaw 0 to the placement. A slab clicked into a slab of the other half doubled it, because the merge ignored the half of the placed slab. | `place_against` and `use_on_block` take the player's body, so the placement carries its yaw and pitch. Stairs face the horizontal look direction, and the raised quarter lies on the facing side (L1553), so it stands away from the player. Own choice: the spec does not say how facing is chosen. The half is chosen by `takes_top_half`, shared by placement and merge: a Down face gives top, an Up face gives bottom, and a side face gives top when the hit is above half height. An existing slab merges only when the new slab has the same half (L1598). Covered by `stairs_placed_while_looking_north_face_north`, `stairs_placed_while_looking_east_face_east`, `a_top_slab_clicked_into_a_bottom_slab_does_not_double_it`, `two_top_slabs_make_a_double_slab`, and `a_bottom_slab_clicked_from_the_side_places_beside_it`. The facing tests and the merge test were checked by mutation (the yaw forced to 0 and the half check removed). Not checked on screen. |
| R185 | Slabs and stairs were not meshed, so they were invisible in the world. | `BlockModel::Slab` and `Stairs` are meshed box by box (`shaped`, `boxed`) from the state's outline boxes. A full cube is the unit box, so Cube, Column, and Fluid keep their output. A face on a cell boundary is hidden when the neighbour's boxes lying flush against the shared plane cover its rectangle (`hides`, `flush_areas`, `covers_area`), and only when the neighbour is opaque or the same block (Spec 13.1.2). A neighbour that is not a slab or stairs covers only as a full cube, so blocks with a short collision (mud, powder snow) still hide nothing. Faces on inner planes are always drawn (L5991), so the two boxes of a stair draw the face they share; that is hidden geometry, not a visible error. Light: a boundary face is lit from the neighbour, an inner face from its own cell. Own choice on the culling rule. Covered by `a_bottom_slab_alone_draws_six_faces_like_a_cube`, `a_full_block_above_a_bottom_slab_leaves_the_slab_top_drawn`, `a_bottom_slab_on_a_full_block_hides_the_shared_face`, `two_bottom_slabs_side_by_side_hide_their_shared_sides`, and `a_slab_side_corner_at_half_height_has_uv_one_half`. The culling and uv tests were checked by mutation. On screen: a row of bottom, top, and double slabs and stairs at seed 7 (scratch demo), seen from above and from the side; the heights were not measured. |
| R186 | Torches could not stand on the back of stairs. A face counted as solid only when one box covered it whole, and the back of a stairs block is its base and its quarter together. | `solid_face` asks whether the boxes flush against a face cover its square together (`covers_face`, `covers_square`), so every support check that uses it gets the same answer. Torches stand on the top of top slabs, double slabs, and upside-down stairs, and on the back of stairs, which is the tall side (the quarter's side). They do not stand on bottom slabs or on the open front of stairs, which is only half high. This follows the request; the spec is silent on torches on partial blocks. Covered by `top_and_double_slabs_are_solid_on_top_and_bottom_slabs_are_not`, `upside_down_stairs_are_solid_on_top_and_bottom_stairs_are_not`, and `a_torch_sticks_to_the_back_of_stairs_and_not_to_the_open_front`; the back test fails with the single-box rule (checked by mutation). Not checked on screen. The mesher keeps its own copy of the coverage test in the render crate; the two should be merged into one function. |
| R187 | Slabs, stairs, and walls took no texture from a resource pack. The pack was read by each block's own name, and `stone_slab.png` does not exist, so they kept the built-in procedural tile. | `texture_base` names the base block of a slab, stairs, or wall: stairs and slabs copy their base (L1597, L1598), and a wall is made of its rock. `block_tiles` takes, per face, the first file of the block's face file, then its plain file, then the base's face file and plain file (`texture_file`). A smooth stone slab therefore keeps its own side file, `smooth_stone_slab_side.png`, and takes the base's top. The pack's stone count in `a_block_without_a_file_keeps_its_built_in_tile` is now three blocks (stone, its slab, its stairs). Covered by `a_slab_and_stairs_take_the_texture_of_their_base_block`, `a_slab_keeps_its_own_side_file_over_its_base_block`, and `every_slab_stairs_and_wall_names_a_base_block`. On screen: the Faithful pack's stone shows on a row of slabs and stairs (scratch demo, seed 7, pack given by path). Own choice. |
| R188 | The wool and concrete slabs and stairs (64 blocks, 16 colours each) were absent; R79 and R80 deferred them. The user asked to add the families whose textures the Faithful pack has, which is all of them except smooth quartz. | Four kinds per colour: `WoolSlab`, `WoolStairs`, `ConcreteSlab`, `ConcreteStairs` (`BlockKind::all()`, `dyed_blocks.rs`). Wool slabs and stairs take the wool values, 0.8 / 0.8, no tool, wool flammability (L1701, L1702, L1598). Concrete slabs and stairs are 1.8 (L1704) with a pickaxe. Wool slab recipe: 3 wool in a row gives 6; wool stairs: 6 in a stair shape gives 4 (L2835). Wool slabs burn for 50 ticks (L2923). Their textures come from the base wool and concrete files through `texture_base`. APPROX: concrete slab and stairs resistance is 1.8 as well (L1704 gives one value). Not fuel: wool stairs and concrete slabs and stairs (the spec names only wool slabs at L2923). Not done: the concrete stonecutter source (L2887) is DEFER with the Stonecutter (R82), so the 32 concrete slabs and stairs have no source in v1 other than `give`; dye recolouring of wool slabs and stairs (L2835) is not added. R79 and R80 are superseded for these kinds. Covered by `spec_4_4_9_wool_slabs_and_stairs_copy_wool`, `spec_4_4_9_concrete_slabs_and_stairs_copy_concrete`, `spec_7_2_3_wool_slab_and_stairs_recipes_r83`, and `a_wool_and_concrete_slab_take_their_base_block_texture`. Workspace tests 1608 pass, clippy -D warnings exit 0, style 451 files pass. |
| R189 | Fences, fence gates, walls, panes, carpets, snow layers, and farmland were invisible: the mesher had no arm for them. | They are meshed box by box from their outline boxes (`shaped`, the same path as slabs and stairs), with no new textures. The boxes were checked against L1555 (gates: 16 wide, 4 thick, 24 high collision), L1556 (walls), L1557 (fences and panes: 4 wide post, 2 wide arms), L1558 (carpet 1 high), L1559 (snow: 2 per layer, collision one layer lower), and L1607 (farmland 15 high); none needed a change. Not decided: a wall's low post (L1556 names the state, WALL_KEYS has no property for it, so the wall post stays 16 high); fence gates have no separate posts (the spec's L1555 posts are not modelled). Not changed: chains, which L1557 gives as 3 by 3 and the code has as 4 by 4 (APPROX in the code, outside these seven models). Covered by `a_fence_post_alone_draws_six_faces`, `a_carpet_top_is_one_sixteenth_of_a_block_high`, `a_snow_stack_of_three_has_its_top_at_six_sixteenths`, and `farmland_top_is_fifteen_sixteenths_of_a_block_high`. Not seen on screen. |
| R190 | The stonecutter (spec 7.3, L2872 to L2890) was deferred with the Stonecutter station (R82), so no block, recipe, or screen existed. The user asked for it. | Built in four parts. (1) Content: `BlockKind::Stonecutter`, a row of hardness 3.5 needing a pickaxe (L1747), resistance taken as 3.5 (APPROX: the spec gives only the hardness), a cube with no facing. Its recipes are `StonecuttingRecipe` rows (`stonecutting_recipes.rs`, 204 rows), one per (input, output) pair whose input and output are both catalog members; 120 pairs are skipped and listed in the module doc. `Content::stonecutting_options(input)` returns the options in table order. (2) Menu: `MenuKind::Stonecutter` with input and output slots and a `StonecutState` (the input and the chosen option). `ClickAction::Choose { index }` picks an option; taking the output consumes one input per use and gives the option's count; the input is returned on close. (3) Screen: right click opens `Menu::stonecutter()` (no block entity, as the crafting table). The options are a fixed grid of 4 columns and up to 5 rows (20 options), with no scrolling; the largest list in the table is Deepslate with 17 options (L2882), so all fit. Highlight and a button per option. The screen has no title (L5531 names none). Grid geometry is our own (R113). (4) Colours: own stone-and-steel colours for the block's procedural tile (own art, R190); the pack's stonecutter files are picked up by name. Open: the spec lists 351 recipes (L2889), but the lines it states add up to 324; the 27-recipe difference is unresolved. The spec's scrollable grid (L5531) is not built. Two approximate readings are in the module doc: the Tuff family (L2884) and the copper stages (L2888, applied stage to stage). Covered by `spec_7_3_stonecutter_one_stone_gives_two_slabs`, `spec_7_3_stonecutter_takes_one_item_per_use`, `spec_7_3_choice_past_the_options_does_nothing`, `spec_7_3_changing_the_input_clears_the_choice`, `spec_7_3_closing_returns_the_input_to_the_inventory`, `spec_7_3_an_item_without_a_conversion_is_refused`, `spec_7_3_quick_move_takes_one_use_into_the_player_slots`, the screen layout tests in `screen_layout.rs`, the click routing tests in `container_input.rs`, and the right-click test in `interaction.rs`. Workspace tests 1629 pass, clippy -D warnings exit 0, style 456 files pass. Not seen on screen: the screen has not been opened in a screenshot. |
| R191 | There were no loot tables, so the igloo chest (Spec 3.14.4, L1372) could not be filled. | `LootEntry` (a weighted item with its count range) and `LootTable` (a run of weighted picks, then guaranteed stacks) live in `crates/items`. `LootTable::roll` draws the picks from a seeded `Rng`. `IGLOO_CHEST` is the L1372 list: 2 to 8 picks (Apple 15, 1 to 3; Coal 15, 1 to 4; Gold Nugget 10; Stone Axe 2; Rotten Flesh 10; Emerald 1; Wheat 10, 2 to 3), then one Golden Apple. Entries with no count range in the spec give one (APPROX). Generation cannot roll loot, because crates/gen does not depend on crates/items. So the igloo records a pending chest on its region (`ChunkRegion::push_pending_chest`, `ChestLoot::Igloo`). The session keeps it under its chunk when decorating, and fills the chest when that chunk finishes, with a salt of its own (R191, `session.rs`). Covered by `a_roll_gives_its_picks_and_then_the_guaranteed_stacks`, `the_same_seed_gives_the_same_loot`, `heavier_entries_come_out_more_often`, `the_igloo_chest_holds_a_golden_apple_and_only_listed_items`, `an_igloo_chest_holds_a_golden_apple_and_at_most_nine_stacks`, `decoration_keeps_pending_chests_under_their_centre`, `a_pending_chest_outside_the_centre_is_refused`, and `finishing_a_chunk_places_its_pending_chest_filled`. Not seen in a live world. |
| R192 | Structures were DEFER in the v1 scope (R16, "Out: structures"), so none were generated. The user asked for the igloo now. | Placement follows Spec 3.1.2 (L964): random spread, spacing 32 and separation 8 chunks for Igloos (L985), one candidate per region, biome gated (`structure_set.rs`). The igloo is `FeatureStep::SurfaceStructures`, first in the step order (Spec 3.1.4, L1046 to L1058). Only the candidate chunk's own decoration builds it, because the floor reads the live height and the igloo's walls would move it for a neighbour. The footprint stays inside its candidate chunk, so nothing spills. Size 7 by 8, 5 high (L1371). The igloo's biome is Snowy Plains only: the v1 biome enum has no Snowy Taiga or Snowy Slopes (L1014, L1371), so they are not used; the list must be extended when those biomes exist. Furniture is a crafting table, a furnace, and the loot chest. The cauldron, brewing stand, and redstone torch are not used: the spec does not name them for the igloo (L1371) and they are out of the v1 scope. No basement and no villagers (the basement is about 50 percent and inferred, L1371; villagers are out of scope). The salts are own values. Covered by `structure_set` tests (same candidate for the same seed, one candidate per region, offset below spacing minus separation, the candidate stays in its region, different seeds move candidates, the igloo gate), and the igloo tests (walls of Snow Block, floor of Packed Ice, a two-high doorway, the furniture, one build per candidate, a footprint inside its chunk, overlapping regions build the same blocks). Not seen in a live world. |
| R193 | The v1 biome set was 14 biomes (R7, R88), and the spec's other surface biomes were folded onto them. The user asked for more biomes. | Stage A supersedes R7 and R88 for the catalog: `Biome` now has 52 surface variants (the 14 and 38 from spec 2.6.2, L617 to L680). Each new variant has a catalog row whose temperature and downfall are cited to its spec line, and its colours, flowers, and spawns are copied from its fold biome (APPROX; the spec's colours and spawn lists are not yet applied). Every match on `Biome` delegates each new variant to its fold, so the generated terrain is unchanged: the selection function `BiomeSource::biome` is not touched. The fold of each new variant is recorded in `STAGE_A_FOLD` (test only). Open for Stage B: selection must switch to the spec's tables and the new variants must become reachable; Jagged Peaks and Stony Peaks have a fold conflict (the `peak()` comment says Windswept Hills, the code does not match); the igloo's biome list is Snowy Plains and Snowy Slopes only (spec L1014); Mushroom Fields has no frozen modifier, a deliberate difference from its fold Ocean. Covered by `spec_2_6_2_all_has_52_biomes`, `spec_2_6_2_every_surface_name_has_a_variant`, `spec_2_6_2_stage_a_rows_match_their_spec_lines`, and the fold tests in the gen crate. Workspace tests 1668 pass, clippy -D warnings exit 0, style 462 files pass. |
| R194 | Stage B: selection still folded the new spec biomes onto the 14 (R193 left it untouched). | `BiomeSource::biome` now follows the spec's tables (2.5, L541 to L599): basic middle, variant middle, basic plateau, plateau variants, and shattered (per humidity). Badlands (L564), beach (L566), slope (L568), windswept savanna (L565), and stony shore on the coast (L587, L593) follow their rules. The ocean layer, which the spec gives by continentalness, is now Mushroom Fields below -1.05, deep oceans by band from -1.05 to -0.455 (L518), and oceans by band from -0.455 to -0.19 (L519); band 4 is Warm Ocean in both, as L518 says. The peak conflict recorded in R193 is resolved as the spec writes it (L569): Jagged Peaks (negative) and Frozen Peaks (positive) at bands 0 to 2, Stony Peaks at band 3, badlands at band 4. The igloo biomes are Snowy Taiga, Snowy Plains, and Snowy Slopes (L1014). The fold comments that became false are removed. The gen integration harness had a list of 14 names that silently skipped every other expected biome; it now uses the 52 surface names and fails on an unknown name. Not done: trees, plants, surface blocks, colours, and spawns of the 38 variants still follow their fold (a later feature stage). The valleys Stony Shore branch (spec note L599) is not implemented: the spec says it is unreachable, but valleys covers ridges -0.05 to 0.05, so the negative side is reachable (open for the spec owner). Not verified: the ocean share. A sample of seed 7 gives ocean about 30 percent (Ocean alone about 7 percent) and Plains about 9 percent; the old world was about 22 percent ocean and 0.1 percent Plains, but its seed is not recorded, so the two cannot be compared. The continentalness rule is the spec's. Covered by the band tests, the reachability test (all 52 surface biomes produced), and the igloo list test; mutation check: nine deliberate breaks gave sixteen failing tests. Workspace tests 1682 pass, clippy -D warnings exit 0, style 462 files pass. |
| R195 | A pack was one folder, so only one pack could be used, and the interface, entity, and environment files of a pack were never read. The user asked for a new resource pack system with Faithful and chill-pack as the default. | `ResourcePackStack` (`resource_pack_stack.rs`) is an ordered list of pack folders, highest priority first. A file is taken from the first pack that has it, so Faithful wins over chill-pack for any file both have, and chill-pack fills the files Faithful lacks (spec 11.7.3 layers packs; here the first listed wins). Block tiles and item sprites come from the merged folders. Each pack must have an `assets/minecraft/textures` folder (`NoTextures` otherwise), and a missing folder is an `Io` error. `DEFAULT_RESOURCE_PACKS` is Faithful 32x - 26.3 then `tmp/chill-pack`. The options key is `resource_packs=<a>;<b>`, and an empty value is the built-in tiles. `--resource-pack <a;b>` sets the stack for a screenshot, and without it the default stack is used. Interface pictures (`UiSprite`, 18 files) are read at their own size (`PackImage`, `decode_image`, with no 16-texel averaging), each from the first pack that has it. Wired: the crosshair, the hotbar background and selected frame, the experience bar, hearts, hunger and armour icons, the slot highlight (hover back and front), the in-world backdrop (tiled over the frame when the pack gives it), and the tiled list and dialog panels (spec 12.1.4, `menu_list_background.png`). Not wired, because the game has no such feature: the mob eyes, llama spit, end portal, phantom and creaking models, the particles (firefly, ominous spawning, vault connection), trims, the leather overlay (leather is not dyed), the water, redstone, and lightning rod overlays (no redstone wire and no powered rod state), the grass colour maps (every biome has an explicit colour, which the spec gives precedence), entity shadows, the vignette and nausea overlays, and the enchantment glint. Not wired yet: the panorama faces, the clouds texture, and the container backgrounds. The title logos (`minecraft.png`, `edition.png`) are not used, because they carry the Mojang name. Covered by `texture_pack_source.rs` (merge order, fallback, folder rules), `texture_pack.rs` (each picture from its first pack), `texture_pack_image.rs` (native size), `ui_sprite.rs`, the blit and tile tests in `gui_painter.rs`, and the settings and CLI tests. Seen in a screenshot at seed 7 with the default stack against no packs (the crosshair, hotbar, hearts, and hunger came from the packs). Not seen on the list, dialog, and in-world screens. |

### Review round 1 decisions

SP = spec reviewer, RU = feasibility reviewer, CC = coverage checker (the mechanical check found
nothing). Every blocker and major finding is applied.

| Finding | Decision | Where or why |
|---|---|---|
| SP1 saplings never grow (blocker) | applied | `WorldEvent::SaplingGrows`, `World::apply_bone_meal`, `Generator::grow_tree`, step 13; grass flowers R46; coverage 4.4.6 owner world and gen |
| SP2 SHOULD items lack owners (major) | applied | section 3.12, pre-approved after MUST gates |
| SP3 spawn eggs have no path (major) | applied | `ItemUse::SpawnEgg`, `PlayerEvent::SpawnEggUsed { mob, feet, egg }` (egg taken from the hand at use, R67), `summon(.., why, ..)` (game cannot build mob `Body` params, so not `spawn`), step 10 |
| SP4 Mob closed, reinforcements undecided (major) | applied | `Mob.leader` and `..`, R41 |
| SP5 missing coverage rows (major) | applied | coverage 1.10.5, 11.2.3 and 11.2.4, 12.7.4, 12.7.5 (R45), 12.8.4, 12.10.3, 12.11.2, 12.11.3, 13.2.4 and 13.2.5, 13.4.6 |
| SP6 fall rounding | applied | R42 |
| SP7 hurt cannot wake | applied | `Player::hurt(.., &mut World)` |
| SP8 night skip lands on 1 | applied | clock is step 3, skip step 4 |
| SP9 weather on load | applied | `Weather` codec note, 3.8 note |
| SP10 bed respawn, percentage above 100 | applied | `start_sleeping` sets respawn first (takes `monsters_near`), steps 4 and 10 |
| SP11 routing incomplete | applied | steps 10 to 13 list every route; `ExplosionOutcome.fires` removed (the world sets fire itself); `EntityEvent::PlayerKilledMob` removed (no consumer; score is the xp total [L5479]) |
| SP12 simulation distance | applied | `SIMULATION_DISTANCE`, `MOB_SPAWN_CHUNK_RADIUS` (renamed in R49), steps 6 and 7 |
| SP13 Load Anyway | applied | section 7, `Screen` NewerWorld |
| SP14 unreadable records | applied | section 7, `ChunkLoad`, `take_notices`; a player record with no valid copy refuses to open, per [L5291] |
| SP15 leaf sticks | applied | `BlockLoot::Leaves.stick_chance` |
| SP16 frame order | applied | section 8 default order |
| SP17 wall states | applied | 324 per wall, about 9,500 states (4.1) |
| SP18 citations | applied | [L6374], [L299-L300], [L6039] APPROX |
| SP19 sensitivity default | applied | R20, default 0.25 |
| SP20 seed command | applied | `seed` at level 0; coverage 9.13.1 |
| SP21 F3+C, command suggestions | suggestions applied; clipboard rejected | no clipboard in the fixed dependencies, R44 |
| SP22 chunk fade-in | applied | section 8, `RenderSettings.chunk_fade_seconds`, `Scene.seconds` |
| SP23 rows and labels | applied | coverage 6.8.5, 9.13.3, 9.13.4, 9.17; 11.4.2 and 11.4.5 relabelled (R15) |
| RU1 app cannot name content, world, gen, player | applied | graph row, `crates/app/Cargo.toml`, R33 lines in main.rs |
| RU2 `DecodeContext` lifetime | applied | `&'static Content`, no lifetime |
| RU3 `NibbleArray` private interface | applied | public in 3.3 |
| RU4 clippy lints | applied | 3.0 rule, five `is_empty`, `GuiPainter` rect tuples |
| RU5 `load_chunk` lacks game_time | applied | `load_chunk(pos, game_time)`, section 7 |
| RU6 I/O without error path | applied | `Result` on `Session::create`, `Session::tick`, `Game::frame`, `Game::tick`, and also `handle_input` (menus save) |
| RU7 lost chest and entity changes | applied | section 7 dirty marking |
| RU8 arrows, thrown items, TNT | applied | `shoot_arrow`, `throw_item`, `prime_tnt`; the emitter removes the TNT block |
| RU9 explosion source | applied | `Explosion.source` |
| RU10 duplicated level fields | applied | 3.3 authority note |
| RU11 stale scheduled ticks | applied | `take_scheduled`, `remove_chunk` panics |
| RU12 unload and screenshot notices | applied | `drain_unloaded`, `system_message` |
| RU13 units | applied | 3.10 and 3.11 |
| RU14 text width in game | applied | `haiku_core::text_width`, `GLYPH_ADVANCE` |
| RU15 derive rule | applied | 3.0 derive classes |
| RU16 property encoding | applied | 3.0, `Axis::index` |
| RU17 pin the toolchain | rejected | an exact pin makes rustup fetch a second toolchain; R1 rule instead |
| RU18 settings sources | applied | `Settings` fields, `fov_degrees`, `hand_hidden`; `Camera.fov_y_degrees` kept (effective FOV) |
| RU19 error channels | applied | 3.8 note; three `CodecError` variants removed |
| RU20 backups root | applied | `SaveLayout.backups_root`, `GameConfig.backups_dir` |
| RU21 headless rules | applied | section 9, `CreateWorldOptions.folder` |
| RU22 options.txt | applied | `Settings::load`, `save(&self, path, b)` |
| RU23 family list | applied | 3.0 |
| RU24 content rule | applied | 3.0 |
| RU25 error types | applied | `ExperienceError` (own file), `SleepRefusal` implements `Error` |
| RU26 spellings | applied except `Hand` | `commands_allowed`, `VersionEntry.stable`, `DoubleBlockHalf`, `clear(Rgb)`; `Hand` (two hands) and `EquipmentSlot` (six slots) stay distinct enums |
| RU27 rustfmt | applied | `cargo fmt -p <crate> --check` in the gate; skeleton formatted once |
| RU28 module visibility | applied | private `mod`, `pub(crate) mod` in group parents, Imports banner |
| RU29 wall count | applied | as SP17 |
| RU30 `VersionInfo` fields | applied | 3.1 comment |
| RU31 chunk record layout | applied | section 7 |
| RU32 docs on fields and variants | applied | 3.0 (C5 text unchanged; the lint enforces it) |
| RU33 step 1 wording | applied | section 5 |
| RU34 rng seeding | applied | 4.9 |
| CC1 owner "-" rows | no change | deliberate, R6, R16, R19 |
| CC2 12.5.3, 12.5.4 in the MUST range | applied | coverage rows, R17, R43 |
| CC3, CC4, CC5, CC6, CC8 numbering | applied as labels | coverage rows, R43 |
| CC7 biome count | no change | R7 |
| CC9 catalog families only in a range | no change | the range row covers them; the content README lists families |
| CC10 4.4 and 5.6.2 owner overlaps | applied | rows say data or behaviour; 5.6.2 steps split |
| CC11 10.9.2 in two rows | no change | MUST row: effects of v1 sources; SHOULD row: the rest |
| CC12 11.1 also on the title | applied | owner haiku_save, haiku_game |

Versions resolved at skeleton time: winit 0.30.13, softbuffer 0.4.8, png 0.17.16.
