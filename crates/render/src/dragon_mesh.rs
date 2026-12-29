//! DragonMesh: the one mesh of the dragon, made once in the rest pose, in
//! which all her joints lie in a row (docs/dragon_design.md, 23; R649).
//!
//! It is made of nets: rows and columns of points, whose normals come from
//! the points beside them. Only her left half and what lies in the middle
//! is described (`dragon_body_mesh.rs` and those after it), and the right
//! one is its mirror image. A frame bends the mesh by `DragonJoints`, on the
//! GPU in `shaders/dragon.wgsl` and without one in `dragon_draw.rs`.
//!
//! `look/mesh.py` is the model of it, with the same figures. All of them are
//! our own (APPROX, R649).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;
use std::ops::Range;

use haiku_core::Vec3;

use crate::dragon_body_mesh::{push_body, push_leaf, push_quills};
use crate::dragon_bone_mesh::push_bones;
use crate::dragon_heart_mesh::{push_flakes, push_heart};
use crate::dragon_numbers::unit;
use crate::dragon_part::{DragonPart, PARTS};
use crate::dragon_point::{DragonPoint, POINT_BYTES};
use crate::dragon_sheet::DragonSheet;
use crate::dragon_skull_mesh::push_skull;
use crate::dragon_spot::DragonSpot;
use crate::dragon_wing_mesh::{push_legs, push_wings};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Twice the area in square blocks up to which a triangle is left out: at
/// the tips, where a whole row of a net is one point (structural).
const NO_AREA: f64 = 1e-7;

/// The length up to which a normal says nothing (structural).
const NO_WAY: f64 = 1e-9;

/// The measure round a rod for each radian (own tunable, R649).
const ROUND_ROD: f64 = 0.2;

