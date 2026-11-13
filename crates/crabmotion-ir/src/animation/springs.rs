#[derive(Debug, Clone, Copy)]
pub struct SpringSolver {
    pub from: f32,
    pub to: f32,
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}

impl SpringSolver {
    pub fn new(from: f32, to: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            from,
            to,
            stiffness,
            damping,
            mass: 1.0,
        }
    }

    /// Analytical solution to second-order damped harmonic oscillator
    pub fn solve(&self, t_sec: f32) -> f32 {
        if t_sec <= 0.0 {
            return self.from;
        }

        let m = self.mass;
        let k = self.stiffness;
        let c = self.damping;

        let delta = self.to - self.from;
        let omega_0 = (k / m).sqrt();
        let zeta = c / (2.0 * (k * m).sqrt());

        if zeta < 1.0 {
            // Under-damped
            let omega_d = omega_0 * (1.0 - zeta * zeta).sqrt();
            let envelope = (-zeta * omega_0 * t_sec).exp();
            let response = 1.0 - envelope * ((omega_d * t_sec).cos() + (zeta * omega_0 / omega_d) * (omega_d * t_sec).sin());
            self.from + delta * response
        } else {
            // Over-damped / Critically damped
            let envelope = (-omega_0 * t_sec).exp();
            let response = 1.0 - envelope * (1.0 + omega_0 * t_sec);
            self.from + delta * response
        }
    }
}
