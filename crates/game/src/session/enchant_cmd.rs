//! The command `enchant`: puts an enchantment on the item in the main
//! hand, or takes them all off (Spec 9.13.2, R590;
//! features/enchanting.md).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, Enchantment, ItemKind};
use haiku_items::{Hand, ItemStack};

use super::Session;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::enchant_op::EnchantOp;
use crate::screen_layout::enchant_text;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The reply when the main hand is empty (own text, R590).
const EMPTY_HAND: &str = "There is no item in the main hand";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Runs the command `enchant` on the item in the main hand. A command
  /// that is refused changes nothing.
  ///
  /// # Errors
  ///
  /// `Failed` for an empty hand and for what `put_on` and `take_off`
  /// refuse, each with a text of its own.
  pub(crate) fn enchant_command(
    &mut self,
    op: EnchantOp,
  ) -> Result<CommandOutput, CommandError> {
    let content = self.world.content();
    let hand = self.player.inventory.hand_mut(Hand::Main);
    let Some(held) = hand.as_ref() else {
      return Err(refused(EMPTY_HAND.to_owned()));
    };
    let (stack, text) = match op {
      EnchantOp::Put(enchantment, level) => {
        put_on(held, enchantment, level, content)?
      }
      EnchantOp::Clear => take_off(held, content)?,
    };
    *hand = Some(stack);
    Ok(CommandOutput::line(text))
  }
}

/// `held` with `enchantment` at `level`, and the reply. A level that is
/// there already is replaced, whichever of the two is higher. A Book
/// becomes an Enchanted Book, as at the Enchanting Table (L3090), and
/// keeps its name and its prior work.
///
/// # Errors
///
/// `Failed`, in this order: for an item that cannot take the enchantment;
/// for one of a stack of several, which the anvil refuses (L2993); and
/// for an enchantment that conflicts with one on the item (L4801).
fn put_on(
  held: &ItemStack,
  enchantment: Enchantment,
  level: u8,
  c: &Content,
) -> Result<(ItemStack, String), CommandError> {
  let mut out = held.clone();
  if held.def(c).kind == ItemKind::Book {
    out.item = c.items.id(ItemKind::EnchantedBook);
  }
  let word = enchantment.display_name();
  let item = held.def(c).display_name;
  if !enchantment.applies_to(out.def(c).kind) {
    return Err(refused(format!("{word} cannot be put on {item}")));
  }
  if held.count > 1 {
    let count = held.count;
    return Err(refused(format!(
      "Only a single item can be enchanted, not a stack of {count}"
    )));
  }
  let mut enchants = std::mem::take(&mut out.enchants);
  let rival = enchants.iter().find(|(e, _)| e.conflicts_with(enchantment));
  if let Some((rival, _)) = rival {
    let rival = rival.display_name();
    return Err(refused(format!(
      "{word} conflicts with {rival} on {item}"
    )));
  }
  match enchants.iter_mut().find(|(e, _)| *e == enchantment) {
    Some(there) => there.1 = level,
    None => enchants.push((enchantment, level)),
  }
  let name = enchant_text(enchantment, level);
  let text = format!("Put {name} on {item}");
  Ok((out.with_enchants(enchants, c), text))
}

/// `held` without an enchantment, and the reply. An Enchanted Book becomes
/// a Book, as at the Grindstone (L3065).
///
/// # Errors
///
/// `Failed` for an item with no enchantment.
fn take_off(
  held: &ItemStack,
  c: &Content,
) -> Result<(ItemStack, String), CommandError> {
  let def = held.def(c);
  let item = def.display_name;
  if held.enchants.is_empty() {
    return Err(refused(format!("{item} has no enchantment")));
  }
  let mut out = held.clone();
  out.enchants.clear();
  if def.kind == ItemKind::EnchantedBook {
    out.item = c.items.id(ItemKind::Book);
  }
  Ok((out, format!("Took every enchantment off {item}")))
}

