//! Coin/min curves of recent runs, used to tell which suffix tier (T, q, Q, ...) a
//! live reading belongs to.
//!
//! The rate grows by several orders of magnitude *within* a run (0 during the intro
//! sprint, a few T right after it, then q), so past runs are only comparable at the
//! same wave — a flat average of earlier runs would "correct" every genuine early-run
//! reading upwards.

/// Finished runs to compare against.
pub const MAX_RUNS: usize = 5;
/// Older runs are ignored: accounts grow, so stale rates mislead more than they help.
pub const MAX_AGE_DAYS: i64 = 7;
/// Aborted runs with fewer readings than this don't take up one of the slots.
pub const MIN_SNAPSHOTS: i64 = 50;
/// Runs that must agree before history is trusted over the raw reading — one run that
/// was itself recorded in the wrong tier must not propagate to the next.
const MIN_AGREEING_RUNS: usize = 2;
/// How far (in waves) a past snapshot may be from the current wave. Wave skips leave
/// gaps of 10 during the intro sprint.
const MAX_WAVE_DISTANCE: u32 = 15;

/// One finished run: `(wave, coin/min)` sorted by wave.
#[derive(Debug, Clone, Default)]
pub struct RunCurve {
    pub tier: Option<u32>,
    pub points: Vec<(u32, f64)>,
}

impl RunCurve {
    /// Rate at the snapshot nearest to `wave`, if one is close enough.
    fn rate_near(&self, wave: u32) -> Option<f64> {
        let after = self.points.partition_point(|&(w, _)| w < wave);
        let before = after.checked_sub(1).and_then(|i| self.points.get(i));
        [before, self.points.get(after)]
            .into_iter()
            .flatten()
            .min_by_key(|(w, _)| w.abs_diff(wave))
            .filter(|(w, _)| w.abs_diff(wave) <= MAX_WAVE_DISTANCE)
            .map(|&(_, rate)| rate)
    }
}

#[derive(Debug, Clone, Default)]
pub struct CoinHistory {
    runs: Vec<RunCurve>,
}

impl CoinHistory {
    pub fn new(mut runs: Vec<RunCurve>) -> Self {
        for run in &mut runs {
            run.points.sort_by_key(|&(wave, _)| wave);
        }
        Self { runs }
    }

    /// Typical rate of recent runs on this tier at this wave. `None` when there is too
    /// little data, or when the runs disagree about the suffix tier with no majority.
    /// Runs at zero count against: some run types genuinely earn nothing.
    pub fn expected(&self, tier: u32, wave: u32) -> Option<f64> {
        let mut rates: Vec<f64> = self
            .runs
            .iter()
            .filter(|run| run.tier == Some(tier))
            .filter_map(|run| run.rate_near(wave))
            .collect();
        let runs_here = rates.len();
        rates.retain(|&r| r > 0.0);
        rates.sort_by(f64::total_cmp);
        let median = *rates.get(rates.len() / 2)?;
        let agreeing = rates
            .iter()
            .filter(|&&r| same_suffix_tier(r, median))
            .count();
        (agreeing >= MIN_AGREEING_RUNS && agreeing * 2 > runs_here).then_some(median)
    }
}

/// Whole suffix tiers (factors of 1000) between `v` and `reference`, rounded.
pub fn suffix_tier_gap(v: f64, reference: f64) -> f64 {
    ((reference / v).ln() / 1000f64.ln()).round()
}

/// Both positive and less than half a suffix tier (~31x) apart.
pub fn same_suffix_tier(a: f64, b: f64) -> bool {
    a > 0.0 && b > 0.0 && suffix_tier_gap(a, b) == 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(rate: f64) -> RunCurve {
        RunCurve {
            tier: Some(18),
            points: vec![(1800, 20.0e12), (2000, rate)],
        }
    }

    #[test]
    fn expected_outvotes_runs_recorded_in_the_wrong_tier() {
        let h = CoinHistory::new(vec![run(5e18), run(5e12), run(5e15), run(6e15), run(4e15)]);
        assert_eq!(h.expected(18, 2005), Some(5e15));
        assert_eq!(h.expected(18, 1800), Some(20.0e12));
    }

    #[test]
    fn expected_needs_nearby_agreeing_runs_on_the_same_tier() {
        let h = CoinHistory::new(vec![run(5e15), run(5e15)]);
        assert_eq!(h.expected(18, 1900), None, "no snapshot near this wave");
        assert_eq!(h.expected(1, 2000), None, "other tiers aren't comparable");
        assert_eq!(CoinHistory::new(vec![run(5e15)]).expected(18, 2000), None);
        let split = CoinHistory::new(vec![run(5e15), run(5e15), run(5e18), run(5e18)]);
        assert_eq!(split.expected(18, 2000), None, "no majority");
        let zeros = CoinHistory::new(vec![run(5e15), run(5e15), run(0.0), run(0.0)]);
        assert_eq!(zeros.expected(18, 2000), None, "genuine zeros count");
        let one_zero = CoinHistory::new(vec![run(5e15), run(5e15), run(0.0)]);
        assert_eq!(one_zero.expected(18, 2000), Some(5e15));
    }
}
