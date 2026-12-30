//! Constraints that can only just be met (#44849): a point 10 mm from the origin on a line 10 mm
//! away, links stretched to their length. Off the one place left for them the residual goes with
//! the square of the way, so LM, which stops at a residual of [`TOL`], stops 1.4e-4 mm beside it.
//!
//! LM shows such a place by how it ends: a step halves the way to it, so the residual falls to a
//! quarter, where it falls a thousandfold and more next to any other solution. Only a component
//! that ends so ([`crawls`]) is taken further, by [`turning_point::settle`]; the others cost
//! nothing more.

use cad_geom::turning_point::{self, Equations, Stopped};

use super::{Block, Layout, TOL, cancelled, local_system, residual_work, system};
use crate::model::Sketch;

/// The residual of a component LM crawled to is above this. Its last step began above [`TOL`] and
/// divided it by four, and it may be shared by the constraints of a chain.
pub(super) const LANDED: f64 = TOL / 64.0;

/// Whether a few more iterations took a residual from `before` to `after` as slowly as beside a
/// place that can only just be reached. (Constraints that are only weakly tied together do so as
/// well: [`settle`] tells them apart by their gradients.)
pub(super) fn crawls(before: f64, after: f64) -> bool {
    after >= LANDED && before < 8.0 * after
}

/// One component's constraints as equations of its unknowns.
struct Component<'a, 'b> {
    sk: &'a Sketch,
    lay: &'a Layout,
    blocks: &'a [(Block<'b>, Vec<usize>)],
    vars: &'a [usize],
    col: &'a [usize],
    /// Every value of the sketch; those of `vars` are set for each pose.
    x: Vec<f64>,
    spend: &'a mut dyn FnMut(usize) -> bool,
}

impl Component<'_, '_> {
    fn go_to(&mut self, pose: &[f64]) {
        for (&v, value) in self.vars.iter().zip(pose) {
            if let Some(slot) = self.x.get_mut(v) {
                *slot = *value;
            }
        }
    }

    /// Ask for the work of `evaluations` of the residuals, counted as LM's is.
    fn charge(&mut self, evaluations: usize) -> Result<(), Stopped> {
        self.work(residual_work(self.lay, self.blocks).saturating_mul(evaluations))
    }
}

impl Equations for Component<'_, '_> {
    fn residuals(&mut self, pose: &[f64]) -> Result<Vec<f64>, Stopped> {
        self.charge(1)?;
        self.go_to(pose);
        Ok(system(self.sk, self.lay, self.blocks, &mut self.x, false).0)
    }

    fn gradients(&mut self, pose: &[f64]) -> Result<Vec<Vec<f64>>, Stopped> {
        let n = self.vars.len();
        self.charge(n.saturating_mul(2).saturating_add(1))?;
        self.go_to(pose);
        let j = local_system(self.sk, self.lay, self.blocks, &mut self.x, self.col, n).1;
        Ok(j.data.chunks(n.max(1)).map(<[f64]>::to_vec).collect())
    }

    fn work(&mut self, multiplications: usize) -> Result<(), Stopped> {
        if (self.spend)(multiplications) && !cancelled() { Ok(()) } else { Err(Stopped) }
    }
}

/// Take the unknowns `vars` of a component LM crawled to on to the place its constraints can only
/// just be met at, if it is one. `col` gives their columns. `spend` is asked for each piece of
/// work, and the component is left as it is when it refuses one. Whether anything moved.
pub(super) fn settle(
    sk: &Sketch,
    lay: &Layout,
    blocks: &[(Block, Vec<usize>)],
    vars: &[usize],
    x: &mut [f64],
    col: &[usize],
    spend: &mut dyn FnMut(usize) -> bool,
) -> bool {
    if vars.len() > super::redundancy::MAX_REDUNDANCY_VARS {
        return false;
    }
    let pose: Vec<f64> = vars.iter().map(|v| x.get(*v).copied().unwrap_or(f64::NAN)).collect();
    let mut component = Component { sk, lay, blocks, vars, col, x: x.to_vec(), spend };
    let Some(settled) = turning_point::settle(&mut component, &pose, TOL) else { return false };
    for (&v, value) in vars.iter().zip(settled) {
        if let Some(slot) = x.get_mut(v) {
            *slot = value;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::{build_blocks, columns, initial_x, layout, points_on_curves};
    use super::*;
    use crate::{ConstraintKind, Hold, model::Vec2};

    /// The dense arithmetic is asked for with the evaluations, before it is done: a drag frame that
    /// can't pay for it leaves the points where they are.
    #[test]
    fn settling_asks_for_its_arithmetic_before_it_does_it() {
        // Ten links of 5 mm between points 50 mm apart: 18 unknowns and 10 equations.
        let mut sk = Sketch::new();
        let ids: Vec<usize> = (0..=10)
            .map(|k| sk.add_point(Vec2::new(f64::from(k) * 5.0, 2e-5 * cad_geom::det::sin(f64::from(k % 10) * 1.7)), None).unwrap())
            .collect();
        for k in [0, 10] {
            sk.points[ids[k]].fixed = true;
        }
        for pair in ids.windows(2) {
            sk.add_constraint(ConstraintKind::Distance { p: pair[0], q: pair[1], value: 5.0 }, None).unwrap();
        }
        let lay = layout(&sk, &Hold::default());
        let (blocks, _) = build_blocks(&sk, &lay, &points_on_curves(&sk));
        let vars: Vec<usize> = (0..lay.n).collect();
        assert_eq!((vars.len(), blocks.len()), (18, 10));
        let mut col = vec![usize::MAX; lay.n];
        columns(&mut col, &vars, &vars);
        let start = initial_x(&sk, &lay);

        let settle_with = |spend: &mut dyn FnMut(usize) -> bool| {
            let mut x = start.clone();
            (settle(&sk, &lay, &blocks, &vars, &mut x, &col, spend), x)
        };
        let mut asked = Vec::new();
        let (moved, x) = settle_with(&mut |work| {
            asked.push(work);
            true
        });
        assert!(moved && x.chunks(2).all(|p| p[1].abs() < 1e-11), "{x:?}");
        // Taking the gradients apart: each twice by the ones before it.
        let taken_apart = 2 * (2 * 18 + 10) * (0..10).sum::<usize>();
        assert!(asked.contains(&taken_apart), "{asked:?}");
        let (moved, x) = settle_with(&mut |work| work != taken_apart);
        assert!(!moved && x == start);
    }
}
