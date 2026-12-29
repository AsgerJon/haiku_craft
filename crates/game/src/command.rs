//! Command: a parsed v1 command (Spec 9.13).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::bar_trial::BarTrial;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::coord_arg::CoordArg;
use crate::dragon_op::DragonOp;
use crate::dream_op::DreamOp;
use crate::enchant_op::EnchantOp;
use crate::kill_target::KillTarget;
use crate::mood_name::MoodName;
use crate::permission_level::PermissionLevel;
use crate::pose_name::PoseName;
use crate::score_scene::ScoreScene;
use crate::session::Session;
use crate::ship_op::ShipOp;
use crate::stronghold_op::StrongholdOp;
use crate::time_query::TimeQuery;
use crate::totem_op::TotemOp;
use crate::tower_deed::TowerDeed;
use crate::xp_op::XpOp;
use crate::xp_unit::XpUnit;
use haiku_audio::MusicTrack;
use haiku_content::{
  BlockKind, BlockStateId, Content, DamageSource, DamageType, Enchantment,
  ItemId, ItemKind, MobKind, PotionForm, PotionType, RockKind, StatusEffect,
};
use haiku_core::{BlockPos, Vec3, HORIZONTAL_LIMIT, TICKS_PER_DAY};
use haiku_items::{ItemStack, PlayerInventory};
use haiku_mobs::{BurstKind, SpawnReason, SummonError};
use haiku_player::{EffectInstance, Experience, GameMode};
use haiku_world::{
  Clock, Difficulty, GameRuleKey, GameRuleValue, SetBlockFlags, TimeMarker,
  WeatherKind, WorldError,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The name shown before a say message (Spec 12.7.3 (L5674)). The
/// single-player world stores no display name, so this is our own
/// tunable (R110).
const SAY_SENDER: &str = "Player";

/// The answer to a `give` of a second Super Ender Pearl (APPROX, our own
/// words, R693).
const ONE_SUPER_PEARL: &str = "There is one Super Ender Pearl for a player";

/// The reply to a game mode change (Spec 9.10 (L4164)).
const GAMEMODE_UPDATED: &str = "Your game mode has been updated";

/// The largest count that `give` accepts. Our own tunable, after the
/// bulk-command cap of Spec 9.12 (L4270) (R111).
const BULK_MAX: i64 = 32_768;

/// The most blocks one `fill` may change, the command modification
/// block limit (Spec 9.12.7 (L4270)).
const BLOCK_CHANGE_MAX: i64 = 32_768;

/// The largest duration in ticks for weather and effects. Structural
/// (R119): `Weather::set` panics above the i32 range, so the parser
/// stops there.
const DURATION_MAX_TICKS: i64 = i32::MAX as i64;

/// The largest distance above or below y 0 that a command may name, the
/// vertical limit of an entity (Spec 1.1.1 (L57)) (R572).
const VERTICAL_LIMIT: f64 = 20_000_000.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One parsed v1 command: the subset of Spec 9.13 that the game runs.
///
/// Targets are the sender in single-player, so the selectors `@s`,
/// `@p`, `@a`, and `@r` all name the player. `kill` also takes the
/// words of `KillTarget` (`self`, `entities`) and `@e`.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
  /// Shows the world seed, level 0 (Spec 9.13.1 (L4293)).
  Seed,
  /// Sets the time of day to this many ticks, taken modulo a day
  /// (Spec 9.13.2 (L4335)).
  TimeSet(u64),
  /// Moves the clock on by this many ticks (Spec 9.13.2 (L4335)).
  TimeAdd(u64),
  /// Reports one clock reading (Spec 9.13.2 (L4335)).
  TimeReport(TimeQuery),
  /// Stops the clock when true, starts it when false (Spec 1.4.1).
  TimePause(bool),
  /// Sets the clock rate, in clock ticks per game tick (Spec 1.4.1).
  TimeRate(f64),
  /// Sets the weather, with an optional duration in ticks (Spec 1.5.2).
  Weather {
    /// The weather to set.
    kind: WeatherKind,
    /// Ticks the weather lasts, or `None` for a fresh draw.
    duration: Option<u32>,
  },
  /// Sets the player's game mode (Spec 9.10 (L4164)).
  SetGameMode(GameMode),
  /// Reads the difficulty when `None`, sets it when `Some` (Spec 9.11).
  Difficulty(Option<Difficulty>),
  /// Reads one game rule (Spec 9.12).
  GameRuleQuery(GameRuleKey),
  /// Sets one game rule (Spec 9.12).
  GameRuleSet {
    /// The rule to set.
    rule: GameRuleKey,
    /// The new value.
    value: GameRuleValue,
  },
  /// Gives the player `count` items (Spec 9.13.2 (L4303)).
  Give {
    /// The item to give.
    item: ItemId,
    /// How many, from 1 to `BULK_MAX`.
    count: u32,
  },
  /// Gives the player `count` potion items of one potion type, as
  /// `give <item>:<potion> [count]` writes it (R547).
  GivePotion {
    /// The potion item: a potion, splash potion, lingering potion or
    /// tipped arrow.
    item: ItemId,
    /// The potion type, by the registry id of the potion spec.
    potion: PotionType,
    /// How many, from 1 to `BULK_MAX`.
    count: u32,
  },
  /// Removes matching items from the inventory (Spec 9.13.2 (L4304)).
  ///
  /// A `max` of 0 only counts the matching items, as the spec's
  /// optional counting mode allows.
  Clear {
    /// The item to match, or `None` for any item.
    item: Option<ItemId>,
    /// The most items to remove.
    max: u32,
  },
  /// Removes entities (Spec 9.13.2 (L4305)).
  Kill(KillTarget),
  /// Adds, sets, or reads experience (Spec 9.7.5).
  Xp {
    /// What to do.
    op: XpOp,
    /// Points toward the next level, or whole levels.
    unit: XpUnit,
    /// The amount for add and set; 0 for a query.
    amount: i64,
  },
  /// Teleports the player to three coordinates (Spec 9.13.2 (L4314)).
  Tp([CoordArg; 3]),
  /// Creates a v1 mob at a place, or at the player (Spec 9.13.2).
  Summon {
    /// The creature to create.
    mob: MobKind,
    /// Where to create it, or `None` for the player's feet.
    at: Option<[CoordArg; 3]>,
  },
  /// Broadcasts a message as an announcement (Spec 12.7.3 (L5674)).
  Say(String),
  /// Changes the block at one position (Spec 9.13.2 (L4329)).
  SetBlock {
    /// Where the block goes.
    at: [CoordArg; 3],
    /// The block state to place.
    state: BlockStateId,
  },
  /// Replaces every block in the box between two corners (Spec
  /// 9.13.2 (L4329)), at most `BLOCK_CHANGE_MAX` blocks.
  Fill {
    /// One corner of the box.
    from: [CoordArg; 3],
    /// The opposite corner of the box.
    to: [CoordArg; 3],
    /// The block state to place.
    state: BlockStateId,
  },
  /// Gives the player a status effect (Spec 9.13.2 (L4307)).
  EffectGive {
    /// The effect to give.
    effect: StatusEffect,
    /// Ticks the effect lasts, or `None` for an infinite effect.
    duration: Option<u32>,
    /// The amplifier, from 0 (Spec 10.9.1).
    amplifier: u8,
  },
  /// Removes one status effect, or every effect when `None` (Spec
  /// 9.13.2 (L4307)).
  EffectClear(Option<StatusEffect>),
  /// Prints where the nearest stronghold stands, or in the Nether the
  /// nearest sanctuary (stronghold design 6.4, R532).
  LocateStronghold,
  /// Changes or prints the record of the stronghold the player is in
  /// or nearest to (R532).
  Stronghold(StrongholdOp),
  /// Prints where the ship of the nearest End City is moored (Spec
  /// 3.17.2 (L1410), R567).
  LocateEndCity,
  /// Plays, stops or lists the animations of a totem's pop (R580).
  Totem(TotemOp),
  /// Enchants the item in the main hand, or takes its enchantments off
  /// (Spec 9.13.2, R590).
  Enchant(EnchantOp),
  /// Boards, rebuilds or describes the nearest great End ship (the End
  /// ship design, 9; R600).
  Ship(ShipOp),
  /// Leads into the dream or out of it, or writes its island anew
  /// (docs/aether_design.md, 9.5; R616).
  Dream(DreamOp),
  /// Leads to any moment of the story of the dragon, or shows a part of it
  /// (docs/dragon_design.md, 11.4; R640).
  Dragon(DragonOp),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Command {
  /// Parses one command line, without its leading slash (Spec 12.7.2).
  ///
  /// `content` resolves item and mob names.
  ///
  /// # Errors
  ///
  /// `Empty` for a blank line, `Unknown` for a name outside the v1
  /// set (Spec 9.13, R63), and `Syntax`, `UnknownItem`, `UnknownMob`,
  /// `UnknownRule`, `OutOfRange`, or `Failed` for arguments that do
  /// not fit.
  ///
  /// # Panics
  ///
  /// Never: each `expect` in the parser follows a range check that
  /// rules out its failure.
  pub fn parse(
    line: &str,
    content: &Content,
  ) -> Result<Command, CommandError> {
    let text = line.trim();
    if text.is_empty() {
      return Err(CommandError::Empty);
    }
    let (raw_name, rest) = split_name(text);
    // Names and keywords are case-insensitive (issue
    // case_insensitive_commands): every word but the message of `say`
    // is read in lowercase. No keyword or name in the parser has a capital.
    let name = raw_name.to_ascii_lowercase();
    let lowered = rest.to_ascii_lowercase();
    let args: Vec<&str> = lowered.split_whitespace().collect();
    match name.as_str() {
      "seed" => match args.as_slice() {
        [] => Ok(Command::Seed),
        _ => Err(CommandError::Syntax { usage: "seed" }),
      },
      "time" => parse_time(&args),
      "weather" => parse_weather(&args),
      "gamemode" => parse_gamemode(&args),
      "difficulty" => parse_difficulty(&args),
      "gamerule" => parse_gamerule(&args),
      "give" => parse_give(&args, content),
      "clear" => parse_clear(&args, content),
      "kill" => parse_kill(&args),
      "xp" => parse_xp(&args),
      "tp" => parse_tp(&args),
      "summon" => parse_summon(&args),
      "say" => parse_say(rest),
      "setblock" => parse_setblock(&args, content),
      "fill" => parse_fill(&args, content),
      "effect" => parse_effect(&args),
      "locate" => parse_locate(&args),
      "stronghold" => parse_stronghold(&args),
      "totem" => parse_totem(&args),
      "enchant" => parse_enchant(&args),
      "ship" => parse_ship(&args),
      "dream" => parse_dream(&args),
      "dragon" => parse_dragon(&args, content),
      other => Err(CommandError::Unknown(other.to_string())),
    }
  }

  /// The permission level this command needs (Spec 9.13, 11.4.1).
  ///
  /// `seed` needs level 0 in single-player (Spec 9.13.1 (L4293));
  /// every other v1 command needs level 2 (Spec 9.13.2 (L4295)).
  pub fn needed(&self) -> PermissionLevel {
    match self {
      Command::Seed => PermissionLevel::All,
      _ => PermissionLevel::GameMaster,
    }
  }

  /// Runs the command in `session` and returns its feedback lines.
  ///
  /// The sender's level follows the "Allow Commands" flag (R15). When
  /// the "Send command feedback" rule is off, the feedback lines are
  /// dropped, but `say` still broadcasts (Spec 9.12.6 (L4262)).
  ///
  /// # Errors
  ///
  /// `PermissionDenied` when the sender's level is below `needed`, and
  /// the errors of the world change otherwise (`Failed`, `Rule`,
  /// `OutOfRange`).
  ///
  /// # Panics
  ///
  /// When the world or the inventory breaks an invariant the callees
  /// assert, such as an inventory whose selected slot is not a hotbar
  /// slot. A command that fails with a `CommandError` does not panic.
  pub fn execute(
    self,
    session: &mut Session,
  ) -> Result<CommandOutput, CommandError> {
    let granted = PermissionLevel::granted(session.level.commands_allowed);
    let needed = self.needed();
    if granted < needed {
      return Err(CommandError::PermissionDenied { needed });
    }
    let feedback = session.world.rules.command_feedback;
    let broadcast = matches!(self, Command::Say(_));
    let output = self.run(session)?;
    if feedback || broadcast {
      Ok(output)
    } else {
      Ok(CommandOutput::default())
    }
  }

  /// Applies the command to the session, without the permission check.
  fn run(
    self,
    session: &mut Session,
  ) -> Result<CommandOutput, CommandError> {
    match self {
      Command::Seed => {
        Ok(CommandOutput::line(format!("Seed: {}", session.world.seed)))
      }
      Command::TimeSet(day_time) => time_set(session, day_time),
      Command::TimeAdd(ticks) => time_add(session, ticks),
      Command::TimeReport(query) => {
        Ok(CommandOutput::line(query.report(&session.world)))
      }
      Command::TimePause(paused) => {
        session.world.clock.paused = paused;
        let text = if paused {
          "Time is paused"
        } else {
          "Time is running"
        };
        Ok(CommandOutput::line(text.to_string()))
      }
      Command::TimeRate(rate) => {
        session.world.clock.rate = rate;
        Ok(CommandOutput::line(format!("The time rate is {rate}")))
      }
      Command::Weather { kind, duration } => {
        session.world.weather.set(kind, duration, &mut session.rng);
        let name = weather_name(kind);
        Ok(CommandOutput::line(format!("Set the weather to {name}")))
      }
      Command::SetGameMode(mode) => {
        session.player.set_game_mode(mode);
        Ok(CommandOutput::line(GAMEMODE_UPDATED.to_string()))
      }
      Command::Difficulty(level) => set_difficulty(session, level),
      Command::GameRuleQuery(rule) => {
        let value = session.world.rules.get(rule);
        let text = format!("{} is {}", rule.name(), rule_text(value));
        Ok(CommandOutput::line(text))
      }
      Command::GameRuleSet { rule, value } => {
        session
          .world
          .rules
          .set(rule, value)
          .map_err(CommandError::Rule)?;
        let text =
          format!("Game rule {} is now {}", rule.name(), rule_text(value));
        Ok(CommandOutput::line(text))
      }
      Command::Give { item, count } => give(session, item, count),
      Command::GivePotion {
        item,
        potion,
        count,
      } => give_potion(session, item, potion, count),
      Command::Clear { item, max } => clear(session, item, max),
      Command::Kill(target) => kill(session, target),
      Command::Xp { op, unit, amount } => xp(session, op, unit, amount),
      Command::Tp(coords) => teleport(session, &coords),
      Command::Summon { mob, at } => summon(session, mob, at),
      Command::Say(message) => {
        Ok(CommandOutput::line(format!("[{SAY_SENDER}] {message}")))
      }
      Command::SetBlock { at, state } => set_block(session, at, state),
      Command::Fill { from, to, state } => fill(session, from, to, state),
      Command::EffectGive {
        effect,
        duration,
        amplifier,
      } => effect_give(session, effect, duration, amplifier),
      Command::EffectClear(effect) => effect_clear(session, effect),
      Command::LocateStronghold => session.locate_stronghold(),
      Command::Stronghold(op) => session.stronghold_command(op),
      Command::LocateEndCity => session.locate_end_city(),
      Command::Totem(op) => session.totem_command(op),
      Command::Enchant(op) => session.enchant_command(op),
      Command::Ship(op) => session.ship_command(op),
      Command::Dream(op) => session.dream_command(op),
      Command::Dragon(op) => session.dragon_command(op),
    }
  }
}

/// Splits a trimmed line into its name and the text after it.
fn split_name(text: &str) -> (&str, &str) {
  match text.find(char::is_whitespace) {
    Some(index) => (&text[..index], &text[index..]),
    None => (text, ""),
  }
}

/// Parses the arguments of `time`.
fn parse_time(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "time <set|add|query|pause|resume|rate> [value]";
  match args {
    ["set", value] => {
      let usage = "time set <ticks|day|noon|night|midnight>";
      let ticks = match TimeMarker::from_name(value) {
        Some(marker) => marker.ticks(),
        None => parse_u64(value, usage)?,
      };
      Ok(Command::TimeSet(ticks))
    }
    ["add", ticks] => {
      let ticks = parse_u64(ticks, "time add <ticks>")?;
      Ok(Command::TimeAdd(ticks))
    }
    ["query", what] => {
      let usage = "time query <day_time|game_time|day_count>";
      match TimeQuery::from_name(what) {
        Some(query) => Ok(Command::TimeReport(query)),
        None => Err(CommandError::Syntax { usage }),
      }
    }
    ["pause"] => Ok(Command::TimePause(true)),
    ["resume"] => Ok(Command::TimePause(false)),
    ["rate", value] => {
      let usage = "time rate <positive number, at most 1000000>";
      let rate = parse_finite(value, usage)?;
      if rate > 0.0 && rate <= Clock::MAX_RATE {
        Ok(Command::TimeRate(rate))
      } else {
        Err(CommandError::Syntax { usage })
      }
    }
    _ => Err(CommandError::Syntax { usage }),
  }
}

/// Parses the arguments of `weather`.
fn parse_weather(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "weather <clear|rain|thunder> [ticks]";
  let (kind_text, duration) = match args {
    [kind] => (*kind, None),
    [kind, ticks] => (*kind, Some(parse_duration(ticks, usage)?)),
    _ => return Err(CommandError::Syntax { usage }),
  };
  let kind = match kind_text {
    "clear" => WeatherKind::Clear,
    "rain" => WeatherKind::Rain,
    "thunder" => WeatherKind::Thunder,
    _ => return Err(CommandError::Syntax { usage }),
  };
  Ok(Command::Weather { kind, duration })
}

/// Parses the arguments of `gamemode`.
fn parse_gamemode(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "gamemode <survival|creative|adventure|spectator> [target]";
  let (mode_text, target) = match args {
    [mode] => (*mode, None),
    [mode, target] => (*mode, Some(*target)),
    _ => return Err(CommandError::Syntax { usage }),
  };
  let mode = match GameMode::from_name(mode_text) {
    Some(mode) => mode,
    None => return Err(CommandError::Syntax { usage }),
  };
  check_player_target(target)?;
  Ok(Command::SetGameMode(mode))
}

/// Parses the arguments of `difficulty`.
fn parse_difficulty(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "difficulty [peaceful|easy|normal|hard]";
  match args {
    [] => Ok(Command::Difficulty(None)),
    [name] => match Difficulty::from_name(name) {
      Some(level) => Ok(Command::Difficulty(Some(level))),
      None => Err(CommandError::Syntax { usage }),
    },
    _ => Err(CommandError::Syntax { usage }),
  }
}

/// Parses the arguments of `gamerule`.
fn parse_gamerule(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "gamerule <rule> [true|false|number]";
  match args {
    [rule] => Ok(Command::GameRuleQuery(lookup_rule(rule)?)),
    [rule, value] => {
      let rule = lookup_rule(rule)?;
      let value = parse_rule_value(value, usage)?;
      Ok(Command::GameRuleSet { rule, value })
    }
    _ => Err(CommandError::Syntax { usage }),
  }
}

/// Parses the arguments of `give`.
fn parse_give(
  args: &[&str],
  content: &Content,
) -> Result<Command, CommandError> {
  let usage = "give <item>[:<potion>] [count]";
  let (item_text, count) = match args {
    [item] => (*item, 1),
    [item, count] => {
      (*item, parse_bounded(count, usage, "count", 1, BULK_MAX)?)
    }
    _ => return Err(CommandError::Syntax { usage }),
  };
  let count = u32::try_from(count)
    .expect("the count was bounded to 1 to BULK_MAX above");
  if let Some((name, potion_id)) = item_text.split_once(':') {
    let item = lookup_item(content, name)?;
    let is_potion = PotionForm::of_item(content.items.def(item).kind);
    if is_potion.is_none() {
      return Err(CommandError::Failed(format!("{name} is not a potion")));
    }
    let potion = PotionType::from_registry_id(potion_id).ok_or_else(|| {
      CommandError::Failed(format!("Unknown potion: {potion_id}"))
    })?;
    return Ok(Command::GivePotion {
      item,
      potion,
      count,
    });
  }
  let item = lookup_item(content, item_text)?;
  Ok(Command::Give { item, count })
}

/// Parses the arguments of `clear`.
fn parse_clear(
  args: &[&str],
  content: &Content,
) -> Result<Command, CommandError> {
  let usage = "clear [item] [maximum]";
  let max_all = u32::MAX;
  match args {
    [] => Ok(Command::Clear {
      item: None,
      max: max_all,
    }),
    [item] => Ok(Command::Clear {
      item: Some(lookup_item(content, item)?),
      max: max_all,
    }),
    [item, max] => {
      let item = lookup_item(content, item)?;
      let max =
        parse_bounded(max, usage, "maximum", 0, i64::from(u32::MAX))?;
      let max =
        u32::try_from(max).expect("the maximum was bounded to u32 above");
      Ok(Command::Clear {
        item: Some(item),
        max,
      })
    }
    _ => Err(CommandError::Syntax { usage }),
  }
}

/// Parses the arguments of `kill`.
fn parse_kill(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "kill [target]";
  match args {
    [] => Ok(Command::Kill(KillTarget::Sender)),
    [target] => Ok(Command::Kill(lookup_kill_target(target)?)),
    _ => Err(CommandError::Syntax { usage }),
  }
}

/// Parses the arguments of `xp`.
fn parse_xp(args: &[&str]) -> Result<Command, CommandError> {
  match args {
    [op, unit] if *op == "query" => {
      let usage = "xp query <points|levels>";
      let unit = parse_unit(unit, usage)?;
      Ok(Command::Xp {
        op: XpOp::Query,
        unit,
        amount: 0,
      })
    }
    [op, amount] => xp_change(op, amount, "points"),
    [op, amount, unit] => xp_change(op, amount, unit),
    _ => Err(CommandError::Syntax {
      usage: "xp <add|set> <amount> [points|levels]",
    }),
  }
}

/// Parses the add or set form of `xp`.
fn xp_change(
  op: &str,
  amount: &str,
  unit: &str,
) -> Result<Command, CommandError> {
  let usage = "xp <add|set> <amount> [points|levels]";
  let op = XpOp::from_name(op)
    .filter(|op| *op != XpOp::Query)
    .ok_or(CommandError::Syntax { usage })?;
  let amount = parse_i64(amount, usage)?;
  let unit = parse_unit(unit, usage)?;
  Ok(Command::Xp { op, unit, amount })
}

/// Parses the arguments of `tp`.
fn parse_tp(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "tp <x> <y> <z>";
  match args {
    [x, y, z] => Ok(Command::Tp([
      CoordArg::parse(x, usage)?,
      CoordArg::parse(y, usage)?,
      CoordArg::parse(z, usage)?,
    ])),
    _ => Err(CommandError::Syntax { usage }),
  }
}

/// Parses the arguments of `setblock`.
fn parse_setblock(
  args: &[&str],
  content: &Content,
) -> Result<Command, CommandError> {
  let usage = "setblock <x> <y> <z> <block>";
  match args {
    [x, y, z, block] => Ok(Command::SetBlock {
      at: [
        CoordArg::parse(x, usage)?,
        CoordArg::parse(y, usage)?,
        CoordArg::parse(z, usage)?,
      ],
      state: parse_block_state(block, content)?,
    }),
    _ => Err(CommandError::Syntax { usage }),
  }
}

/// Parses the arguments of `fill`.
fn parse_fill(
  args: &[&str],
  content: &Content,
) -> Result<Command, CommandError> {
  let usage = "fill <x1> <y1> <z1> <x2> <y2> <z2> <block>";
  match args {
    [x1, y1, z1, x2, y2, z2, block] => Ok(Command::Fill {
      from: [
        CoordArg::parse(x1, usage)?,
        CoordArg::parse(y1, usage)?,
        CoordArg::parse(z1, usage)?,
      ],
      to: [
        CoordArg::parse(x2, usage)?,
        CoordArg::parse(y2, usage)?,
        CoordArg::parse(z2, usage)?,
      ],
      state: parse_block_state(block, content)?,
    }),
    _ => Err(CommandError::Syntax { usage }),
  }
}

/// Parses a block name with its optional property list (Spec 4.1).
fn parse_block_state(
  text: &str,
  content: &Content,
) -> Result<BlockStateId, CommandError> {
  content
    .blocks
    .parse_state(text)
    .map_err(|err| CommandError::Failed(err.to_string()))
}

/// Parses the arguments of `effect`.
fn parse_effect(args: &[&str]) -> Result<Command, CommandError> {
  let give = "effect give <effect> <ticks|infinite> [amplifier]";
  match args {
    ["clear"] => Ok(Command::EffectClear(None)),
    ["clear", effect] => {
      Ok(Command::EffectClear(Some(lookup_effect(effect)?)))
    }
    ["give", effect, ticks] => give_effect(effect, ticks, 0, give),
    ["give", effect, ticks, amplifier] => {
      let amplifier =
        parse_bounded(amplifier, give, "amplifier", 0, i64::from(u8::MAX))?;
      let amplifier = u8::try_from(amplifier)
        .expect("the amplifier was bounded to u8 above");
      give_effect(effect, ticks, amplifier, give)
    }
    _ => Err(CommandError::Syntax {
      usage: "effect <give|clear> ...",
    }),
  }
}

/// Builds the give form of `effect` from its name and ticks.
fn give_effect(
  effect: &str,
  ticks: &str,
  amplifier: u8,
  usage: &'static str,
) -> Result<Command, CommandError> {
  let effect = lookup_effect(effect)?;
  let duration = if ticks == "infinite" {
    None
  } else {
    Some(parse_duration(ticks, usage)?)
  };
  Ok(Command::EffectGive {
    effect,
    duration,
    amplifier,
  })
}

/// Finds the status effect whose command word is `name`.
fn lookup_effect(name: &str) -> Result<StatusEffect, CommandError> {
  StatusEffect::ALL
    .into_iter()
    .find(|effect| effect_word(*effect) == name)
    .ok_or_else(|| CommandError::Failed(format!("Unknown effect: {name}")))
}

/// The command word of a status effect: its display name in lowercase
/// with underscores.
fn effect_word(effect: StatusEffect) -> String {
  effect.display_name().to_ascii_lowercase().replace(' ', "_")
}

/// Parses the arguments of `summon`.
fn parse_summon(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "summon <mob> [x y z]";
  match args {
    [mob] => Ok(Command::Summon {
      mob: lookup_mob(mob)?,
      at: None,
    }),
    [mob, x, y, z] => Ok(Command::Summon {
      mob: lookup_mob(mob)?,
      at: Some([
        CoordArg::parse(x, usage)?,
        CoordArg::parse(y, usage)?,
        CoordArg::parse(z, usage)?,
      ]),
    }),
    _ => Err(CommandError::Syntax { usage }),
  }
}

/// Parses the arguments of `locate`. The End City takes the name of the
/// spec's structure (L1410), with an underscore for its space (R567).
fn parse_locate(args: &[&str]) -> Result<Command, CommandError> {
  match args {
    ["stronghold"] => Ok(Command::LocateStronghold),
    ["end_city"] => Ok(Command::LocateEndCity),
    _ => Err(CommandError::Syntax {
      usage: "locate <stronghold|end_city>",
    }),
  }
}

/// Parses the arguments of `stronghold`.
fn parse_stronghold(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "stronghold <credit|uncredit> <level 1-5> \
<first|second|champion|all> | reveal | renew | reset | status";
  let level = |text: &str| -> Result<u8, CommandError> {
    let value = parse_bounded(text, usage, "level", 1, 5)?;
    Ok(u8::try_from(value).expect("the level was bounded to 1 to 5"))
  };
  let arena = |text: &str| -> Result<Option<u8>, CommandError> {
    match text {
      "first" | "1" => Ok(Some(0)),
      "second" | "2" => Ok(Some(1)),
      "champion" | "3" => Ok(Some(2)),
      "all" => Ok(None),
      _ => Err(CommandError::Syntax { usage }),
    }
  };
  let op = match args {
    ["credit", l, a] => StrongholdOp::Credit {
      level: level(l)?,
      arena: arena(a)?,
    },
    ["uncredit", l, a] => StrongholdOp::Uncredit {
      level: level(l)?,
      arena: arena(a)?,
    },
    ["reveal"] => StrongholdOp::Reveal,
    ["renew"] => StrongholdOp::Renew,
    ["reset"] => StrongholdOp::Reset,
    ["status"] => StrongholdOp::Status,
    _ => return Err(CommandError::Syntax { usage }),
  };
  Ok(Command::Stronghold(op))
}

/// Parses the arguments of `totem`. A name of several words is taken with
/// one space between them (R580).
fn parse_totem(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "totem <play [name]|stop|info>";
  let op = match args {
    ["play"] => TotemOp::Play(None),
    ["play", name @ ..] => TotemOp::Play(Some(name.join(" "))),
    ["stop"] => TotemOp::Stop,
    ["info"] => TotemOp::Info,
    _ => return Err(CommandError::Syntax { usage }),
  };
  Ok(Command::Totem(op))
}

/// Parses the arguments of `enchant`. Without a number the level is 1
/// (R590).
fn parse_enchant(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "enchant <enchantment> [level] | clear";
  let (word, level) = match args {
    ["clear"] => return Ok(Command::Enchant(EnchantOp::Clear)),
    ["clear", ..] => return Err(CommandError::Syntax { usage }),
    [word] => (*word, 1),
    [word, level] => (*word, parse_i64(level, usage)?),
    _ => return Err(CommandError::Syntax { usage }),
  };
  let enchantment =
    Enchantment::from_command_name(word).ok_or_else(|| {
      CommandError::Failed(format!("Unknown enchantment: {word}"))
    })?;
  let name = enchantment.display_name();
  let highest = enchantment.max_level();
  if level < 1 {
    return Err(CommandError::Failed(format!(
      "The lowest level of {name} is 1, not {level}"
    )));
  }
  if level > i64::from(highest) {
    return Err(CommandError::Failed(format!(
      "The highest level of {name} is {highest}, not {level}"
    )));
  }
  let level =
    u8::try_from(level).expect("the level was held to 1 to the highest");
  Ok(Command::Enchant(EnchantOp::Put(enchantment, level)))
}

/// Parses the arguments of `ship` (R600).
fn parse_ship(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "ship <board|rebuild|status|wake|sail <ticks>|home|house>";
  let op = match args {
    ["board"] => ShipOp::Board,
    ["rebuild"] => ShipOp::Rebuild,
    ["status"] => ShipOp::Status,
    ["wake"] => ShipOp::Wake,
    ["sail", ticks] => {
      let ticks =
        parse_bounded(ticks, usage, "ticks", 0, DURATION_MAX_TICKS)?;
      let ticks = u32::try_from(ticks)
        .expect("the ticks were bounded to 0 and more above");
      ShipOp::Sail(ticks)
    }
    ["home"] => ShipOp::Home,
    ["house"] => ShipOp::House,
    _ => return Err(CommandError::Syntax { usage }),
  };
  Ok(Command::Ship(op))
}

/// Parses the arguments of `dream`, which alone leads into the dream (R616).
fn parse_dream(args: &[&str]) -> Result<Command, CommandError> {
  let usage = "dream [wake|rebuild|status]";
  let op = match args {
    [] => DreamOp::Enter,
    ["wake"] => DreamOp::Wake,
    ["rebuild"] => DreamOp::Rebuild,
    ["status"] => DreamOp::Status,
    _ => return Err(CommandError::Syntax { usage }),
  };
  Ok(Command::Dream(op))
}

/// Parses the arguments of `dragon`, one arm for each of its forms
/// (`DragonOp::FORMS`; R640).
fn parse_dragon(
  args: &[&str],
  content: &Content,
) -> Result<Command, CommandError> {
  let word = args.first().map_or("", |word| *word);
  let usage = DragonOp::usage(word);
  let wrong = CommandError::Syntax { usage };
  // A number from 0 to `most`, which fits a byte.
  let count = |text: &str,
               what: &'static str,
               most: u8|
   -> Result<u8, CommandError> {
    let value = parse_bounded(text, usage, what, 0, i64::from(most))?;
    Ok(u8::try_from(value).expect("the number was bounded to a byte"))
  };
  let ticks = |text: &str| -> Result<u32, CommandError> {
    let value = parse_bounded(text, usage, "ticks", 0, DURATION_MAX_TICKS)?;
    Ok(u32::try_from(value).expect("the ticks were bounded above"))
  };
  let op = match args {
    ["status"] => DragonOp::Status,
    ["stage"] => DragonOp::Stage,
    ["harbour"] => DragonOp::Harbour,
    ["reset"] => DragonOp::Reset,
    ["come"] => DragonOp::Come,
    ["phase", "one"] => DragonOp::PhaseOne,
    ["phase", "two"] => DragonOp::PhaseTwo,
    ["tower", number, deed] => {
      let number = parse_bounded(number, usage, "tower", 1, 4)?;
      let number = u8::try_from(number).expect("it was bounded to 1 to 4");
      let deed = TowerDeed::from_name(deed).ok_or(wrong)?;
      DragonOp::Tower(number, deed)
    }
    ["heart", arrows] => DragonOp::Heart(count(arrows, "arrows", 5)?),
    ["end", "arrows"] => DragonOp::End { by_hand: false },
    ["end", "hand"] => DragonOp::End { by_hand: true },
    ["wreck"] => DragonOp::Wreck,
    ["gone"] => DragonOp::Gone,
    ["pose", "off"] => DragonOp::Pose(None),
    ["pose", pose] => {
      DragonOp::Pose(Some(PoseName::from_name(pose).ok_or(wrong)?))
    }
    ["pass"] => DragonOp::Pass { aside: false },
    ["pass", "aside"] => DragonOp::Pass { aside: true },
    ["fireball"] => DragonOp::Fireball,
    ["shades"] => DragonOp::Shades,
    ["bar", "locked", studs] => {
      DragonOp::Bar(Some(BarTrial::Locked(count(studs, "studs", 4)?)))
    }
    ["bar", "hearts", hearts] => {
      DragonOp::Bar(Some(BarTrial::Hearts(count(hearts, "hearts", 6)?)))
    }
    ["bar", "clock", left] => {
      DragonOp::Bar(Some(BarTrial::Clock(ticks(left)?)))
    }
    ["bar", "off"] => DragonOp::Bar(None),
    ["mood", mood] => {
      DragonOp::Mood(MoodName::from_name(mood).ok_or(wrong)?)
    }
    ["burst", kind] => {
      DragonOp::Burst(burst_kind(kind, content).ok_or(wrong)?)
    }
    ["music", "fight"] => DragonOp::Music(Some(MusicTrack::Fight)),
    ["music", "anger"] => DragonOp::Music(Some(MusicTrack::Anger)),
    ["music", "fall"] => DragonOp::Music(Some(MusicTrack::Fall)),
    ["music", "off"] => DragonOp::Music(None),
    ["score", scene] => {
      DragonOp::Score(ScoreScene::from_name(scene).ok_or(wrong)?, 0)
    }
    ["score", scene, tick] => {
      let scene = ScoreScene::from_name(scene).ok_or(wrong)?;
      DragonOp::Score(scene, ticks(tick)?)
    }
    _ => return Err(wrong),
  };
  Ok(Command::Dragon(op))
}

/// The burst whose word is `name`, or `None`. The rubble is Purpur, of which
/// the towers of the stage are built (APPROX, R640).
fn burst_kind(name: &str, content: &Content) -> Option<BurstKind> {
  let purpur = BlockKind::Rock(RockKind::PurpurBlock);
  match name {
    "rubble" => {
      Some(BurstKind::Rubble(content.blocks.default_state(purpur)))
    }
    "dust" => Some(BurstKind::Dust),
    "embers" => Some(BurstKind::Embers),
    "shards" => Some(BurstKind::Shards),
    "sparks" => Some(BurstKind::Sparks),
    _ => None,
  }
}

/// Parses `say`, whose message is the rest of the line.
fn parse_say(rest: &str) -> Result<Command, CommandError> {
  let message = rest.trim();
  if message.is_empty() {
    Err(CommandError::Syntax {
      usage: "say <message>",
    })
  } else {
    Ok(Command::Say(message.to_string()))
  }
}

/// Parses a whole number of ticks or a non-negative whole number.
fn parse_u64(text: &str, usage: &'static str) -> Result<u64, CommandError> {
  text
    .parse::<u64>()
    .map_err(|_| CommandError::Syntax { usage })
}

/// Parses a whole number, which may be negative.
fn parse_i64(text: &str, usage: &'static str) -> Result<i64, CommandError> {
  text
    .parse::<i64>()
    .map_err(|_| CommandError::Syntax { usage })
}

/// Parses a whole number that must lie in `min` to `max`.
fn parse_bounded(
  text: &str,
  usage: &'static str,
  what: &'static str,
  min: i64,
  max: i64,
) -> Result<i64, CommandError> {
  let value = parse_i64(text, usage)?;
  if (min..=max).contains(&value) {
    Ok(value)
  } else {
    Err(CommandError::OutOfRange { what, value })
  }
}

/// Parses a finite decimal number.
fn parse_finite(
  text: &str,
  usage: &'static str,
) -> Result<f64, CommandError> {
  match text.parse::<f64>() {
    Ok(value) if value.is_finite() => Ok(value),
    _ => Err(CommandError::Syntax { usage }),
  }
}

/// Parses a weather duration in ticks (Spec 1.5.2).
fn parse_duration(
  text: &str,
  usage: &'static str,
) -> Result<u32, CommandError> {
  let ticks = parse_bounded(text, usage, "duration", 1, DURATION_MAX_TICKS)?;
  Ok(u32::try_from(ticks).expect("the duration was bounded above"))
}

/// Parses an experience unit, `points` or `levels` (Spec 9.7.5).
fn parse_unit(
  text: &str,
  usage: &'static str,
) -> Result<XpUnit, CommandError> {
  XpUnit::from_name(text).ok_or(CommandError::Syntax { usage })
}

/// Parses a rule value: `true`, `false`, or a whole number.
fn parse_rule_value(
  text: &str,
  usage: &'static str,
) -> Result<GameRuleValue, CommandError> {
  match text {
    "true" => Ok(GameRuleValue::Bool(true)),
    "false" => Ok(GameRuleValue::Bool(false)),
    _ => {
      let value = parse_i64(text, usage)?;
      let number =
        i32::try_from(value).map_err(|_| CommandError::OutOfRange {
          what: "game rule value",
          value,
        })?;
      Ok(GameRuleValue::Int(number))
    }
  }
}

/// Finds the game rule named `name` (Spec 9.12).
fn lookup_rule(name: &str) -> Result<GameRuleKey, CommandError> {
  GameRuleKey::from_name(name)
    .ok_or_else(|| CommandError::UnknownRule(name.to_string()))
}

/// Finds the item named `name` in the content.
fn lookup_item(
  content: &Content,
  name: &str,
) -> Result<ItemId, CommandError> {
  content
    .items
    .by_name(name)
    .map_err(|err| CommandError::UnknownItem(err.name))
}

/// Finds the v1 mob named `name` (Spec 8.3).
fn lookup_mob(name: &str) -> Result<MobKind, CommandError> {
  MobKind::ALL
    .into_iter()
    .find(|mob| mob.name() == name)
    .ok_or_else(|| CommandError::UnknownMob(name.to_string()))
}

/// Whether `text` is a selector that names the sender.
fn is_self_selector(text: &str) -> bool {
  matches!(text, "@s" | "@p" | "@a" | "@r")
}

/// Finds the kill target named by a word or a selector.
fn lookup_kill_target(text: &str) -> Result<KillTarget, CommandError> {
  if text == "@e" {
    return Ok(KillTarget::Entities);
  }
  if is_self_selector(text) {
    return Ok(KillTarget::Sender);
  }
  KillTarget::from_name(text)
    .ok_or_else(|| CommandError::Failed(format!("No entity matches {text}")))
}

/// Accepts no target, or a selector that names the player.
fn check_player_target(target: Option<&str>) -> Result<(), CommandError> {
  match target {
    None => Ok(()),
    Some(text) if is_self_selector(text) => Ok(()),
    Some(text) => {
      Err(CommandError::Failed(format!("No player matches {text}")))
    }
  }
}

/// Sets the clock to a time of day, keeping the current day (Spec 1.4.1).
fn time_set(
  session: &mut Session,
  day_time: u64,
) -> Result<CommandOutput, CommandError> {
  let clock = &mut session.world.clock;
  let value = day_time % TICKS_PER_DAY;
  let day_start = clock.total_ticks - clock.day_time();
  let total = day_start.checked_add(value).ok_or_else(overflow)?;
  clock.set(total);
  Ok(CommandOutput::line(format!("Set the time to {value}")))
}

/// Moves the clock on by some ticks (Spec 9.13.2 (L4335)).
fn time_add(
  session: &mut Session,
  ticks: u64,
) -> Result<CommandOutput, CommandError> {
  let clock = &mut session.world.clock;
  let total = clock.total_after(ticks).ok_or_else(overflow)?;
  clock.set(total);
  Ok(CommandOutput::line(format!(
    "Added {ticks} ticks to the time"
  )))
}

/// Sets or reads the difficulty (Spec 9.11).
fn set_difficulty(
  session: &mut Session,
  level: Option<Difficulty>,
) -> Result<CommandOutput, CommandError> {
  let world = &mut session.world;
  match level {
    None => {
      let name = world.difficulty.name();
      Ok(CommandOutput::line(format!("The difficulty is {name}")))
    }
    Some(_) if world.difficulty_locked => {
      Err(CommandError::Failed("The difficulty is locked".to_string()))
    }
    Some(next) => {
      world.difficulty = next;
      let name = next.name();
      Ok(CommandOutput::line(format!("Set the difficulty to {name}")))
    }
  }
}

/// Gives the player `count` items, dropping what does not fit (Spec
/// 9.13.2 (L4303)).
///
/// # Errors
///
/// `Failed` for a second Super Ender Pearl: there is one for a player, and
/// one that lies on the ground would be no longer his (R693).
fn give(
  session: &mut Session,
  item: ItemId,
  count: u32,
) -> Result<CommandOutput, CommandError> {
  let content = session.world.content();
  let def = content.items.def(item);
  let name = def.name;
  let unique = def.kind == ItemKind::SuperEnderPearl;
  if unique && (count > 1 || session.player.has_super_pearl()) {
    return Err(CommandError::Failed(ONE_SUPER_PEARL.to_owned()));
  }
  let max = u32::from(def.max_stack);
  let feet = session.player.saved_feet();
  let mut left = count;
  while left > 0 {
    let n = left.min(max);
    left -= n;
    let n = u8::try_from(n).expect("a stack holds at most max_stack");
    let stack = ItemStack::new(item, n, content);
    if let Some(rest) = session.player.inventory.insert(stack, content) {
      session
        .entities
        .drop_stacks(feet, vec![rest], &mut session.rng);
    }
  }
  Ok(CommandOutput::line(format!(
    "Gave {count} {name} to the player"
  )))
}

/// Gives the player `count` potion items of the type `potion`, dropping
/// what does not fit (R547).
fn give_potion(
  session: &mut Session,
  item: ItemId,
  potion: PotionType,
  count: u32,
) -> Result<CommandOutput, CommandError> {
  let content = session.world.content();
  let def = content.items.def(item);
  let name = def.name;
  let max = u32::from(def.max_stack);
  let feet = session.player.saved_feet();
  let mut left = count;
  while left > 0 {
    let n = left.min(max);
    left -= n;
    let n = u8::try_from(n).expect("a stack holds at most max_stack");
    let stack =
      ItemStack::new(item, n, content).with_potion(potion, content);
    if let Some(rest) = session.player.inventory.insert(stack, content) {
      session
        .entities
        .drop_stacks(feet, vec![rest], &mut session.rng);
    }
  }
  let id = potion.registry_id();
  Ok(CommandOutput::line(format!(
    "Gave {count} {name} of {id} to the player"
  )))
}

/// Removes matching items, or only counts them when `max` is 0 (Spec
/// 9.13.2 (L4304)). It is the one thing that takes the Super Ender Pearl
/// from the player; the next way into the End gives him a new one (R693).
fn clear(
  session: &mut Session,
  item: Option<ItemId>,
  max: u32,
) -> Result<CommandOutput, CommandError> {
  let inventory = &mut session.player.inventory;
  if max == 0 {
    let found = count_items(inventory, item);
    Ok(CommandOutput::line(format!("Found {found} matching items")))
  } else {
    let removed = inventory.remove(item, max);
    Ok(CommandOutput::line(format!("Removed {removed} items")))
  }
}

/// Counts the items of one kind, or of every kind, in the inventory.
fn count_items(inventory: &PlayerInventory, item: Option<ItemId>) -> u32 {
  match item {
    Some(id) => inventory.count(id),
    None => (0..=PlayerInventory::PEARL)
      .filter_map(|i| inventory.slot(i))
      .map(|stack| u32::from(stack.count))
      .sum(),
  }
}

/// Removes the target: the player takes generic kill damage (Spec
/// 10.1.2 (L4580)), and entities are removed from the world (Spec
/// 9.13.2 (L4305)).
fn kill(
  session: &mut Session,
  target: KillTarget,
) -> Result<CommandOutput, CommandError> {
  let removed = match target {
    KillTarget::Sender => {
      let src = DamageSource::new(DamageType::GenericKill);
      let outcome = session
        .player
        .hurt(&src, f32::MAX, &mut session.world, &mut session.rng);
      usize::from(outcome.killed)
    }
    KillTarget::Entities => {
      // R564: a rider is lifted out of the boat before it goes, or he is
      // left at its seat, which lies in the ground on land.
      session.player.leave_boat(&session.world);
      let mut removed = 0_usize;
      for id in session.entities.ids() {
        if session.entities.remove(id).is_some() {
          removed += 1;
        }
      }
      removed
    }
  };
  Ok(CommandOutput::line(format!("Killed {removed} entities")))
}

/// Adds, sets, or reads the player's experience (Spec 9.7.5).
fn xp(
  session: &mut Session,
  op: XpOp,
  unit: XpUnit,
  amount: i64,
) -> Result<CommandOutput, CommandError> {
  let exp = &mut session.player.experience;
  let text = match (op, unit) {
    (XpOp::Query, XpUnit::Points) => {
      let points = points_toward_next(exp);
      format!("Player has {points} experience points")
    }
    (XpOp::Query, XpUnit::Levels) => {
      let level = exp.level;
      format!("Player has {level} experience levels")
    }
    (XpOp::Add, XpUnit::Points) => {
      let points = to_u32(amount, "points")?;
      exp.add_points(points);
      format!("Gave {points} experience points")
    }
    (XpOp::Add, XpUnit::Levels) => {
      let levels = to_i32(amount, "levels")?;
      exp.add_levels(levels);
      format!("Gave {levels} experience levels")
    }
    (XpOp::Set, XpUnit::Points) => {
      let points = to_u32(amount, "points")?;
      exp
        .set_points(points)
        .map_err(|err| CommandError::Failed(err.to_string()))?;
      format!("Set the experience points to {points}")
    }
    (XpOp::Set, XpUnit::Levels) => {
      let target = i64::from(to_u32(amount, "levels")?);
      let delta = target - i64::from(exp.level);
      exp.add_levels(to_i32(delta, "levels")?);
      format!("Set the experience level to {}", exp.level)
    }
  };
  Ok(CommandOutput::line(text))
}

/// Moves the player to the given coordinates (Spec 9.13.2 (L4314)). They
/// are those of the land: he is off an End ship by them, or in her when
/// they lie where she is seen now (R605).
fn teleport(
  session: &mut Session,
  coords: &[CoordArg; 3],
) -> Result<CommandOutput, CommandError> {
  let target = resolve_point(coords, session.place())?;
  let y = BlockPos::containing(target).y;
  if !session.world.dimension.heights.contains_y(y) {
    return Err(CommandError::OutOfRange {
      what: "y",
      value: i64::from(y),
    });
  }
  // A sleeper leaves his bed, and frees it while its chunk is loaded
  // (R572).
  session.player.wake_up(&mut session.world);
  let feet = session.own_space(target);
  let body = &mut session.player.body;
  body.pos = feet;
  body.prev_pos = feet;
  body.velocity = Vec3::ZERO;
  body.fall_distance = 0.0;
  body.on_ground = false;
  Ok(CommandOutput::line(format!(
    "Teleported the player to {:.2} {:.2} {:.2}",
    target.x, target.y, target.z
  )))
}

/// Creates a v1 mob at the given place of the land, or at the player's
/// feet. Where an End ship is seen it stands aboard her (R605).
fn summon(
  session: &mut Session,
  mob: MobKind,
  at: Option<[CoordArg; 3]>,
) -> Result<CommandOutput, CommandError> {
  let feet = match &at {
    Some(coords) => {
      session.own_space(resolve_point(coords, session.place())?)
    }
    None => session.player.body.pos,
  };
  session
    .entities
    .summon(
      mob,
      feet,
      SpawnReason::Command,
      &session.world,
      &mut session.rng,
    )
    .map_err(summon_failure)?;
  Ok(CommandOutput::line(format!("Summoned {}", mob.name())))
}

/// The reason a summon failed, as chat text.
fn summon_failure(err: SummonError) -> CommandError {
  let text = match err {
    SummonError::Obstructed => "The mob would overlap a solid block",
    SummonError::ChunkNotLoaded => "The chunk at that place is not loaded",
    SummonError::OutOfWorld => "That place is outside the world",
    SummonError::NoSpawnZone => "No hostile creature may appear there",
  };
  CommandError::Failed(text.to_string())
}

/// Changes the block at one position (Spec 9.13.2 (L4329)). It is one of
/// the land, or of the End ship that is seen there (R605).
fn set_block(
  session: &mut Session,
  at: [CoordArg; 3],
  state: BlockStateId,
) -> Result<CommandOutput, CommandError> {
  let point = resolve_point(&at, session.place())?;
  let pos = BlockPos::containing(point);
  let own = session.own_cell(pos, point - pos.center());
  session
    .world
    .set_block(own, state, SetBlockFlags::DEFAULT)
    .map_err(world_failure)?;
  let name = session.world.content().blocks.describe(state);
  Ok(CommandOutput::line(format!(
    "Set the block at {} {} {} to {name}",
    pos.x, pos.y, pos.z
  )))
}

/// Replaces every block in the box between two corners (Spec 9.13.2
/// (L4329)). Nothing changes unless every position is loaded and in
/// the height range.
///
/// The corners are places of the land, and each cell of the box is one of
/// the land or of the End ship that is seen there (R605).
fn fill(
  session: &mut Session,
  from: [CoordArg; 3],
  to: [CoordArg; 3],
  state: BlockStateId,
) -> Result<CommandOutput, CommandError> {
  let base = session.place();
  let corner = resolve_point(&from, base)?;
  let first = BlockPos::containing(corner);
  let second = BlockPos::containing(resolve_point(&to, base)?);
  let lo = BlockPos::new(
    first.x.min(second.x),
    first.y.min(second.y),
    first.z.min(second.z),
  );
  let hi = BlockPos::new(
    first.x.max(second.x),
    first.y.max(second.y),
    first.z.max(second.z),
  );
  let spans = [span(lo.x, hi.x), span(lo.y, hi.y), span(lo.z, hi.z)];
  let overflow = CommandError::OutOfRange {
    what: "blocks",
    value: i64::MAX,
  };
  let count = spans
    .iter()
    .try_fold(1_i64, |acc, n| acc.checked_mul(*n))
    .ok_or(overflow)?;
  if count > BLOCK_CHANGE_MAX {
    return Err(CommandError::OutOfRange {
      what: "blocks",
      value: count,
    });
  }
  let within = corner - first.center();
  let cells: Vec<BlockPos> = box_positions(lo, hi)
    .map(|pos| session.own_cell(pos, within))
    .collect();
  for &pos in &cells {
    if !session.world.dimension.heights.contains_y(pos.y) {
      return Err(CommandError::OutOfRange {
        what: "y",
        value: i64::from(pos.y),
      });
    }
    if session.world.block(pos).is_none() {
      return Err(world_failure(WorldError::ChunkNotLoaded(pos.chunk())));
    }
  }
  for pos in cells {
    session
      .world
      .set_block(pos, state, SetBlockFlags::DEFAULT)
      .map_err(world_failure)?;
  }
  let name = session.world.content().blocks.describe(state);
  Ok(CommandOutput::line(format!(
    "Filled {count} blocks with {name}"
  )))
}

/// The number of whole blocks from `lo` to `hi`, both included.
fn span(lo: i32, hi: i32) -> i64 {
  i64::from(hi) - i64::from(lo) + 1
}

/// Every position in the box from `lo` to `hi`, both corners included.
fn box_positions(
  lo: BlockPos,
  hi: BlockPos,
) -> impl Iterator<Item = BlockPos> {
  (lo.x..=hi.x).flat_map(move |x| {
    (lo.y..=hi.y)
      .flat_map(move |y| (lo.z..=hi.z).map(move |z| BlockPos::new(x, y, z)))
  })
}

/// The reason a world change failed, as chat text.
fn world_failure(err: WorldError) -> CommandError {
  CommandError::Failed(err.to_string())
}

/// Gives the player a status effect (Spec 9.13.2 (L4307), 10.9.1).
fn effect_give(
  session: &mut Session,
  effect: StatusEffect,
  duration: Option<u32>,
  amplifier: u8,
) -> Result<CommandOutput, CommandError> {
  let instance = EffectInstance {
    effect,
    amplifier,
    duration,
    ambient: false,
    show_particles: true,
    show_icon: true,
    hidden: None,
    elapsed: 0,
  };
  session.player.effects.add(instance);
  let name = effect.display_name();
  Ok(CommandOutput::line(format!("Gave {name} to the player")))
}

/// Removes one status effect, or every effect (Spec 9.13.2 (L4307)).
fn effect_clear(
  session: &mut Session,
  effect: Option<StatusEffect>,
) -> Result<CommandOutput, CommandError> {
  match effect {
    None => {
      session.player.effects.clear();
      Ok(CommandOutput::line("Cleared all effects".to_string()))
    }
    Some(effect) => {
      let name = effect.display_name();
      if session.player.effects.remove(effect) {
        Ok(CommandOutput::line(format!(
          "Removed {name} from the player"
        )))
      } else {
        Ok(CommandOutput::line(format!("The player has no {name}")))
      }
    }
  }
}

/// The error for a clock total that would pass the largest one a command
/// may set (`Clock::MAX_TOTAL`), or `u64::MAX`.
fn overflow() -> CommandError {
  CommandError::Failed("The time would pass the largest tick count".into())
}

/// The name of a weather kind, as the command spells it.
fn weather_name(kind: WeatherKind) -> &'static str {
  match kind {
    WeatherKind::Clear => "clear",
    WeatherKind::Rain => "rain",
    WeatherKind::Thunder => "thunder",
  }
}

