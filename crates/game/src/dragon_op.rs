//! DragonOp: one sub-command of `dragon`, and the forms in which it is typed
//! (docs/dragon_design.md, 11.4; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::MusicTrack;
use haiku_mobs::BurstKind;

use crate::bar_trial::BarTrial;
use crate::mood_name::MoodName;
use crate::pose_name::PoseName;
use crate::score_scene::ScoreScene;
use crate::tower_deed::TowerDeed;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// What stands for a number in the forms.
const NUMBER: &str = "#";

/// How the command is typed, when nothing nearer is known (APPROX, R640).
const USAGE: &str = "dragon <status|stage|harbour|reset|come|phase|tower|\
heart|end|wreck|gone|pose|pass|fireball|shades|bar|mood|burst|music|score>";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a `dragon` command does with the story of the dragon and with what
/// belongs to it. A tool for tests and for the owner: it leads to every
/// moment of the story, and shows her parts without it (APPROX, R640).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragonOp {
  /// Prints the act, the clocks, the towers, the hearts and the stones.
  Status,
  /// Takes the player to the arrival on the stage and changes nothing.
  Stage,
  /// Takes him to the harbour and changes nothing.
  Harbour,
  /// The story from its beginning, and the stage raised anew.
  Reset,
  /// She comes.
  Come,
  /// Phase one: she circles.
  PhaseOne,
  /// Phase two: all towers are down, and the lock breaks.
  PhaseTwo,
  /// Does this to the tower of that number, 1 to 4.
  Tower(u8, TowerDeed),
  /// Phase two with so many arrows in her heart, 0 to 5.
  Heart(u8),
  /// The deciding hit, now.
  End {
    /// Whether by a blow of the hand and not by an arrow.
    by_hand: bool,
  },
  /// The explosion, now.
  Wreck,
  /// The end of it all, without the show.
  Gone,
  /// Shows her in this pose without a fight, or no longer.
  Pose(Option<PoseName>),
  /// One pass, from where he looks.
  Pass {
    /// Whether she goes by beside him, to practise the blow.
    aside: bool,
  },
  /// One fireball.
  Fireball,
  /// The figures of the island run again.
  Shades,
  /// Shows this bar, or none any more.
  Bar(Option<BarTrial>),
  /// Shows the End in this mood.
  Mood(MoodName),
  /// One burst.
  Burst(BurstKind),
  /// Plays this music, or none any more.
  Music(Option<MusicTrack>),
  /// Plays the score of this scene from that tick on.
  Score(ScoreScene, u32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether `word` is one of the words of the part `part` of a form.
fn takes(part: &str, word: &str) -> bool {
  if part == NUMBER {
    return word.parse::<u32>().is_ok();
  }
  part.split('|').any(|one| one == word)
}

impl DragonOp {
  /// Every form of the command, from which the chat completes it. `|` parts
  /// the words of which one is typed, and `#` stands for a number. The last
  /// word of `pass` and that of `score` may be left out.
  pub(crate) const FORMS: [&'static str; 23] = [
    "dragon status",
    "dragon stage",
    "dragon harbour",
    "dragon reset",
    "dragon come",
    "dragon phase one|two",
    "dragon tower 1|2|3|4 glass|land|push|blast|down",
    "dragon heart 0|1|2|3|4|5",
    "dragon end arrows|hand",
    "dragon wreck",
    "dragon gone",
    "dragon pose glide|up|down|dive|lie|cry|smile|off",
    "dragon pass aside",
    "dragon fireball",
    "dragon shades",
    "dragon bar locked 0|1|2|3|4",
    "dragon bar hearts 0|1|2|3|4|5|6",
    "dragon bar clock #",
    "dragon bar off",
    "dragon mood still|hers|bleeding|anger|hush|white|ember|clear",
    "dragon burst rubble|dust|embers|shards|sparks",
    "dragon music fight|anger|fall|off",
    "dragon score coming|crystal|arrows|hand|wreck #",
  ];

  /// How the sub-command `word` is typed, for one who got it wrong.
  pub(crate) fn usage(word: &str) -> &'static str {
    match word {
      "phase" => "dragon phase <one|two>",
      "tower" => "dragon tower <1-4> <glass|land|push|blast|down>",
      "heart" => "dragon heart <0-5>",
      "end" => "dragon end <arrows|hand>",
      "pose" => "dragon pose <glide|up|down|dive|lie|cry|smile|off>",
      "pass" => "dragon pass [aside]",
      "bar" => "dragon bar <locked 0-4|hearts 0-6|clock ticks|off>",
      "mood" => {
        "dragon mood <still|hers|bleeding|anger|hush|white|ember|clear>"
      }
      "burst" => "dragon burst <rubble|dust|embers|shards|sparks>",
      "music" => "dragon music <fight|anger|fall|off>",
      "score" => "dragon score <coming|crystal|arrows|hand|wreck> [tick]",
      _ => USAGE,
    }
  }

  /// The lines that complete `typed`, the lowercase start of what follows
  /// `dragon` and one space, each up to the end of the word that is typed. A
  /// line that is typed in full is not among them, and for a number there is
  /// none.
  pub(crate) fn lines(typed: &str) -> Vec<String> {
    let mut words: Vec<&str> = typed.split(' ').collect();
    let start = words.pop().expect("a split gives one part at least");
    let before: String =
      words.iter().map(|word| format!("{word} ")).collect();
    let mut out: Vec<String> = Vec::new();
    for form in DragonOp::FORMS {
      let mut parts = form.split(' ').skip(1);
      let fits = words
        .iter()
        .all(|word| parts.next().is_some_and(|part| takes(part, word)));
      let Some(next) = parts.next().filter(|_| fits) else {
        continue;
      };
      let more = if parts.next().is_some() { " " } else { "" };
      let begun = |word: &&str| *word != NUMBER && word.starts_with(start);
      for word in next.split('|').filter(begun) {
        let line = format!("/dragon {before}{word}{more}");
        let done = word == start && more.is_empty();
        if !done && !out.contains(&line) {
          out.push(line);
        }
      }
    }
    out
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r640_the_chat_completes_dragon_one_word_after_the_other() {
    let all = DragonOp::lines("");
    assert_eq!(all.len(), 20, "{all:?}");
    assert_eq!(all[0], "/dragon status");
    assert_eq!(all[5], "/dragon phase ");
    assert_eq!(DragonOp::lines("st"), ["/dragon status", "/dragon stage"]);
    assert_eq!(DragonOp::lines("to"), ["/dragon tower "]);
    let towers = DragonOp::lines("tower ");
    assert_eq!(towers.len(), 4);
    assert_eq!(towers[2], "/dragon tower 3 ");
    let deeds = DragonOp::lines("tower 3 ");
    assert_eq!(deeds.len(), 5);
    assert_eq!(deeds[1], "/dragon tower 3 land");
    assert_eq!(DragonOp::lines("tower 3 b"), ["/dragon tower 3 blast"]);
    let bars = DragonOp::lines("bar ");
    let want = ["locked ", "hearts ", "clock ", "off"];
    assert_eq!(bars, want.map(|word| format!("/dragon bar {word}")));
    // What is typed in full, what is wrong, and a number.
    for typed in
      ["status", "tower 3 blast", "tower 9 ", "bar clock ", "no", "end  "]
    {
      let lines = DragonOp::lines(typed);
      assert!(lines.is_empty(), "{typed}: {lines:?}");
    }
    assert_eq!(DragonOp::lines("pass"), ["/dragon pass "]);
  }

  #[test]
  fn r640_whoever_gets_a_word_wrong_is_told_how_it_goes() {
    for form in DragonOp::FORMS {
      let word = form.split(' ').nth(1).expect("each has a word");
      let usage = DragonOp::usage(word);
      let more = form.split(' ').count() > 2;
      let own = usage.starts_with(&format!("dragon {word} "));
      assert_eq!(own, more, "{form}: {usage}");
      assert!(own || usage.contains(word), "{form}: {usage}");
    }
  }
}
