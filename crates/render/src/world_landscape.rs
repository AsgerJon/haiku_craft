//! The landscape that stands for a world without a picture of its own in
//! the list of worlds (R606): a lake between mountains, with a hut.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::pack_image::PackImage;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the landscape in texels, one for each canvas unit of its
/// place in the list, so that it is as sharp as the buttons at every GUI
/// scale.
const WIDTH: usize = 64;

/// The height of the landscape in texels.
const HEIGHT: usize = 36;

/// The colours of the landscape, each with the letter that stands for it
/// in `ROWS`. APPROX: our own art, as is the landscape.
const COLOURS: [(char, u32); 31] = [
  // The sky at the top.
  ('a', 0xFF_5B_93_E6),
  // The sky lower down.
  ('b', 0xFF_74_A8_EE),
  // The sky over the mountains.
  ('c', 0xFF_93_BF_F4),
  // The sky at the land.
  ('d', 0xFF_B5_D6_F9),
  // The rim of the sun and its light on the lake.
  ('s', 0xFF_FF_F3_B0),
  // The sun.
  ('h', 0xFF_FF_FB_E0),
  // A cloud, and a white flower.
  ('w', 0xFF_FF_FF_FF),
  // The underside of a cloud.
  ('x', 0xFF_DC_E8_F6),
  // The mountains.
  ('m', 0xFF_8A_A6_CC),
  // Their rocks.
  ('n', 0xFF_7F_9B_C3),
  // Their snow.
  ('i', 0xFF_EE_F4_FB),
  // The far woods.
  ('f', 0xFF_5B_94_60),
  // Their shade.
  ('k', 0xFF_46_7A_50),
  // The lake.
  ('l', 0xFF_3F_76_D0),
  // Its waves.
  ('o', 0xFF_6C_A0_EA),
  // The edge of the grass.
  ('g', 0xFF_86_C9_55),
  // The grass.
  ('j', 0xFF_64_A8_3F),
  // The earth.
  ('e', 0xFF_8D_62_3E),
  // Its clods.
  ('z', 0xFF_74_50_2F),
  // Its stones.
  ('q', 0xFF_8C_8C_8C),
  // A trunk.
  ('t', 0xFF_5E_42_26),
  // Leaves in the sun.
  ('u', 0xFF_5C_AA_48),
  // Leaves.
  ('v', 0xFF_3F_8B_35),
  // Leaves in the shade.
  ('y', 0xFF_2F_6C_2A),
  // The boards of the hut.
  ('p', 0xFF_B5_8D_57),
  // Their joints.
  ('P', 0xFF_95_70_44),
  // Its roof.
  ('r', 0xFF_8A_46_31),
  // The eaves.
  ('R', 0xFF_6D_35_26),
  // Its window, and a yellow flower.
  ('Y', 0xFF_FF_DD_80),
  // Its door.
  ('D', 0xFF_4A_32_20),
  // A red flower.
  ('A', 0xFF_E0_48_3C),
];