/// A game rule value as the command shows it.
fn rule_text(value: GameRuleValue) -> String {
  match value {
    GameRuleValue::Bool(on) => on.to_string(),
    GameRuleValue::Int(number) => number.to_string(),
  }
}

/// The points toward the next level, rounded from the progress
/// fraction (Spec 9.7.1).
fn points_toward_next(exp: &Experience) -> u32 {
  let need = Experience::needed(exp.level);
  let points = (f64::from(exp.progress) * f64::from(need)).round();
  points as u32
}

/// Converts a number to `u32`, or reports it as out of range.
fn to_u32(value: i64, what: &'static str) -> Result<u32, CommandError> {
  u32::try_from(value).map_err(|_| CommandError::OutOfRange { what, value })
}

/// Converts a number to `i32`, or reports it as out of range.
fn to_i32(value: i64, what: &'static str) -> Result<i32, CommandError> {
  i32::try_from(value).map_err(|_| CommandError::OutOfRange { what, value })
}

/// Resolves three coordinates against the player's position.
///
/// Every command that takes a position reads it here, so none hands the
/// block grid a point that `BlockPos::containing` panics on (R572).
///
/// # Errors
///
/// `OutOfRange` when a coordinate lies beyond the world limits of Spec
/// 1.1.1 (L57): 30,000,000 blocks along X and Z, 20,000,000 along Y.
fn resolve_point(
  coords: &[CoordArg; 3],
  base: Vec3,
) -> Result<Vec3, CommandError> {
  let point = Vec3::new(
    coords[0].resolve(base.x),
    coords[1].resolve(base.y),
    coords[2].resolve(base.z),
  );
  let side = f64::from(HORIZONTAL_LIMIT);
  let axes = [
    ("x", point.x, side),
    ("y", point.y, VERTICAL_LIMIT),
    ("z", point.z, side),
  ];
  for (what, coordinate, limit) in axes {
    if !(-limit..=limit).contains(&coordinate) {
      // The cast saturates, so a far coordinate reads as the end of i64.
      let value = coordinate as i64;
      return Err(CommandError::OutOfRange { what, value });
    }
  }
  Ok(point)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn parse(line: &str) -> Result<Command, CommandError> {
    Command::parse(line, Content::get())
  }

  #[test]
  fn spec_9_13_1_seed_takes_no_arguments() {
    assert_eq!(parse("seed"), Ok(Command::Seed));
    assert_eq!(parse("seed 1"), Err(CommandError::Syntax { usage: "seed" }));
  }

  #[test]
  fn blank_lines_are_empty() {
    assert_eq!(parse("   "), Err(CommandError::Empty));
  }

  #[test]
  fn names_outside_the_v1_set_are_unknown() {
    assert_eq!(
      parse("help"),
      Err(CommandError::Unknown("help".to_string()))
    );
  }

  #[test]
  fn spec_9_13_2_time_set_takes_a_marker() {
    assert_eq!(
      parse("time set day"),
      Ok(Command::TimeSet(TimeMarker::Day.ticks()))
    );
  }

  #[test]
  fn issue_case_insensitive_commands_names_and_keywords_ignore_case() {
    assert_eq!(parse("Seed"), Ok(Command::Seed));
    assert_eq!(
      parse("TIME SET DAY"),
      Ok(Command::TimeSet(TimeMarker::Day.ticks()))
    );
    assert_eq!(
      parse("GameMode Creative"),
      Ok(Command::SetGameMode(GameMode::Creative))
    );
  }

  #[test]
  fn issue_case_insensitive_commands_say_keeps_its_message() {
    assert_eq!(
      parse("Say Hello There"),
      Ok(Command::Say("Hello There".to_string()))
    );
  }

  #[test]
  fn spec_9_10_gamemode_takes_a_mode_and_a_self_target() {
    assert_eq!(
      parse("gamemode creative"),
      Ok(Command::SetGameMode(GameMode::Creative))
    );
    assert_eq!(
      parse("gamemode creative @s"),
      Ok(Command::SetGameMode(GameMode::Creative))
    );
    assert!(matches!(
      parse("gamemode fly"),
      Err(CommandError::Syntax { .. })
    ));
  }

  #[test]
  fn spec_11_4_1_seed_is_level_0_and_the_rest_level_2() {
    assert_eq!(Command::Seed.needed(), PermissionLevel::All);
    assert_eq!(
      Command::SetGameMode(GameMode::Survival).needed(),
      PermissionLevel::GameMaster
    );
    assert_eq!(
      parse("say hi").map(|c| c.needed()),
      Ok(PermissionLevel::GameMaster)
    );
  }

  #[test]
  fn r580_totem_plays_stops_and_lists_at_level_2() {
    let totem = |op| -> Result<Command, CommandError> {
      Ok(Command::Totem(op))
    };
    assert_eq!(parse("totem play"), totem(TotemOp::Play(None)));
    let named = TotemOp::Play(Some("my dance".to_string()));
    assert_eq!(parse("Totem PLAY My  Dance"), totem(named));
    assert_eq!(parse("totem stop"), totem(TotemOp::Stop));
    assert_eq!(parse("totem info"), totem(TotemOp::Info));
    for line in ["totem", "totem pop", "totem stop now", "totem info a"] {
      let result = parse(line);
      assert!(matches!(result, Err(CommandError::Syntax { .. })), "{line}");
    }
    assert_eq!(
      Command::Totem(TotemOp::Info).needed(),
      PermissionLevel::GameMaster
    );
  }

  #[test]
  fn r590_enchant_takes_a_name_with_a_level_or_clear_at_level_2() {
    let put = |e, level| -> Result<Command, CommandError> {
      Ok(Command::Enchant(EnchantOp::Put(e, level)))
    };
    let sharpness = Enchantment::Sharpness;
    assert_eq!(parse("enchant sharpness"), put(sharpness, 1));
    assert_eq!(parse("enchant sharpness 5"), put(sharpness, 5));
    assert_eq!(parse("Enchant minecraft:Sharpness 2"), put(sharpness, 2));
    let curse = Enchantment::CurseOfBinding;
    assert_eq!(parse("enchant curse_of_binding"), put(curse, 1));
    let clear = Command::Enchant(EnchantOp::Clear);
    assert_eq!(parse("enchant clear"), Ok(clear.clone()));
    assert_eq!(clear.needed(), PermissionLevel::GameMaster);
    for line in [
      "enchant",
      "enchant clear 1",
      "enchant sharpness five",
      "enchant sharpness 1 2",
    ] {
      let result = parse(line);
      assert!(matches!(result, Err(CommandError::Syntax { .. })), "{line}");
    }
    for line in ["enchant sharpness 0", "enchant sharpness 6"] {
      let result = parse(line);
      assert!(matches!(result, Err(CommandError::Failed(_))), "{line}");
    }
  }

  #[test]
  fn r600_ship_takes_its_seven_words_at_level_2() {
    let words = [
      ("ship board", ShipOp::Board),
      ("Ship REBUILD", ShipOp::Rebuild),
      ("ship status", ShipOp::Status),
      ("ship wake", ShipOp::Wake),
      ("ship sail 0", ShipOp::Sail(0)),
      ("ship sail 2400", ShipOp::Sail(2_400)),
      ("ship home", ShipOp::Home),
      ("ship house", ShipOp::House),
    ];
    for (line, op) in words {
      assert_eq!(parse(line), Ok(Command::Ship(op)), "{line}");
      let needed = Command::Ship(op).needed();
      assert_eq!(needed, PermissionLevel::GameMaster, "{line}");
    }
    for line in ["ship", "ship sail", "ship board now", "ship sail soon"] {
      let result = parse(line);
      assert!(matches!(result, Err(CommandError::Syntax { .. })), "{line}");
    }
    assert_eq!(
      parse("ship sail -1"),
      Err(CommandError::OutOfRange {
        what: "ticks",
        value: -1,
      })
    );
  }

  #[test]
  fn r616_dream_takes_its_three_words_or_none_at_level_2() {
    let words = [
      ("dream", DreamOp::Enter),
      ("dream wake", DreamOp::Wake),
      ("Dream REBUILD", DreamOp::Rebuild),
      ("dream status", DreamOp::Status),
    ];
    for (line, op) in words {
      assert_eq!(parse(line), Ok(Command::Dream(op)), "{line}");
      let needed = Command::Dream(op).needed();
      assert_eq!(needed, PermissionLevel::GameMaster, "{line}");
    }
    for line in ["dream on", "dream wake up", "dream rebuild 1"] {
      let result = parse(line);
      assert!(matches!(result, Err(CommandError::Syntax { .. })), "{line}");
    }
  }

  /// The lines that the form `form` of `dragon` stands for, each word of it
  /// in turn, and 7 for a number (R640).
  fn typed_out(form: &str) -> Vec<String> {
    let mut lines = vec![String::new()];
    for part in form.split(' ') {
      let part = part.replace('#', "7");
      lines = lines
        .iter()
        .flat_map(|line| {
          part.split('|').map(move |word| format!("{line} {word}"))
        })
        .collect();
    }
    lines
  }

  #[test]
  fn r640_every_form_of_dragon_is_parsed_at_level_2() {
    let mut ops: Vec<DragonOp> = Vec::new();
    for form in DragonOp::FORMS {
      for line in typed_out(form) {
        let Ok(Command::Dragon(op)) = parse(&line) else {
          panic!("{line}: {:?}", parse(&line));
        };
        assert!(!ops.contains(&op), "{line} is no news");
        let needed = Command::Dragon(op).needed();
        assert_eq!(needed, PermissionLevel::GameMaster, "{line}");
        ops.push(op);
      }
    }
    // Nine forms of one word, 2 phases, 4 towers by 5 deeds, 6 hearts, 2
    // ends, 8 poses, a pass aside, 5 and 7 bars, a clock and no bar, 8
    // moods, 5 bursts, 4 musics and 5 scenes.
    assert_eq!(ops.len(), 84);
  }

  #[test]
  fn r640_the_dragon_command_takes_its_words_and_numbers_and_no_others() {
    let words = [
      ("dragon status", DragonOp::Status),
      ("Dragon STAGE", DragonOp::Stage),
      ("dragon tower 1 glass", DragonOp::Tower(1, TowerDeed::Glass)),
      ("dragon tower 2 push", DragonOp::Tower(2, TowerDeed::Push)),
      ("dragon tower 4 down", DragonOp::Tower(4, TowerDeed::Down)),
      ("dragon heart 5", DragonOp::Heart(5)),
      ("dragon end hand", DragonOp::End { by_hand: true }),
      ("dragon pose smile", DragonOp::Pose(Some(PoseName::Smile))),
      ("dragon pose off", DragonOp::Pose(None)),
      ("dragon pass", DragonOp::Pass { aside: false }),
      ("dragon bar locked 0", DragonOp::Bar(Some(BarTrial::Locked(0)))),
      ("dragon bar clock 400", DragonOp::Bar(Some(BarTrial::Clock(400)))),
      ("dragon mood hush", DragonOp::Mood(MoodName::Hush)),
      ("dragon burst dust", DragonOp::Burst(BurstKind::Dust)),
      ("dragon music fall", DragonOp::Music(Some(MusicTrack::Fall))),
      ("dragon score hand", DragonOp::Score(ScoreScene::Hand, 0)),
      ("dragon score wreck 60", DragonOp::Score(ScoreScene::Wreck, 60)),
    ];
    for (line, op) in words {
      assert_eq!(parse(line), Ok(Command::Dragon(op)), "{line}");
    }
    for line in [
      "dragon",
      "dragon on",
      "dragon status now",
      "dragon phase three",
      "dragon tower 1",
      "dragon tower 1 up",
      "dragon tower one glass",
      "dragon heart",
      "dragon end",
      "dragon pose sit",
      "dragon pass by",
      "dragon bar locked",
      "dragon bar 3",
      "dragon mood off",
      "dragon burst sand",
      "dragon music on",
      "dragon score",
      "dragon score wreck soon",
    ] {
      let result = parse(line);
      assert!(matches!(result, Err(CommandError::Syntax { .. })), "{line}");
    }
    for (line, what, value) in [
      ("dragon tower 0 glass", "tower", 0),
      ("dragon tower 5 glass", "tower", 5),
      ("dragon heart 6", "arrows", 6),
      ("dragon bar locked 5", "studs", 5),
      ("dragon bar hearts 7", "hearts", 7),
      ("dragon bar clock -1", "ticks", -1),
    ] {
      let want = Err(CommandError::OutOfRange { what, value });
      assert_eq!(parse(line), want, "{line}");
    }
  }

  #[test]
  fn spec_9_13_2_give_bounds_the_count() {
    assert_eq!(
      parse("give nonsense 1"),
      Err(CommandError::UnknownItem("nonsense".to_string()))
    );
    assert!(matches!(
      parse("give iron_ingot 0"),
      Err(CommandError::OutOfRange {
        what: "count",
        value: 0
      })
    ));
  }

  #[test]
  fn r547_give_takes_a_potion_type_after_a_colon() {
    let c = Content::get();
    let want = PotionType::from_registry_id("strong_healing")
      .expect("a potion type");
    assert_eq!(
      parse("give splash_potion:strong_healing 2"),
      Ok(Command::GivePotion {
        item: c.items.id(haiku_content::ItemKind::SplashPotion),
        potion: want,
        count: 2,
      })
    );
    assert!(parse("give stick:healing").is_err(), "a stick is no potion");
    assert!(parse("give potion:decay").is_err(), "no such potion");
    let arrow = parse("give tipped_arrow:long_poison");
    assert!(matches!(arrow, Ok(Command::GivePotion { count: 1, .. })));
  }

  #[test]
  fn spec_9_13_2_tp_reads_relative_coordinates() {
    assert_eq!(
      parse("tp ~ 64 ~-2.5"),
      Ok(Command::Tp([
        CoordArg::Relative(0.0),
        CoordArg::Absolute(64.0),
        CoordArg::Relative(-2.5),
      ]))
    );
  }

  #[test]
  fn spec_9_7_5_xp_defaults_to_points() {
    assert_eq!(
      parse("xp add 5"),
      Ok(Command::Xp {
        op: XpOp::Add,
        unit: XpUnit::Points,
        amount: 5,
      })
    );
  }

  #[test]
  fn spec_9_12_gamerule_parses_on_off_values() {
    assert_eq!(
      parse("gamerule advance_time false"),
      Ok(Command::GameRuleSet {
        rule: GameRuleKey::AdvanceTime,
        value: GameRuleValue::Bool(false),
      })
    );
  }

  #[test]
  fn say_keeps_the_inner_spacing() {
    assert_eq!(
      parse("say hello  there"),
      Ok(Command::Say("hello  there".to_string()))
    );
  }

  #[test]
  fn spec_9_13_2_setblock_reads_a_block_state() {
    let stone = Content::get()
      .blocks
      .parse_state("stone")
      .expect("stone is a block");
    assert_eq!(
      parse("setblock 1 2 3 stone"),
      Ok(Command::SetBlock {
        at: [
          CoordArg::Absolute(1.0),
          CoordArg::Absolute(2.0),
          CoordArg::Absolute(3.0),
        ],
        state: stone,
      })
    );
    assert!(matches!(
      parse("setblock 1 2 3 not_a_block"),
      Err(CommandError::Failed(_))
    ));
  }

  #[test]
  fn spec_9_13_2_fill_needs_two_corners_and_a_block() {
    assert!(matches!(
      parse("fill 0 0 0 1 1 stone"),
      Err(CommandError::Syntax { .. })
    ));
    assert!(matches!(
      parse("fill 0 0 0 1 1 1 stone"),
      Ok(Command::Fill { .. })
    ));
  }

  #[test]
  fn spec_9_13_2_effect_takes_ticks_or_infinite() {
    assert_eq!(
      parse("effect give poison infinite 1"),
      Ok(Command::EffectGive {
        effect: StatusEffect::Poison,
        duration: None,
        amplifier: 1,
      })
    );
    assert_eq!(
      parse("effect give hunger 200"),
      Ok(Command::EffectGive {
        effect: StatusEffect::Hunger,
        duration: Some(200),
        amplifier: 0,
      })
    );
    assert_eq!(parse("effect clear"), Ok(Command::EffectClear(None)));
    assert_eq!(
      parse("effect clear fire_resistance"),
      Ok(Command::EffectClear(Some(StatusEffect::FireResistance)))
    );
    assert!(matches!(
      parse("effect give poison 0"),
      Err(CommandError::OutOfRange {
        what: "duration",
        value: 0
      })
    ));
    assert!(matches!(
      parse("effect give nothing 5"),
      Err(CommandError::Failed(_))
    ));
  }

  #[test]
  fn r678_the_effect_command_knows_haste_with_its_level() {
    // The amplifier is the level less one, as for every effect.
    let give = |duration, amplifier| -> Result<Command, CommandError> {
      Ok(Command::EffectGive {
        effect: StatusEffect::Haste,
        duration,
        amplifier,
      })
    };
    assert_eq!(parse("effect give haste 600"), give(Some(600), 0));
    assert_eq!(parse("effect give haste 600 1"), give(Some(600), 1));
    assert_eq!(parse("effect give haste infinite 4"), give(None, 4));
    let clear = Command::EffectClear(Some(StatusEffect::Haste));
    assert_eq!(parse("effect clear haste"), Ok(clear));
  }

  #[test]
  fn r575_only_a_command_gives_the_hero_of_the_village() {
    // Raids do not exist, so its prices and gifts are tried with this.
    assert_eq!(
      parse("effect give hero_of_the_village infinite 4"),
      Ok(Command::EffectGive {
        effect: StatusEffect::HeroOfTheVillage,
        duration: None,
        amplifier: 4,
      })
    );
  }

  #[test]
  fn r572_time_rate_refuses_a_rate_that_would_overflow_the_clock() {
    assert_eq!(
      parse("time rate 1000000"),
      Ok(Command::TimeRate(Clock::MAX_RATE))
    );
    for bad in ["time rate 1e30", "time rate 1000001", "time rate 0"] {
      assert!(
        matches!(parse(bad), Err(CommandError::Syntax { .. })),
        "{bad}"
      );
    }
  }
}