/// How steep a rod may be anywhere for its sides to be found from the way up
/// (structural).
const STEEP: f64 = 0.9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The points of the rest pose, and the triangles between them.
#[derive(Debug)]
pub(crate) struct DragonMesh {
  /// The points.
  points: Vec<DragonPoint>,
  /// The triangles of each part by the numbers of their points.
  triangles: [Vec<[u32; 3]>; PARTS],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonMesh {
  /// Makes her.
  pub(crate) fn new() -> DragonMesh {
    let mut mesh = DragonMesh {
      points: Vec::new(),
      triangles: Default::default(),
    };
    push_body(&mut mesh);
    push_skull(&mut mesh);
    push_wings(&mut mesh);
    push_legs(&mut mesh);
    push_quills(&mut mesh);
    push_leaf(&mut mesh);
    push_heart(&mut mesh);
    push_flakes(&mut mesh);
    push_bones(&mut mesh);
    mesh
  }

  /// The points.
  pub(crate) fn points(&self) -> &[DragonPoint] {
    &self.points
  }

  /// The triangles of `part`, each by the numbers of its three points.
  pub(crate) fn triangles(&self, part: DragonPart) -> &[[u32; 3]] {
    &self.triangles[part as usize]
  }

  /// The points as bytes, in the layout of `PointIn` in the shader.
  pub(crate) fn point_bytes(&self) -> Vec<u8> {
    let bytes = self.points.len() * POINT_BYTES as usize;
    let mut out = Vec::with_capacity(bytes);
    for point in &self.points {
      point.push_bytes(&mut out);
    }
    out
  }

  /// The numbers of the points of all triangles as bytes, part by part, and
  /// which of these numbers belong to each part.
  pub(crate) fn index_bytes(&self) -> (Vec<u8>, [Range<u32>; PARTS]) {
    let mut out = Vec::new();
    let ranges = std::array::from_fn(|part| {
      let first = (out.len() / 4) as u32;
      let corners = self.triangles[part].iter().flatten();
      out.extend(corners.flat_map(|corner| corner.to_le_bytes()));
      first..(out.len() / 4) as u32
    });
    (out, ranges)
  }

  /// How many points and how many triangles of each part there are, from
  /// which `mirror_since` can start.
  pub(crate) fn mark(&self) -> (usize, [usize; PARTS]) {
    let counts = std::array::from_fn(|part| self.triangles[part].len());
    (self.points.len(), counts)
  }

  /// Adds the mirror image of all that was made since `mark`.
  pub(crate) fn mirror_since(&mut self, mark: (usize, [usize; PARTS])) {
    let (first, counts) = mark;
    let more = (self.points.len() - first) as u32;
    let images: Vec<DragonPoint> =
      self.points[first..].iter().map(|p| p.mirrored()).collect();
    self.points.extend(images);
    for (triangles, count) in self.triangles.iter_mut().zip(counts) {
      let images: Vec<[u32; 3]> = triangles[count..]
        .iter()
        .map(|[a, b, c]| [a + more, c + more, b + more])
        .collect();
      triangles.extend(images);
    }
  }

  /// Adds one triangle of `part` between three points of its own.
  pub(crate) fn push_triangle(
    &mut self,
    part: DragonPart,
    corners: [DragonPoint; 3],
  ) {
    let first = self.points.len() as u32;
    self.points.extend(corners);
    self.triangles[part as usize].push([first, first + 1, first + 2]);
  }

  /// Adds a net of `size` (rows, columns) crossings, which `spot` gives.
  /// Two triangles fill each of its meshes.
  ///
  /// # Panics
  ///
  /// When it has fewer than two rows or columns, or is flat to a line
  /// everywhere.
  pub(crate) fn sheet(
    &mut self,
    sheet: &DragonSheet,
    size: (usize, usize),
    spot: impl Fn(usize, usize) -> DragonSpot,
  ) {
    let (rows, columns) = size;
    assert!(rows > 1 && columns > 1, "a net has rows and columns");
    let spots: Vec<DragonSpot> = (0..rows * columns)
      .map(|n| spot(n / columns, n % columns))
      .collect();
    let rest: Vec<Vec3> = spots.iter().map(|spot| spot.rest).collect();
    // One that is moved is moved as a whole.
    let moved: Option<Vec<Vec3>> =
      spots.iter().map(|spot| spot.moved).collect();
    let normals = normals_of(&rest, size, sheet);
    let turns = moved.as_ref().map(|to| normals_of(to, size, sheet));
    let first = self.points.len() as u32;
    for (n, spot) in spots.iter().enumerate() {
      let (joint, share, place) = spot.hang.place(spot.rest);
      let (along, _) = slopes(&rest, size, sheet.wraps, n);
      let to = spot.moved.unwrap_or(spot.rest);
      let turned = turns.as_ref().map_or(normals[n], |turns| turns[n]);
      self.points.push(DragonPoint {
        place,
        far: spot.far,
        normal: normals[n],
        joint,
        share,
        way: unit(along),
        extra: spot.extra,
        uv: spot.uv,
        shift: to - spot.rest,
        turn: turned - normals[n],
        rgb: spot.rgb,
        kind: sheet.kind,
        slot: sheet.slot,
      });
    }
    for row in 0..rows - 1 {
      for column in 0..columns - 1 {
        let a = row * columns + column;
        let (b, c, d) = (a + columns, a + columns + 1, a + 1);
        for corners in [[a, b, c], [a, c, d]] {
          let [p, q, r] = corners.map(|corner| rest[corner]);
          if (q - p).cross(r - p).length() > NO_AREA {
            let numbers = corners.map(|corner| first + corner as u32);
            self.triangles[sheet.part as usize].push(numbers);
          }
        }
      }
    }
  }

  /// Adds a round rod of `rows` places along its middle line, with `around`
  /// sides. `ring` gives each place and how thick the rod is there. The
  /// measures of its skin are the way along it and the way round it.
  ///
  /// # Panics
  ///
  /// As `sheet`.
  pub(crate) fn rod(
    &mut self,
    sheet: &DragonSheet,
    rows: usize,
    around: usize,
    ring: impl Fn(usize) -> (DragonSpot, f64),
  ) {
    let rings: Vec<(DragonSpot, f64)> = (0..rows).map(ring).collect();
    let line: Vec<Vec3> = rings.iter().map(|(spot, _)| spot.rest).collect();
    let moved: Option<Vec<Vec3>> =
      rings.iter().map(|(spot, _)| spot.moved).collect();
    let sides = sides_of(&line);
    let to_sides = moved.as_ref().map(|line| sides_of(line));
    let mut long = vec![0.0; rows];
    for row in 1..rows {
      let step = (line[row] - line[row - 1]).length();
      long[row] = long[row - 1] + step;
    }
    self.sheet(&sheet.round(), (rows, around + 1), |row, column| {
      let angle = TAU * column as f64 / around as f64;
      let (spot, thick) = rings[row];
      let out = |(left, up): (Vec3, Vec3)| {
        (left * angle.cos() + up * angle.sin()) * thick
      };
      DragonSpot {
        rest: spot.rest + out(sides[row]),
        moved: to_sides
          .as_ref()
          .zip(spot.moved)
          .map(|(sides, to)| to + out(sides[row])),
        uv: (long[row], angle * ROUND_ROD),
        ..spot
      }
    });
  }
}

/// How the point `n` of a net changes from row to row and from column to
/// column. With `wraps` its last column lies on the first one.
fn slopes(
  points: &[Vec3],
  size: (usize, usize),
  wraps: bool,
  n: usize,
) -> (Vec3, Vec3) {
  let (rows, columns) = size;
  let (row, column) = (n / columns, n % columns);
  let at = |row: usize, column: usize| points[row * columns + column];
  let along = if row == 0 {
    at(1, column) - at(0, column)
  } else if row == rows - 1 {
    at(row, column) - at(row - 1, column)
  } else {
    (at(row + 1, column) - at(row - 1, column)) * 0.5
  };
  let last = columns - 1;
  let across = if wraps && (column == 0 || column == last) {
    (at(row, 1) - at(row, last - 1)) * 0.5
  } else if column == 0 {
    at(row, 1) - at(row, 0)
  } else if column == last {
    at(row, last) - at(row, last - 1)
  } else {
    (at(row, column + 1) - at(row, column - 1)) * 0.5
  };
  (along, across)
}

/// The normals of a net. A row that is one point has those of the next row
/// toward the middle that is none.
///
/// # Panics
///
/// When there is no such row.
fn normals_of(
  points: &[Vec3],
  size: (usize, usize),
  sheet: &DragonSheet,
) -> Vec<Vec3> {
  let (rows, columns) = size;
  let sign = if sheet.turned { -1.0 } else { 1.0 };
  let raw: Vec<Vec3> = (0..points.len())
    .map(|n| {
      let (along, across) = slopes(points, size, sheet.wraps, n);
      across.cross(along)
    })
    .collect();
  let speaks = |n: usize| raw[n].length() >= NO_WAY;
  (0..points.len())
    .map(|n| {
      let (row, column) = (n / columns, n % columns);
      let found = if 2 * row < rows {
        (row..rows).find(|r| speaks(r * columns + column))
      } else {
        (0..=row).rev().find(|r| speaks(r * columns + column))
      };
      let row = found.expect("a net of the dragon is not a line");
      unit(raw[row * columns + column]) * sign
    })
    .collect()
}

/// The two ways across a line at each of its points, which are 1 long.
fn sides_of(line: &[Vec3]) -> Vec<(Vec3, Vec3)> {
  let last = line.len() - 1;
  let ahead: Vec<Vec3> = (0..line.len())
    .map(|n| unit(line[(n + 1).min(last)] - line[n.saturating_sub(1)]))
    .collect();
  let steep = ahead.iter().any(|way| way.y.abs() >= STEEP);
  let from = if steep {
    Vec3::new(0.0, 0.0, 1.0)
  } else {
    Vec3::new(0.0, 1.0, 0.0)
  };
  ahead
    .into_iter()
    .map(|way| {
      let left = unit(from.cross(way));
      (left, way.cross(left))
    })
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::dragon_joints::{
    BREAST, JOINTS, LEG, LEGS, LIDS, SKULL, WING, WINGS,
  };
  use crate::dragon_kind::DragonKind;

  /// Every part of the mesh.
  const ALL: [DragonPart; PARTS] = [
    DragonPart::Solid,
    DragonPart::Flakes,
    DragonPart::Inner,
    DragonPart::Veils,
  ];

  #[test]
  fn r649_the_mesh_is_that_of_the_model() {
    // Worked out by `look/figures.py`: how many points of each kind there
    // are, and the sums over them of joint and share, of the way aside, of
    // the way up, of the way ahead, of `far`, of the shift, of the height of
    // the normal, and of the measures of the skin with the number more.
    let wanted = [
      (
        DragonKind::Body,
        3762,
        [
          109672.200, 1329.542, -120.518, 0.000,
          27443.203, 0.000, -121.563, 49482.302,
        ],
      ),
      (
        DragonKind::Skin,
        5467,
        [
          607740.850, 3178.152, 323.747, 721.152,
          44681.133, 110.984, 364.460, 16116.142,
        ],
      ),
      (
        DragonKind::Horn,
        7790,
        [
          408639.904, 2403.672, 2799.903, 3157.349,
          49351.351, 696.160, 1356.659, 6391.635,
        ],
      ),
      (
        DragonKind::Eye,
        338,
        [
          41236.000, 184.481, 86.496, 327.426,
          2999.750, 0.000, 8.070, 0.0,
        ],
      ),
      (
        DragonKind::Mouth,
        476,
        [
          58310.000, 102.267, -52.326, 734.219,
          4483.184, 25.937, -9.566, 997.577,
        ],
      ),
      (
        DragonKind::Web,
        2285,
        [
          232106.155, 1473.737, 353.961, -4998.962,
          19525.978, 154.627, 1440.334, 29113.427,
        ],
      ),
      (
        DragonKind::Heart,
        546,
        [
          69888.000, 118.935, -4.847, 7.292,
          0.000, 0.342, 10.116, 2572.964,
        ],
      ),
      (
        DragonKind::Flake,
        2700,
        [
          93770.845, 1043.324, 945.128, 0.000,
          21035.783, -5501.292, -1721.916, 1440.052,
        ],
      ),
      (
        DragonKind::Fossil,
        6012,
        [
          232142.878, 2498.684, 743.323, -2125.185,
          32821.785, 92.215, 24.615, 14394.255,
        ],
      ),
      (
        DragonKind::Veil,
        3025,
        [
          305502.863, 1987.190, 391.980, -9844.420,
          25300.988, 154.627, 2194.213, 36532.450,
        ],
      ),
      (
        DragonKind::Wall,
        231,
        [
          29568.000, 95.347, 37.507, -88.199,
          0.000, 0.000, 50.375, 1906.486,
        ],
      ),
    ];
    let mesh = DragonMesh::new();
    assert_eq!(mesh.points().len(), 32_632);
    let counts = ALL.map(|part| mesh.triangles(part).len());
    assert_eq!(counts, [30_088, 900, 9_000, 5_328]);
    for (kind, count, sums) in wanted {
      let points = mesh.points().iter().filter(|p| p.kind == kind);
      let points: Vec<&DragonPoint> = points.collect();
      assert_eq!(points.len(), count, "{kind:?}");
      let sum = |of: fn(&DragonPoint) -> f64| -> f64 {
        points.iter().map(|p| of(p)).sum()
      };
      let got = [
        sum(|p| p.joint as f64 + p.share),
        sum(|p| p.place.x.abs()),
        sum(|p| p.place.y),
        sum(|p| p.place.z),
        sum(|p| p.far),
        sum(|p| p.shift.x + p.shift.y + p.shift.z),
        sum(|p| p.normal.y),
        sum(|p| p.uv.0 + p.uv.1 + p.extra),
      ];
      for (n, (a, b)) in got.into_iter().zip(sums).enumerate() {
        assert!((a - b).abs() < 0.02, "{kind:?}, {n}: {a} is not {b}");
      }
    }
  }

  #[test]
  fn r649_every_point_has_a_joint_a_normal_and_a_triangle() {
    let mesh = DragonMesh::new();
    // The last joint of each row, which has no next one.
    let ends = [
      WINGS - 1,
      WINGS + WING - 1,
      LEGS - 1,
      LEGS + 3,
      SKULL - 1,
      JOINTS - 1,
    ];
    for point in mesh.points() {
      let DragonPoint { joint, share, .. } = *point;
      assert!(joint < JOINTS && (0.0..=1.0).contains(&share));
      let alone = ends.contains(&joint) || joint >= SKULL;
      assert!(share < 1e-9 || !alone, "{joint} has no next one");
      let long = point.normal.length();
      assert!((long - 1.0).abs() < 1e-6, "{point:?}");
      assert!(point.far >= 0.0 && point.far < 19.0, "{point:?}");
    }
    let mut used = vec![false; mesh.points().len()];
    for part in ALL {
      for corners in mesh.triangles(part) {
        let [a, b, c] = corners.map(|n| &mesh.points()[n as usize]);
        assert!(a.kind == b.kind && b.kind == c.kind);
        for number in corners {
          used[*number as usize] = true;
        }
        let (same, flake) = (
          [b, c].iter().all(|p| (p.joint, p.share) == (a.joint, a.share)),
          a.kind == DragonKind::Flake,
        );
        let at = |p: &DragonPoint| if flake { p.way } else { p.place };
        let area = (at(b) - at(a)).cross(at(c) - at(a)).length();
        assert!(!same || area > NO_AREA, "a triangle without an area");
      }
    }
    // Where a row of a net is one point, some of them have no triangle.
    let idle = used.iter().filter(|used| !**used).count();
    assert!(idle * 100 < used.len(), "{idle} points are in no triangle");
  }

  #[test]
  fn r649_her_halves_are_mirror_images() {
    let mesh = DragonMesh::new();
    let mut rows: Vec<Vec<DragonPoint>> = vec![Vec::new(); JOINTS];
    for point in mesh.points() {
      if point.kind != DragonKind::Flake {
        rows[point.joint].push(*point);
      }
    }
    let same = |a: &DragonPoint, b: &DragonPoint| {
      a.kind == b.kind
        && (a.share - b.share).abs() < 1e-6
        && (a.place - b.place).length() < 1e-6
        && (a.normal - b.normal).length() < 1e-6
        && (a.shift - b.shift).length() < 1e-6
    };
    // The joints of a right side, and how far the left ones lie behind.
    let pairs = [
      (WINGS..WINGS + WING, WING),
      (LEGS..LEGS + LEG, LEG),
      (LIDS..LIDS + 2, 2),
    ];
    for (right, back) in pairs {
      for joint in right {
        // The place on a joint is the same on both sides.
        let (row, other) = (&rows[joint], &rows[joint + back]);
        assert!(!row.is_empty() && row.len() == other.len(), "{joint}");
        assert!(row.iter().zip(other).all(|(a, b)| same(a, b)), "{joint}");
      }
    }
    for (joint, row) in rows.iter().enumerate() {
      if (WINGS..SKULL).contains(&joint) || (LIDS..BREAST).contains(&joint) {
        continue;
      }
      for point in row {
        let image = point.mirrored();
        assert!(row.iter().any(|p| same(p, &image)), "{point:?}");
      }
    }
  }

  #[test]
  fn r649_her_skin_looks_outward() {
    let mesh = DragonMesh::new();
    let outward = |kind: DragonKind, middle: Vec3| {
      let points = mesh.points().iter().filter(|p| p.kind == kind);
      let (mut out, mut all) = (0, 0);
      for point in points {
        all += 1;
        out += usize::from((point.place - middle).dot(point.normal) > 0.0);
      }
      (out, all)
    };
    let (out, all) = outward(DragonKind::Body, Vec3::ZERO);
    assert_eq!(out, all);
    // The walls of the hollow look at the heart from behind it: they are
    // seen from within, which `dragon.wgsl` does not ask for them.
    let under = Vec3::new(0.0, -0.05, 0.0);
    let (out, all) = outward(DragonKind::Heart, under);
    assert_eq!(out, all);
  }

  #[test]
  fn r649_the_bytes_of_the_mesh_hold_every_point_and_triangle() {
    let mesh = DragonMesh::new();
    let points = mesh.points().len();
    assert_eq!(mesh.point_bytes().len(), points * POINT_BYTES as usize);
    let (bytes, ranges) = mesh.index_bytes();
    let counts = ALL.map(|part| mesh.triangles(part).len() as u32);
    let mut first = 0;
    for (range, count) in ranges.iter().zip(counts) {
      assert_eq!((range.start, range.end), (first, first + 3 * count));
      first = range.end;
    }
    assert_eq!(bytes.len(), 4 * first as usize);
    let (words, _) = bytes.as_chunks::<4>();
    let most = words.iter().map(|word| u32::from_le_bytes(*word)).max();
    assert!(most.is_some_and(|most| (most as usize) < points));
  }
}
