import re
p='solidcore/crates/cad-geom/src/face_mark.rs'
s=open(p).read()
def r(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a)
    s=s.replace(a,b)
a=s.index("/// How many times its usual distance off the apex"); b=s.index("    let straight = vec![facing_side(bounds, apex), apex];")
s=s[:a]+'''/// How a leader leaves its box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LeaderStart {
    /// From the middle of the side that faces where it goes ([`facing_side`]).
    Side,
    /// From half the height of the left or right side, level for this length, then on. Over and under the
    /// box it takes the side nearer to where it goes.
    Landing(f64),
}

/// The points of a leader from the box with corners `min` and `max` on its way to `to`, without `to`: the
/// one on the box, and for a landing its end. A box that stands over or under `to` has a longer landing, up
/// to four times as long, so that the line on from it passes the box's corner; where that isn't enough it
/// goes along the box's height first. A `to` level with the start needs no landing.
#[must_use]
pub fn leave_box([min, max]: [Vec2; 2], to: Vec2, start: LeaderStart) -> Vec<Vec2> {
    let LeaderStart::Landing(length) = start else {
        return vec![facing_side([min, max], to)];
    };
    let middle = min.lerp(max, 0.5);
    let (edge, way) = if to.x < middle.x { (min.x, -1.0) } else { (max.x, 1.0) };
    let from = Vec2::new(edge, middle.y);
    let beyond = (to.x - edge) * way;
    let off = (to.y - middle.y).abs();
    if beyond > 0.0 && off <= 0.01 * length {
        return vec![from];
    }
    let landing = |length: f64, along: f64| Vec2::new(edge + way * length, middle.y + along);
    let half = 0.5 * (max.y - min.y);
    if beyond > 0.0 && off < half {
        return vec![from, landing(length.min(0.5 * beyond), 0.0)];
    }
    let pass = half + 0.3 * length;
    let inward = (-beyond).max(0.0);
    let needed = if off > pass { pass * inward / (off - pass) } else { f64::INFINITY };
    let reach = if inward > 0.0 { needed.clamp(length, MOST_STEPS * length) } else { length };
    let mut points = vec![from, landing(reach, 0.0)];
    if needed > reach && inward > 0.0 {
        let along = (pass * (inward + reach) - reach * off) / inward;
        points.push(landing(reach, along.min(off) * (to.y - middle.y).signum()));
    }
    points
}

/// How many times their usual length a leader's landing, and the distance of its bend off the apex, may be.
const MOST_STEPS: f64 = 4.0;

/// The way of a leader from the box with corners `min` and `max` to the apex of a triangle with the
/// base `base`, all on screen. It leaves the box as `start` says ([`leave_box`]), and its last piece runs
/// in the triangle's axis, from outside. So from the middle of a side it is straight when the box stands in
/// that axis, else it has one bend, `step` in front of the apex, or farther when a box behind the triangle
/// needs that to pass it. From a box right behind the triangle it goes round it, with a second bend. With a
/// triangle of no height, or a box over the apex, it goes straight there.
#[must_use]
pub fn leader_to_apex(bounds: [Vec2; 2], start: LeaderStart, apex: Vec2, base: [Vec2; 2], step: f64) -> Vec<Vec2> {
    let [min, max] = bounds;
    let leave = |to: Vec2| leave_box(bounds, to, start);
    let way = |to: Vec2, on: &[Vec2]| [leave(to), on.to_vec()].concat();
'''+s[b:]
r("    let straight = vec![facing_side(bounds, apex), apex];","    let straight = way(apex, &[apex]);")
r("    if beside.abs() <= 0.01 * step && front > height {","    if straight.len() == 2 && beside.abs() <= 0.01 * step && front > height {")
a=s.index("    let clear = |a: Vec2, b: Vec2| {"); b=s.index("    let bend = apex + out * near;")
s=s[:a]+'''    let clear = |way: &[Vec2]| {
        let sides = [(apex, base[0]), (base[0], base[1]), (base[1], apex)];
        way.iter().zip(way.iter().skip(1)).all(|(a, b)| {
            sides.into_iter().all(|(c, d)| !segments_meet(*a, *b, c, d))
                && base.into_iter().all(|corner| point_segment_distance(corner, *a, *b) > 0.2 * step)
        })
    };
'''+s[b:]
r('''    let from = facing_side(bounds, bend);
    let [beside, front] = in_axis(from);
    // Where the line from `from` has''','''    let [beside, front] = in_axis(leave(bend).last().copied().unwrap_or(bend));
    // Where the line from there has''')