/// The landscape, row by row from the top, one letter to a texel.
const ROWS: [&str; HEIGHT] = [
  "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "aaaaaaaaaaaaaaaaaaaaaawwwwwwaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "aaaaaaaaaaaaaaaaaaaawwwwwwwwwwwaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "aaaaaawwwwwaaaaaaaaawwwwwwwwwwwaaassssssaaaaawwwaaaaaaaaaaaaaaaa",
  "bbbbwwwwwwwwwwbbbbbbbxxxxxxxxbbbbbshhhhsbbbwwwwwwwwbbbbbbbbbbbbb",
  "bbbbwwwwwwwwwwbbbbbbbbbbbbbbbbbbbbshhhhsbbbwwwwwwwwbbbbbbbbbbbbb",
  "bbbbbxxxxxxxbbbbbbbbbbbbbbbbbbbbbbshhhhsbbbbxxxxxbbbbbbbbbbbbbbb",
  "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbshhhhsbbbbbbbbbbbbbbbbwwwwbbbb",
  "bbbbbbbbbbbbbbbbiibbbbbbbbbbbbbbbbssssssbbbbbbbbbbbbbbwwwwwwwwwb",
  "cccccccccccccciiiiiiccccccccccccccccccccccccccccccccccwwwwwwwwwc",
  "cccccccccccccciimmiicccccccccccccccccccccccccccccccccccxxxxxxccc",
  "ccccccyuuuuuyymmnmmniicccccccccccccccccccciicccccccccccccccccccc",
  "ccccccuyvuvvvymnmmmmiiiicccciicccccccccciiiiiicccccccccccccccccc",
  "ccccccuvyvvvuymmnmmnmmiicciiiiiicccccccciimmiicccccccccccccciicc",
  "ddddyuyyyyyyyyuymnmmnmmnmmiinmiimmddddmnmmnmmnmmddddddddddmmiimm",
  "dddduyvuvvvyvvuynmmmmnmmnmmnmmmmnmmnmmnmmmmnmmnmmnddddddmnmmnmmm",
  "dddduvyvvvuvyvvymnmmnmmmmnmmnmmnmmmmnmmnmmnmmmmnmmddddmmmmnmmnmm",
  "dddduvuyvvvvvyvymmnmmnmmnmffffffnmmnmmmmnmmnmmnmmmmnmmnmmnmmmmnm",
  "nmmnyyyyyyyyyyyymnmmmmnmffkfkkfkffffnmmnmmmmnmmnmmnmmmmnmmnmmnmm",
  "mmmmnmmnmttmmmmnmmnmmnffkfkkfkkkfkkfffmmnmmnmmffrrrrrrrrmmmnmmff",
  "nmmnmmfffttfffffffffffkfkkfkkkfkkfkkkfffffffffkrrrrrrrrrrmnmffkk",
  "ffffffkfkttkkkfkkfyuuuykfkkkfkkfkkkfkkfkkkfkkfrrrrrrrrrrrrffkkkf",
  "kfkkkfkkfttkfkkfkkuyvuykkkfkkfkkkfkkfkkkfkkfkRRRRRRRRRRRRRRkkfkk",
  "lllllllllttllllllluvyvylllllllllllssssssllllllppPppPppPppPllllll",
  "llllooooottlllllllyyyyylooooolllllloooolllllllppPppPppPppPllllll",
  "llAllllllttllllllllltllllllllllllllsssssloooolppYYYPpDDDpPllllll",
  "gggggggglttllloooolltlllllllllllllllooolllllllppYYYPpDDDpPlllwll",
  "gjjjjgjjgggggglwlllltllllllooooolllsssslllllllppPppPpDDDpPgggggg",
  "ejjejjejjjgjjjgggglltllllllllllllllloollllllllppPppPpDDDpPjjgjjj",
  "ezeeeezejejjejjgjjgggglloooollllllllssslooAoolppPppPpDDDpPjjejje",
  "eezezezeeeezezjejjjjgjggYlllllllllllllllllggggjjjjgjjjejjezezeee",
  "zezeeeezezezeeeezeejjejjggllllllllllllllggjjjgjjejjezezezeeeezez",
  "eeezeqeqeeeezezezeeeezjjjggggggggggggggggjejjeeezezezeeeezezezee",
  "ezezeeeezezezeeeqzezezeeejjjjjgjjjjgjjjjjjeezezezeeeezezezeeeeqe",
  "eeeeqeqezeeeezezezeeeezezejejjejjejjejjezezezeeeezqzqzeeeezezeze",
  "zezezeeeezezezeqeqzezezeeeezezezeeeezezezeeeezezezeeeezezezeeqeq",
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The picture of a world that has none of its own: the worlds of before
/// R606, and one that was left before its first picture was taken.
///
/// # Panics
///
/// Never: a test holds every letter of the landscape against the colours.
pub fn default_world_picture() -> PackImage {
  let texels: Vec<u32> = ROWS
    .iter()
    .flat_map(|row| row.chars())
    .map(colour_of)
    .collect();
  PackImage::new(WIDTH as u32, HEIGHT as u32, texels)
}

/// The colour that `letter` stands for, as 0xAARRGGBB.
fn colour_of(letter: char) -> u32 {
  COLOURS
    .iter()
    .find(|(known, _)| *known == letter)
    .map(|(_, colour)| *colour)
    .expect("every letter of the landscape has a colour")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world_picture::scaled;

  #[test]
  fn r606_the_landscape_is_whole_and_in_the_shape_of_a_picture() {
    assert!(ROWS.iter().all(|row| row.len() == WIDTH));
    let picture = default_world_picture();
    let (wide, high) = (picture.width(), picture.height());
    assert_eq!(wide * 9, high * 16, "16 to 9");
    // The sky is over the lake and the earth is under it.
    assert_eq!(picture.texel(0, 0), colour_of('a'));
    assert_eq!(picture.texel(30, 30), colour_of('l'));
    assert_eq!(picture.texel(4, 33), colour_of('e'));
    let clear = picture.texels().iter().filter(|&&t| t >> 24 != 0xFF);
    assert_eq!(clear.count(), 0, "nothing shines through it");
  }

  #[test]
  fn r606_the_landscape_is_sharp_at_every_gui_scale() {
    let picture = default_world_picture();
    for scale in 1..=5 {
      let size = (picture.width() * scale, picture.height() * scale);
      let shown = scaled(&picture, size);
      for y in 0..size.1 {
        for x in 0..size.0 {
          let texel = picture.texel(x / scale, y / scale);
          assert_eq!(shown[(y * size.0 + x) as usize], texel);
        }
      }
    }
  }
}
