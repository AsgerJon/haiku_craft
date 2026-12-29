//! Road: the legs that the dragon flies one after the other, and how far
//! she has come (docs/dragon_design.md, 6.3; R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::course::Course;
use super::flight_leg::FlightLeg;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The way before her. An empty one is that of one who does not know yet
/// where to go.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Road {
  /// Its legs, each of which begins as the one before it ends.
  legs: Vec<FlightLeg>,
  /// The ticks that she has flown of it.
  gone: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Road {
  /// The road of these legs, of which she has flown nothing.
  pub(crate) fn of(legs: &[FlightLeg]) -> Road {
    Road {
      legs: legs.to_vec(),
      gone: 0,
    }
  }

  /// Whether there is none.
  pub(crate) fn is_empty(&self) -> bool {
    self.legs.is_empty()
  }

  /// The ticks of all its legs.
  pub(crate) fn ticks(&self) -> u32 {
    self.legs.iter().map(FlightLeg::ticks).sum()
  }

  /// The ticks that she has flown of it.
  pub(crate) fn gone(&self) -> u32 {
    self.gone
  }

  /// The ticks that are left of it.
  pub(crate) fn left(&self) -> u32 {
    self.ticks().saturating_sub(self.gone)
  }

  /// Has her be `gone` ticks along it, but not beyond its end.
  pub(crate) fn go_to(&mut self, gone: u32) {
    self.gone = gone.min(self.ticks());
  }

  /// Where she is and how she flies `later` ticks from now, at its end when
  /// it is no longer than that. `None` when there is no road.
  pub(crate) fn course(&self, later: u32) -> Option<Course> {
    let mut tick = self.gone.saturating_add(later);
    for leg in &self.legs {
      if tick < leg.ticks() {
        return Some(leg.course(tick));
      }
      tick -= leg.ticks();
    }
    self.legs.last().map(FlightLeg::end)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::Vec3;

  use super::*;

  #[test]
  fn r645_a_road_goes_from_leg_to_leg_and_no_farther() {
    let east = Vec3::new(1.0, 0.0, 0.0);
    let at = |x: f64| Course::new(Vec3::new(x, 0.0, 0.0), east, 1.0);
    let legs = [
      FlightLeg::in_ticks(at(0.0), at(10.0), 10),
      FlightLeg::in_ticks(at(10.0), at(30.0), 20),
    ];
    let mut road = Road::of(&legs);
    assert_eq!((road.ticks(), road.left()), (30, 30));
    let x = |road: &Road, later: u32| {
      road.course(later).map(|course| course.at.x)
    };
    assert_eq!(x(&road, 0), Some(0.0));
    assert_eq!(x(&road, 10), Some(10.0));
    road.go_to(12);
    assert_eq!((road.gone(), road.left()), (12, 18));
    let two_on = x(&road, 0).expect("there is a road");
    assert!((two_on - 12.0).abs() < 1e-9, "{two_on}");
    assert_eq!(x(&road, 100), Some(30.0));
    road.go_to(99);
    assert_eq!((road.gone(), road.left()), (30, 0));
    assert_eq!(x(&road, 0), Some(30.0));
    assert_eq!(x(&Road::default(), 0), None);
    assert!(Road::default().is_empty() && !road.is_empty());
  }
}