/// The error of a command that is refused for the reason `text`.
fn refused(text: String) -> CommandError {
  CommandError::Failed(text)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{
    ArmorMaterial, ArmorPiece, StatusEffect, ToolKind, ToolMaterial,
  };

  use super::super::stronghold_fixture::{open, reopen, scratch};
  use super::*;
  use crate::command::Command;

  /// The item kind of a Diamond Sword.
  const SWORD: ItemKind =
    ItemKind::Tool(ToolKind::Sword, ToolMaterial::Diamond);

  /// Runs the command line and returns its one line, or the text of the
  /// error.
  fn run(session: &mut Session, line: &str) -> Result<String, String> {
    let output = Command::parse(line, Content::get())
      .and_then(|command| command.execute(session))
      .map_err(|error| error.to_string())?;
    assert_eq!(output.lines.len(), 1, "{line} says one line");
    Ok(output.lines[0].clone())
  }

  /// Puts `stack` into the main hand.
  fn hold(session: &mut Session, stack: Option<ItemStack>) {
    *session.player.inventory.hand_mut(Hand::Main) = stack;
  }

  /// The stack in the main hand.
  fn held(session: &Session) -> ItemStack {
    let hand = session.player.inventory.hand(Hand::Main);
    hand.expect("the hand holds an item").clone()
  }

  /// One item of `kind`.
  fn one(kind: ItemKind) -> ItemStack {
    ItemStack::of(kind, 1, Content::get())
  }

  /// Runs `line`, which has to be refused with `text` and to leave the
  /// hand as it is.
  fn refuses(session: &mut Session, line: &str, text: &str) {
    let before = session.player.inventory.hand(Hand::Main).cloned();
    assert_eq!(run(session, line), Err(text.to_string()), "{line}");
    let after = session.player.inventory.hand(Hand::Main).cloned();
    assert_eq!(after, before, "{line} changes nothing");
  }

  #[test]
  fn r590_enchant_puts_levels_on_the_held_item_and_a_save_keeps_them() {
    let dir = scratch("r590_put");
    let mut session = open(&dir);
    hold(&mut session, Some(one(SWORD)));
    let got = run(&mut session, "enchant sharpness");
    assert_eq!(got, Ok("Put Sharpness I on Diamond Sword".to_string()));
    let got = run(&mut session, "enchant minecraft:unbreaking 3");
    assert_eq!(got, Ok("Put Unbreaking III on Diamond Sword".to_string()));
    // A level that is there is replaced, upwards and downwards.
    for level in [5, 2] {
      let line = format!("Enchant SHARPNESS {level}");
      run(&mut session, &line).expect("the sword takes it");
      assert_eq!(held(&session).level_of(Enchantment::Sharpness), level);
    }
    // An enchantment of one level reads without a numeral.
    let got = run(&mut session, "enchant mending");
    assert_eq!(got, Ok("Put Mending on Diamond Sword".to_string()));
    let sword = held(&session);
    let wanted = vec![
      (Enchantment::Sharpness, 2),
      (Enchantment::Unbreaking, 3),
      (Enchantment::Mending, 1),
    ];
    assert_eq!(sword.enchants, wanted);
    assert!(sword.shimmers(Content::get()));
    session.close().expect("closes");
    let mut again = reopen(&dir);
    assert_eq!(held(&again), sword, "the save has the enchantments");
    let got = run(&mut again, "enchant clear");
    let off = "Took every enchantment off Diamond Sword";
    assert_eq!(got, Ok(off.to_string()));
    assert_eq!(held(&again), one(SWORD));
    again.close().expect("closes");
  }

  #[test]
  fn r676_the_experience_command_mends_nothing() {
    // L4086, L4878: it is an orb that mends. The command has none.
    let mut session = open(&scratch("r676_command"));
    hold(&mut session, Some(one(SWORD)));
    run(&mut session, "enchant mending").expect("the sword takes it");
    let sword = session.player.inventory.hand_mut(Hand::Main).as_mut();
    sword.expect("the sword is in the hand").damage = 50;
    run(&mut session, "xp add 10").expect("the points are given");
    assert_eq!(session.player.experience.total, 10);
    assert_eq!(held(&session).damage, 50);
    session.close().expect("closes");
  }

  #[test]
  fn r678_a_command_gives_haste_with_a_level_and_a_save_keeps_it() {
    let dir = scratch("r678_haste");
    let haste = |session: &Session| -> Option<(u8, Option<u32>)> {
      let effect = session.player.effects.get(StatusEffect::Haste);
      effect.map(|e| (e.amplifier, e.duration))
    };
    let mut session = open(&dir);
    let got = run(&mut session, "effect give haste infinite 1");
    assert_eq!(got, Ok("Gave Haste to the player".to_string()));
    assert_eq!(haste(&session), Some((1, None)));
    session.close().expect("closes");
    let mut again = reopen(&dir);
    assert_eq!(haste(&again), Some((1, None)), "the save has the effect");
    let got = run(&mut again, "effect clear haste");
    assert_eq!(got, Ok("Removed Haste from the player".to_string()));
    assert_eq!(haste(&again), None);
    again.close().expect("closes");
  }

  #[test]
  fn r590_each_refusal_has_a_text_of_its_own_and_changes_nothing() {
    let c = Content::get();
    let mut session = open(&scratch("r590_refuse"));
    refuses(&mut session, "enchant sharpness", EMPTY_HAND);
    refuses(&mut session, "enchant clear", EMPTY_HAND);
    let smiting = one(SWORD).with_enchants(vec![(Enchantment::Smite, 2)], c);
    hold(&mut session, Some(smiting));
    for (line, text) in [
      ("enchant sharpnes", "Unknown enchantment: sharpnes"),
      ("enchant other:smite", "Unknown enchantment: other:smite"),
      ("enchant smite 0", "The lowest level of Smite is 1, not 0"),
      ("enchant smite -3", "The lowest level of Smite is 1, not -3"),
      ("enchant smite 6", "The highest level of Smite is 5, not 6"),
      ("enchant mending 2", "The highest level of Mending is 1, not 2"),
      ("enchant power", "Power cannot be put on Diamond Sword"),
      (
        "enchant sharpness 5",
        "Sharpness conflicts with Smite on Diamond Sword",
      ),
    ] {
      refuses(&mut session, line, text);
    }
    hold(&mut session, Some(one(ItemKind::Stick)));
    let text = "Unbreaking cannot be put on Stick";
    refuses(&mut session, "enchant unbreaking", text);
    refuses(&mut session, "enchant clear", "Stick has no enchantment");
    hold(&mut session, Some(ItemStack::of(ItemKind::Book, 3, c)));
    let text = "Only a single item can be enchanted, not a stack of 3";
    refuses(&mut session, "enchant smite", text);
    // R666: the armour of a kit takes one as any other does.
    let helmet = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron);
    hold(&mut session, Some(one(helmet).with_vanishing(c)));
    run(&mut session, "enchant protection 4").expect("it is ordinary");
    assert_eq!(held(&session).level_of(Enchantment::Protection), 4);
    assert!(held(&session).vanishes_on_death(), "beside its curse");
    session.close().expect("closes");
  }

  #[test]
  fn r590_a_book_turns_into_an_enchanted_book_and_back() {
    let c = Content::get();
    let mut session = open(&scratch("r590_book"));
    let mut book = one(ItemKind::Book);
    book.name = Some("Notes".to_string());
    hold(&mut session, Some(book.clone()));
    let got = run(&mut session, "enchant power 4");
    assert_eq!(got, Ok("Put Power IV on Book".to_string()));
    let stored = held(&session);
    assert_eq!(stored.def(c).kind, ItemKind::EnchantedBook);
    assert_eq!(stored.enchants, vec![(Enchantment::Power, 4)]);
    assert_eq!(stored.name.as_deref(), Some("Notes"), "it keeps its name");
    // A book takes what no single item takes together.
    run(&mut session, "enchant sharpness").expect("a book takes it");
    let text = "Smite conflicts with Sharpness on Enchanted Book";
    refuses(&mut session, "enchant smite", text);
    run(&mut session, "enchant clear").expect("both come off");
    assert_eq!(held(&session), book, "a plain Book again");
    session.close().expect("closes");
  }

  #[test]
  fn r590_no_potion_takes_an_enchantment() {
    let c = Content::get();
    let mut session = open(&scratch("r590_potion"));
    let potion = one(ItemKind::Potion);
    let item = potion.def(c).display_name;
    hold(&mut session, Some(potion));
    for e in Enchantment::ALL {
      let line = format!("enchant {}", e.command_name());
      let text = format!("{} cannot be put on {item}", e.display_name());
      refuses(&mut session, &line, &text);
    }
    session.close().expect("closes");
  }
}
