//! PlayerEvent: effects a player tick produced.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, ItemKind, MobKind, ThrownKind, WoodType,
};
use haiku_core::{BlockPos, EntityId, Vec3};
use haiku_items::{BookId, Hand, ItemStack};
use haiku_world::Explosion;

use crate::bow_shot::BowShot;
use crate::melee_hit::MeleeHit;
use crate::sign_work::SignWork;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An effect of a player tick, routed by the session (architecture 5,
/// step 10). Events come out in emission order.
#[derive(Clone, Debug, PartialEq)]
pub enum PlayerEvent {
  /// A thrown item of `kind` was thrown from `pos` at `velocity` (L2610;
  /// R367). The launch speed is the pearl's (APPROX).
  Thrown {
    /// The item thrown.
    kind: ThrownKind,
    /// Where the item starts: the player's eye.
    pos: Vec3,
    /// The launch velocity in blocks per tick.
    velocity: Vec3,
  },
  /// An ender pearl was thrown from `pos` at `velocity` (L3843), a plain or
  /// a super one: from here on the two are the same (R694).
  PearlThrown {
    /// Where the pearl starts: the player's eye.
    pos: Vec3,
    /// The launch velocity in blocks per tick.
    velocity: Vec3,
    /// Whether it is the Super Ender Pearl (R725).
    lasts: bool,
  },
  /// A block was broken. `drops` include the contents of a block
  /// entity the player removed (R48).
  BlockBroken {
    /// The broken block.
    pos: BlockPos,
    /// The kind of the block before it was removed. The break is silent
    /// for now (R461), so the kind picks no sound yet.
    kind: BlockKind,
    /// The items it drops, with any removed block entity's contents.
    drops: Vec<ItemStack>,
    /// The experience points it releases.
    xp: u32,
  },
  /// A block was placed from the held item (R380). The place is silent
  /// for now (R461), so the session routes the event and plays nothing.
  BlockPlaced {
    /// The position of the new block.
    pos: BlockPos,
    /// The kind of the placed block, read from the placed state (R454).
    kind: BlockKind,
    /// The state that was placed.
    state: BlockStateId,
  },
  /// A melee swing at an entity (Spec 10.3.2).
  Attacked {
    /// The entity swung at.
    target: EntityId,
    /// The hit as the swing describes it.
    hit: MeleeHit,
  },
  /// The player used an item on an entity (shear, milk, ignite).
  UsedOnEntity {
    /// The entity used on.
    target: EntityId,
    /// The hand that used the item.
    hand: Hand,
  },
  /// A bow was shot.
  ArrowShot {
    /// The arrow as it leaves the bow (R553).
    shot: BowShot,
  },
  /// A boat was set on water or land (R554).
  BoatPlaced {
    /// The wood of the boat.
    wood: WoodType,
    /// The middle of its bottom.
    feet: Vec3,
    /// The yaw of its bow.
    yaw: f32,
  },
  /// A rocket was lit to carry a glider on (R558).
  RocketLit {
    /// Where the glider is.
    pos: Vec3,
  },
  /// A fall or a crash in flight hurt the player (R558). In a dimension
  /// where falls do not hurt it still tells of a landing that would have,
  /// unless the game rule has switched fall damage off (R626).
  Fell {
    /// Its points of damage, before the player's own rules.
    points: f32,
  },
  /// Armour, a head or wings were put on from the hand (R558).
  Equipped {
    /// What was put on.
    kind: ItemKind,
  },
  /// A stack was dropped from the hand.
  ItemDropped {
    /// The dropped stack.
    stack: ItemStack,
    /// Where it appears.
    pos: Vec3,
    /// Its launch velocity.
    velocity: Vec3,
  },
  /// Stacks spilled at a position, such as a closed menu's contents.
  ItemsSpilled {
    /// Where the stacks appear.
    pos: Vec3,
    /// The spilled stacks.
    stacks: Vec<ItemStack>,
  },
  /// A bed was used, so sleeping is requested (Spec 9.8.2).
  SleepRequested {
    /// The bed block.
    bed: BlockPos,
  },
  /// A provision chest was opened (design 10.2; R535). Its screen is
  /// already open on the player and its block entity exists; the session
  /// fills it with the kit of its place when one is due.
  ProvisionsOpened {
    /// The provision chest block.
    pos: BlockPos,
  },
  /// A TNT block was ignited; the block is already removed.
  TntIgnited {
    /// The TNT position.
    pos: BlockPos,
  },
  /// A spawn egg was used (Spec 8.2.10, R67). The egg is already out of
  /// the hand: `None` under infinite materials.
  SpawnEggUsed {
    /// The mob to summon.
    mob: MobKind,
    /// The feet position of the mob, at the block's centre column.
    feet: Vec3,
    /// The egg taken from the hand, if any.
    egg: Option<ItemStack>,
  },
  /// The player finished a meal: the food was eaten and its item used
  /// up (Spec 9.3.5). The game plays the burp from it (R523).
  Ate,
  /// The player died. Under `keep_inventory` the experience is 0, and the
  /// items are only what the open screen held and the inventory had no
  /// room for (Spec 9.9.1; R572).
  Died {
    /// The death message, with the victim's name filled in.
    message: String,
    /// The loot that drops at the death position.
    drops: Vec<ItemStack>,
    /// The experience points that drop at the death position.
    xp: u32,
  },
  /// A chat line for the player.
  Message(String),
  /// The player used the Vault block at `pos` (design 12; R536). The
  /// player crate knows no strongholds: the session decides whether the
  /// block is the vault of a reward room, and what it pays.
  VaultUsed {
    /// The Vault block.
    pos: BlockPos,
  },
  /// A used block blew up (Spec 5.6.1 (L2083); R539): a Respawn Anchor
  /// used outside the Nether. The block is already removed, and the
  /// session runs the blast like any explosion.
  BlockBlast {
    /// The blast to run.
    explosion: Explosion,
  },
  /// The player set his respawn point at the anchor at `pos` (Spec 9.9.3
  /// (L4150); R539). The point is already kept on the player.
  RespawnSet {
    /// The Respawn Anchor block.
    pos: BlockPos,
  },
  /// A boat with a chest was set on water or land (R568).
  ChestBoatPlaced {
    /// The wood of the boat.
    wood: WoodType,
    /// The middle of its bottom.
    feet: Vec3,
    /// The yaw of its bow.
    yaw: f32,
  },
  /// A splash or lingering potion was thrown from the hand (potion spec,
  /// Forms; R548). The launch speed is the pearl's, as for the other
  /// thrown items (APPROX: the potion spec does not cover the throw).
  PotionThrown {
    /// Which thrown potion it is: `ThrownKind::SplashPotion` or
    /// `ThrownKind::LingeringPotion`.
    kind: ThrownKind,
    /// The potion that left the hand, as a stack of one.
    stack: ItemStack,
    /// Where the bottle starts: the player's eye.
    pos: Vec3,
    /// The launch velocity in blocks per tick.
    velocity: Vec3,
  },
  /// A bow shot a tipped arrow (potion spec, Forms; R548).
  TippedArrowShot {
    /// The arrow as it leaves the bow, as for `ArrowShot`.
    shot: BowShot,
    /// The tipped arrow that was shot, as a stack of one. It carries the
    /// potion, and it is what a player picks up again.
    arrow: ItemStack,
  },
  /// A book was opened to be read (the End ship design, 7.6; R601). The
  /// session shows its pages.
  BookOpened {
    /// The book.
    book: BookId,
    /// The lectern it lies on, or `None` for the book in the hand.
    lectern: Option<BlockPos>,
  },
  /// The ship's book was laid on a bare lectern (the End ship design,
  /// 17.3; R601). It has left the hand and lies on the stand already.
  BookLaid {
    /// The lectern.
    lectern: BlockPos,
  },
  /// An item was set on a pedestal, where it lies already (the design of
  /// the better stronghold, 6.1; R610). The session plays the sound of it.
  PedestalSet {
    /// The pedestal.
    pos: BlockPos,
    /// For an Eye of Ender the number of eyes that lay on the other
    /// pedestals of its figure before, 0 to 11, and 0 where no ritual can
    /// start (`eyes_beside`). `None` for any other item.
    eyes: Option<usize>,
  },
  /// A sign was dyed, inked or waxed, or it is locked and refused the use
  /// (R686, R692). The session plays the sound of it.
  SignTreated {
    /// The sign.
    pos: BlockPos,
    /// What was done to it.
    work: SignWork,
  },
  /// An item was taken off a pedestal with an empty hand (R610).
  PedestalTaken {
    /// The pedestal.
    pos: BlockPos,
  },
  /// A shut gate before a challenge room was used with two empty hands
  /// (docs/challenge_gates_design.md, 7; R695). No hand opens one. The
  /// session knows whether it is barred, and says so then.
  TallyTouched {
    /// The cell of the gate.
    pos: BlockPos,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
