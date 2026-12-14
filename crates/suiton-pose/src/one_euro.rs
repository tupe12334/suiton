use std::f32::consts::PI;

/// One Euro filter for one scalar signal (Casiez, Roussel, Vogel; CHI 2012).
///
/// Low cutoff removes jitter when the signal is still. Raising `beta` lets fast
/// motion through with less lag.
#[derive(Debug, Clone)]
pub struct OneEuroFilter {
    min_cutoff: f32,
    beta: f32,
    d_cutoff: f32,
    /// Last filtered value and its filtered derivative.
    state: Option<(f32, f32)>,
}

impl OneEuroFilter {
    pub fn new(min_cutoff: f32, beta: f32) -> Self {
        Self {
            min_cutoff,
            beta,
            d_cutoff: 1.0,
            state: None,
        }
    }

    /// Filters `value`, which arrived `dt` seconds after the previous sample.
    pub fn filter(&mut self, value: f32, dt: f32) -> f32 {
        let Some((x_prev, dx_prev)) = self.state else {
            self.state = Some((value, 0.0));
            return value;
        };
        let dt = dt.max(f32::EPSILON);
        let dx = (value - x_prev) / dt;
        let a_d = smoothing_factor(dt, self.d_cutoff);
        let dx_hat = a_d * dx + (1.0 - a_d) * dx_prev;
        let cutoff = self.min_cutoff + self.beta * dx_hat.abs();
        let a = smoothing_factor(dt, cutoff);
        let x_hat = a * value + (1.0 - a) * x_prev;
        self.state = Some((x_hat, dx_hat));
        x_hat
    }

    pub fn reset(&mut self) {
        self.state = None;
    }
}

fn smoothing_factor(dt: f32, cutoff: f32) -> f32 {
    let tau = 1.0 / (2.0 * PI * cutoff);
    1.0 / (1.0 + tau / dt)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 30.0;

    #[test]
    fn constant_signal_stays_constant() {
        let mut f = OneEuroFilter::new(1.0, 0.0);
        for _ in 0..100 {
            assert!((f.filter(0.4, DT) - 0.4).abs() < 1e-6);
        }
    }

    #[test]
    fn jitter_is_reduced() {
        let mut f = OneEuroFilter::new(1.0, 0.0);
        f.filter(0.5, DT);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for i in 0..200 {
            let noisy = if i % 2 == 0 { 0.51 } else { 0.49 };
            let out = f.filter(noisy, DT);
            if i > 20 {
                lo = lo.min(out);
                hi = hi.max(out);
            }
        }
        assert!(hi - lo < 0.02 * 0.5, "output range {} too wide", hi - lo);
    }

    #[test]
    fn step_converges_to_new_value() {
        let mut f = OneEuroFilter::new(1.0, 0.0);
        f.filter(0.0, DT);
        let mut last = 0.0;
        for _ in 0..300 {
            let out = f.filter(1.0, DT);
            assert!(out >= last, "output must rise monotonically");
            last = out;
        }
        assert!(last > 0.99);
    }

    #[test]
    fn beta_reduces_lag_on_fast_motion() {
        let run = |beta: f32| {
            let mut f = OneEuroFilter::new(0.5, beta);
            f.filter(0.0, DT);
            let mut out = 0.0;
            for i in 1..=10 {
                out = f.filter(i as f32 * 0.1, DT);
            }
            out
        };
        assert!(
            run(5.0) > run(0.0),
            "higher beta should track fast motion closer"
        );
    }
}