r('''        let from = facing_side(bounds, bend);
        if !covers(bend) && clear(from, bend) {
            return vec![from, bend, apex];
        }
''','''        let to_bend = way(bend, &[bend]);
        if !covers(bend) && clear(&to_bend) {
            return [to_bend, vec![apex]].concat();
        }
''')
a=s.index("    let from = facing_side(bounds, round);"); b=s.index("}\n",s.index("    vec![facing_side(bounds, level)"))
s=s[:a]+'''    let to_round = way(round, &[round]);
    if covers(round) || clear(&to_round) {
        return [to_round, vec![bend, apex]].concat();
    }
    let level = middle + past;
    way(level, &[level, round, bend, apex])
'''+s[b:]
r('''            [middle - half, middle + half],
            Vec2::new(7.0, 0.0),''','''            [middle - half, middle + half],
            LeaderStart::Side,
            Vec2::new(7.0, 0.0),''')
s=s.rstrip()[:-1]+'''
    /// A frame's leader leaves the left or the right side, half way up, level, and goes straight on. Under or
    /// over the frame it passes the corner, and the frame's middle alone says which side it takes.
    #[test]
    fn a_landing_leaves_a_narrow_side_and_passes_the_box() {
        let (min, max) = (Vec2::new(-40.0, -10.0), Vec2::new(40.0, 10.0));
        let leave = |x: f64, y: f64| leave_box([min, max], Vec2::new(x, y), LeaderStart::Landing(10.0));
        let (left, right) = (Vec2::new(-40.0, 0.0), Vec2::new(40.0, 0.0));
        assert_eq!(leave(90.0, 0.0), [right]);
        assert_eq!(leave(90.0, 70.0), [right, Vec2::new(50.0, 0.0)]);
        assert_eq!(leave(-90.0, -5.0), [left, Vec2::new(-50.0, 0.0)]);
        // 30 in from the right side and 43 down: 13 * 30 / (43 - 13) along, the line is 13 down at the corner.
        assert_eq!(leave(10.0, 43.0), [right, Vec2::new(53.0, 0.0)]);
        for (step_x, step_y) in [(0.1, 0.0), (0.0, 0.1)] {
            let mut sides = 0;
            for start in [[-100.0, 15.0], [-100.0, -15.0], [-100.0, 60.0], [-20.0, 15.0], [35.0, 15.0], [70.0, -60.0]] {
                let mut before: Option<Vec<Vec2>> = None;
                for i in 0..2000 {
                    let to = Vec2::new(start[0] + step_x * f64::from(i), start[1] + step_y * f64::from(i));
                    let way = [leave(to.x, to.y), vec![to]].concat();
                    assert!(way[0] == left || way[0] == right, "{way:?}");
                    assert!((way[0].x > 0.0) == (to.x >= 0.0) && (way[1].y == 0.0 || way.len() == 2), "{way:?}");
                    let covered = way.windows(2).any(|p| segment_meets_box(p[0], p[1], min * 0.999, max * 0.999));
                    assert!(!covered, "{way:?}");
                    if let Some(before) = before {
                        sides += usize::from(before[0] != way[0]);
                    }
                    before = Some(way);
                }
            }
            assert_eq!(sides, if step_x > 0.0 { 4 } else { 0 }, "the side changes once on the way past the middle");
        }
    }

    /// To an arrowhead at a face seen as a line, 10 long and pointing down, a frame's leader comes in its axis
    /// too: a landing, then to one bend in front of the arrow.
    #[test]
    fn a_landing_goes_on_to_the_axis() {
        let base = [Vec2::new(-6.0, 0.0), Vec2::new(6.0, 0.0)];
        let way = |x: f64, y: f64| {
            let (middle, half) = (Vec2::new(x, y), Vec2::new(40.0, 10.0));
            leader_to_apex([middle - half, middle + half], LeaderStart::Landing(10.0), Vec2::new(0.0, -10.0), base, 8.0)
        };
        let points = [[60.0, -80.0], [50.0, -80.0], [0.0, -18.0], [0.0, -10.0]];
        assert_eq!(way(100.0, -80.0), points.map(|[x, y]| Vec2::new(x, y)));
        for (x, y) in [(0.0, -60.0), (5.0, -40.0), (-90.0, 30.0), (0.0, 50.0), (70.0, -18.0)] {
            let way = way(x, y);
            let last = way[way.len() - 2];
            assert!(last.x.abs() < 0.1 && last.y < -10.0, "{way:?}");
            for p in way.windows(2) {
                assert!(!segments_meet(p[0], p[1], base[0], base[1]), "{way:?}");
                let (centre, inner) = (Vec2::new(x, y), Vec2::new(39.99, 9.99));
                assert!(!segment_meets_box(p[0], p[1], centre - inner, centre + inner), "{way:?}");
            }
        }
    }
}
'''
open(p,'w').write(s)
