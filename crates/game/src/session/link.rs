//! The pairing of the deep hall's Nether portal with the sanctuary's
//! (stronghold design 13.3, R538).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId, Direction};
use haiku_gen::PointKind;

use super::Session;
use crate::portal_link::PortalLink;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far south of the arrival point inside the shrine a traveller is
/// set down when the shrine still stands closed: onto the camp's
/// terrace, in front of the dais (APPROX: the design does not say what
/// happens to a player who reaches the sanctuary's portal before the
/// reveal, by the exploit of 13.6; inside a closed shrine he would be
/// walled in).
const CLOSED_SHRINE_OFFSET: i32 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Where the Nether portal cell `cell` leads, when it is one of the two
  /// portals of a stronghold, and `None` for every other portal, which
  /// keeps the ordinary rule (R538).
  ///
  /// In the Overworld the cell must be a portal cell of the deep hall of
  /// the stronghold near the player, and it leads to the arrival point of
  /// that site's sanctuary, which faces north, along the aisle. In the
  /// Nether the cell must be a portal cell of the sanctuary near the
  /// player, and it leads to the deep hall's arrival, facing south toward
  /// the camp. A portal that a player builds is neither, wherever it
  /// stands.
  pub(super) fn portal_link(&self, cell: BlockPos) -> Option<PortalLink> {
    let (site, plan) = self.stronghold.near_plan()?;
    let mut cells = plan.points_of(PointKind::PortalCell);
    if !cells.any(|p| p.pos == cell) {
      return None;
    }
    match self.dimension {
      DimensionId::Overworld => {
        let sanctuary = self.generator.sanctuary_plan(site);
        let arrival = sanctuary
          .points_of(PointKind::SanctuaryArrival)
          .next()
          .expect("every sanctuary plan names its arrival")
          .pos;
        Some(PortalLink {
          to: DimensionId::Nether,
          arrival,
          facing: Direction::North,
        })
      }
      DimensionId::Nether => {
        let deep = self.generator.stronghold_plan(site);
        let inside = deep
          .points_of(PointKind::DeepArrival)
          .next()
          .expect("every stronghold plan names its deep arrival")
          .pos;
        let arrival = if self.level.strongholds.revealed(site.index) {
          inside
        } else {
          BlockPos::new(inside.x, inside.y, inside.z + CLOSED_SHRINE_OFFSET)
        };
        Some(PortalLink {
          to: DimensionId::Overworld,
          arrival,
          facing: Direction::South,
        })
      }
      DimensionId::End | DimensionId::Aether => None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, Content, PropertyKey};
  use haiku_core::Vec3;
  use haiku_gen::PlanPart;
  use haiku_player::GameMode;
  use haiku_world::SetBlockFlags;

  use super::super::stronghold_fixture::{
    go, is_kind, middle, open, room, run, run_until, scratch, site_of, stand,
  };
  use super::*;
  use crate::command::Command;

  /// Runs the command line in `session`.
  fn command(session: &mut Session, line: &str) {
    Command::parse(line, Content::get())
      .unwrap_or_else(|e| panic!("{line}: {e}"))
      .execute(session)
      .unwrap_or_else(|e| panic!("{line}: {e}"));
  }

  /// The middle of the cell `p`, feet level.
  fn feet(p: BlockPos) -> Vec3 {
    Vec3::new(f64::from(p.x) + 0.5, f64::from(p.y), f64::from(p.z) + 0.5)
  }

  /// The portal cell in the middle of a portal's opening: column `u` 0,
  /// the middle row.
  fn heart(plan: &haiku_gen::StrongholdPlan, level: u8) -> BlockPos {
    let mut cells: Vec<BlockPos> = plan
      .points_of(PointKind::PortalCell)
      .filter(|p| p.level == level)
      .map(|p| p.pos)
      .collect();
    cells.sort_by_key(|p| (p.y, p.x, p.z));
    assert_eq!(cells.len(), 9, "a portal of 3 by 3 cells");
    cells[4]
  }

  /// Ticks until the player stands in `to` with his trip done.
  fn arrive(session: &mut Session, to: DimensionId) {
    let what = format!("the arrival in {to:?}");
    run_until(session, &what, None, |s| s.dimension() == to);
    run_until(session, &what, None, |s| !s.arriving());
  }

  /// Writes `kind` at `p`, which is loaded.
  fn put(session: &mut Session, p: BlockPos, kind: BlockKind) {
    let s = session.world.content().blocks.default_state(kind);
    session
      .world
      .set_block(p, s, SetBlockFlags::DEFAULT)
      .expect("the cell is loaded");
  }

  /// An obsidian frame along x whose opening's corner is `corner`, the
  /// opening cleared.
  fn build_frame(session: &mut Session, corner: BlockPos) {
    for a in -1..=2 {
      for up in -1..=3 {
        let p = BlockPos::new(corner.x + a, corner.y + up, corner.z);
        let edge = a == -1 || a == 2 || up == -1 || up == 3;
        let kind = if edge { BlockKind::Obsidian } else { BlockKind::Air };
        put(session, p, kind);
      }
    }
  }

  #[test]
  fn r538_t14_the_portal_leads_to_this_sanctuary_and_back() {
    let dir = scratch("link");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let sanctuary = session.generator.sanctuary_plan(&site);
    let camp = middle(&room(&plan, PlanPart::Camp, 0));
    go(&mut session, camp);
    // Before the credit the portal is shut in and nothing leads there.
    let here = heart(&plan, 0);
    assert!(session.portal_link(here).is_some(), "the deep hall's portal");
    let other = BlockPos::new(here.x + 20, here.y, here.z);
    assert!(session.portal_link(other).is_none(), "another cell is none");
    command(&mut session, "stronghold credit 5 champion");
    run_until(&mut session, "the reveal", None, |s| {
      s.stronghold_record().revealed(site.index)
    });
    run(&mut session, 2);
    // Stepping in: the usual 80 ticks, then the sanctuary of this site.
    stand(&mut session, feet(here));
    let before = session.world.game_time;
    run_until(&mut session, "the trip", None, |s| {
      s.dimension() == DimensionId::Nether
    });
    let waited = session.world.game_time - before;
    assert!(waited >= 80, "the portal delay applies, waited {waited}");
    run_until(&mut session, "the arrival", None, |s| !s.arriving());
    // The game takes the facing into its look before its next input. A
    // portal gives no pitch, so the player keeps his own (R572).
    let facing = session.take_facing();
    run(&mut session, 40);
    let arrival = sanctuary
      .points_of(PointKind::SanctuaryArrival)
      .next()
      .expect("an arrival")
      .pos;
    let body = &session.player.body;
    assert!((body.pos.x - feet(arrival).x).abs() < 0.01, "{:?}", body.pos);
    assert!((body.pos.z - feet(arrival).z).abs() < 0.01, "{:?}", body.pos);
    assert!((body.pos.y - feet(arrival).y).abs() < 0.01, "{:?}", body.pos);
    assert!(body.on_ground, "he stands on the roof's building");
    let north = Some((180.0, None));
    assert_eq!(facing, north, "out of the portal, north");
    assert_eq!(session.stronghold_index(), Some(site.index));
    assert!(session.player.health >= session.player.max_health() - 0.01);
    assert!(session.world.brightness(arrival).expect("loaded") > 0);
    // The open roof beside the building has sky light, so that no
    // hostile creature can appear there by nature (brightness above 0
    // at every hour, R484) and the roof is no place of darkness.
    let open = BlockPos::new(arrival.x, arrival.y + 3, arrival.z + 12);
    assert_eq!(session.world.sky_light(open), Some(15), "{open:?}");
    assert!(session.level.portals.is_empty(), "no portal was recorded");
    let place = session.stronghold_place().expect("in the sanctuary");
    assert!(matches!(
      place.part,
      PlanPart::Sanctuary | PlanPart::SanctuaryStaging
    ));
    // Back: the sanctuary's portal leads to the deep hall.
    let there = heart(&sanctuary, 1);
    stand(&mut session, feet(there));
    arrive(&mut session, DimensionId::Overworld);
    let facing = session.take_facing();
    run(&mut session, 5);
    let deep = plan
      .points_of(PointKind::DeepArrival)
      .next()
      .expect("an arrival")
      .pos;
    let body = &session.player.body;
    assert!((body.pos.x - feet(deep).x).abs() < 0.01, "{:?}", body.pos);
    assert!((body.pos.z - feet(deep).z).abs() < 0.01, "{:?}", body.pos);
    assert_eq!(facing, Some((0.0, None)), "toward the camp, south");
    assert_eq!(session.take_facing(), None, "it is taken once");
    assert_eq!(session.stronghold_index(), Some(site.index));
    assert!(session.level.portals.is_empty(), "still no portal recorded");
    session.close().expect("closes");
  }

  #[test]
  fn r538_before_the_reveal_the_sanctuary_sends_him_to_the_terrace() {
    let dir = scratch("link_closed");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    let sanctuary = session.generator.sanctuary_plan(&site);
    let arrival = sanctuary
      .points_of(PointKind::SanctuaryArrival)
      .next()
      .expect("an arrival")
      .pos;
    go(&mut session, feet(arrival));
    session.player.set_game_mode(GameMode::Creative);
    stand(&mut session, feet(heart(&sanctuary, 1)));
    arrive(&mut session, DimensionId::Overworld);
    run(&mut session, 5);
    let deep = plan
      .points_of(PointKind::DeepArrival)
      .next()
      .expect("an arrival")
      .pos;
    let at = BlockPos::containing(session.player.body.pos);
    assert_eq!((at.x, at.y), (deep.x, deep.y));
    assert_eq!(at.z, deep.z + CLOSED_SHRINE_OFFSET, "outside the shrine");
    let role = plan.role_at(at).expect("in the plan");
    assert!(!role.is_solid(), "he stands in the open: {role:?}");
    assert!(!session.stronghold_record().revealed(site.index));
    session.close().expect("closes");
  }

  #[test]
  fn r538_a_portal_built_beside_the_deep_hall_does_not_capture_the_trip() {
    let dir = scratch("link_near_deep");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let sanctuary = session.generator.sanctuary_plan(&site);
    let arrival = sanctuary
      .points_of(PointKind::SanctuaryArrival)
      .next()
      .expect("an arrival")
      .pos;
    let camp = room(&plan, PlanPart::Camp, 0);
    go(&mut session, middle(&camp));
    session.player.set_game_mode(GameMode::Creative);
    let corner =
      BlockPos::new(camp.area.lo[0] + 6, camp.feet, camp.area.lo[2] + 3);
    build_frame(&mut session, corner);
    let lit = session.world.light_portal(corner).expect("the frame lights");
    run(&mut session, 2);
    stand(&mut session, lit.arrival_feet());
    arrive(&mut session, DimensionId::Nether);
    run(&mut session, 5);
    let at = session.player.body.pos;
    assert!(at.y < 128.0, "the ordinary rule never lands on the roof");
    let sanctuary_feet = feet(arrival);
    let apart =
      (at.x - sanctuary_feet.x).abs() + (at.z - sanctuary_feet.z).abs();
    assert!(
      apart > 1.0 && at.y < sanctuary_feet.y,
      "not the sanctuary: {at:?} against {sanctuary_feet:?}"
    );
    assert!(
      !session.level.portals.is_empty(),
      "the ordinary rule recorded the portals it lit and built"
    );
    session.close().expect("closes");
  }

  #[test]
  fn r538_a_portal_built_on_the_roof_does_not_capture_the_trip() {
    let dir = scratch("link_near_roof");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    let sanctuary = session.generator.sanctuary_plan(&site);
    let arrival = sanctuary
      .points_of(PointKind::SanctuaryArrival)
      .next()
      .expect("an arrival")
      .pos;
    go(&mut session, feet(arrival));
    session.player.set_game_mode(GameMode::Creative);
    let corner = BlockPos::new(arrival.x + 6, arrival.y, arrival.z - 3);
    build_frame(&mut session, corner);
    let lit = session.world.light_portal(corner).expect("the frame lights");
    run(&mut session, 2);
    stand(&mut session, lit.arrival_feet());
    arrive(&mut session, DimensionId::Overworld);
    run(&mut session, 5);
    let deep = plan
      .points_of(PointKind::DeepArrival)
      .next()
      .expect("an arrival")
      .pos;
    let at = session.player.body.pos;
    assert!(
      (at.y - f64::from(deep.y)).abs() > 1.0,
      "not the deep hall: {at:?} against {deep:?}"
    );
    assert!(!session.level.portals.is_empty());
    session.close().expect("closes");
  }

  #[test]
  fn r538_the_portal_cells_are_what_the_writer_lit() {
    let dir = scratch("link_cells");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    go(&mut session, middle(&room(&plan, PlanPart::Camp, 0)));
    for p in plan.points_of(PointKind::PortalCell).filter(|p| p.level == 0)
    {
      assert!(is_kind(&session, p.pos, BlockKind::NetherPortal));
      let s = session.world.block(p.pos).expect("loaded");
      let blocks = &session.world.content().blocks;
      let axis = blocks.value(s, PropertyKey::HorizontalAxis);
      assert_eq!(axis, Some(0), "the portal extends along x");
    }
    assert!(site.index < 128);
    session.close().expect("closes");
  }

  #[test]
  fn r538_t15_twelve_eyes_open_the_sanctuarys_end_portal() {
    let dir = scratch("sanctuary_end");
    let mut session = open(&dir);
    let (site, _) = site_of(&session);
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    let sanctuary = session.generator.sanctuary_plan(&site);
    let dais = *sanctuary
      .boxes_of(PlanPart::EndDais)
      .next()
      .expect("the dais");
    let mut stand_at = middle(&dais);
    stand_at.z += 4.0;
    // A stranger: he has never been in the stronghold.
    go(&mut session, stand_at);
    assert_eq!(session.stronghold_record().entry(site.index).masks().0, 0);
    let frames: Vec<BlockPos> = sanctuary
      .points_of(PointKind::EndFrame)
      .map(|p| p.pos)
      .collect();
    let opening: Vec<BlockPos> = sanctuary
      .points_of(PointKind::EndOpening)
      .map(|p| p.pos)
      .collect();
    assert_eq!((frames.len(), opening.len()), (12, 9));
    let blocks = &session.world.content().blocks;
    for f in &frames {
      assert!(is_kind(&session, *f, BlockKind::EndPortalFrame), "{f:?}");
      let s = session.world.block(*f).expect("loaded");
      assert_eq!(blocks.value(s, PropertyKey::Eye), Some(0), "no eye yet");
    }
    for p in &opening {
      assert!(is_kind(&session, *p, BlockKind::Air), "{p:?}");
      let under = BlockPos::new(p.x, p.y - 1, p.z);
      assert!(is_kind(&session, under, BlockKind::Lava), "{under:?}");
    }
    // Eleven eyes leave it dark; the twelfth lights it, lava or not.
    for f in &frames[..11] {
      assert!(session.world.place_eye(*f), "{f:?} takes an eye");
    }
    for p in &opening {
      assert!(is_kind(&session, *p, BlockKind::Air), "{p:?} is dark");
    }
    assert!(session.world.place_eye(frames[11]), "the twelfth");
    for p in &opening {
      assert!(is_kind(&session, *p, BlockKind::EndPortal), "{p:?} is lit");
    }
    // It leads to the End, and to the stage while the dragon lives (R644).
    let heart = opening[4];
    stand(&mut session, feet(heart));
    arrive(&mut session, DimensionId::End);
    let at = session.player.body.pos;
    let arrival = feet(session.generator.stage_plan().arrival());
    assert!((at - arrival).length() < 0.01, "{at:?}");
    assert_eq!(session.stronghold_record().entry(site.index).masks().0, 0);
    session.close().expect("closes");
  }
}
