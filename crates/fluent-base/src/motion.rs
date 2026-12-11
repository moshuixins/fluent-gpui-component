//! Fluent 动效 → gpui 动画的桥接。
//!
//! gpui 没有 CSS transition/transform,能用的只有:
//!
//! - `with_animation`(一次性/循环,给定 progress);
//! - `with_spring`(有状态、可中途重定向,适合 hover/checked 变化)。
//!
//! Fluent 的时长与曲线 token 在 `fluent_tokens::{Duration, Curve}` 里,这里把
//! 它们转成 gpui 需要的两种形式:
//!
//! - [`easing`]:把 9 条标准 cubic-bezier 曲线变成 `Fn(f32) -> f32`;
//! - [`spring`]:按"稳定时间 ≈ duration"反推临界阻尼弹簧参数。
//!
//! 弹簧只是贝塞尔的近似(它保留速度、可中断),但方向与节奏一致。

use fluent_tokens::{CubicBezier, Curve, Duration};
use gpui::SpringConfig;

/// 把 Fluent 时长转成临界阻尼弹簧(ζ = 1)。
///
/// 临界阻尼的稳定时间约为 `4 / ω0`,所以 `ω0 = 4 / duration`,
/// `stiffness = ω0²`、`damping = 2·ω0`(质量取 1)。
pub fn spring(duration: Duration) -> SpringConfig {
    spring_with_damping(duration, 1.0)
}

/// 带阻尼比的弹簧。`damping_ratio < 1` 会有轻微回弹,适合
/// `curveDecelerateMax` 这类"快出慢收"的曲线。
pub fn spring_with_damping(duration: Duration, damping_ratio: f32) -> SpringConfig {
    let seconds = (duration.ms() as f32 / 1000.0).max(0.001);
    let damping_ratio = damping_ratio.max(0.05);
    let omega = 4.0 / (seconds * damping_ratio);
    SpringConfig::new(omega * omega, 2.0 * damping_ratio * omega, 1.0)
}

/// 过阻尼弹簧:`damping_ratio > 1` 不会来回振荡,适合颜色过渡 ——
/// 从 hover 快速按到 pressed 再松开时,不会因为保留速度而冲过目标色。
///
/// 这里用 5% 稳定时间 ≈ duration 反推自然频率:
/// 慢根 `λ = ω0 / (ζ + √(ζ²-1))`,`e^{-λ·duration} = 0.05` → `λ = 3 / duration`。
pub fn spring_overdamped(duration: Duration, damping_ratio: f32) -> SpringConfig {
    let seconds = (duration.ms() as f32 / 1000.0).max(0.001);
    let zeta = damping_ratio.max(1.0);
    let omega = 3.0 * (zeta + (zeta * zeta - 1.0).sqrt()) / seconds;
    SpringConfig::new(omega * omega, 2.0 * zeta * omega, 1.0)
}

/// 把 Fluent 的三次贝塞尔曲线转成 gpui 的 progress → progress 缓动函数。
///
/// 曲线以时间 `x` 为输入、进度 `y` 为输出;这里用二分法反解 `t`,
/// 24 次迭代在 0..1 上足够精确(误差 < 1e-7)。
pub fn easing(curve: Curve) -> impl Fn(f32) -> f32 + 'static {
    let b = curve.bezier();
    move |x: f32| {
        let x = x.clamp(0.0, 1.0);
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }
        let mut lo = 0.0f32;
        let mut hi = 1.0f32;
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if bezier_axis(b, mid, true) < x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        bezier_axis(b, (lo + hi) / 2.0, false)
    }
}

fn bezier_axis(b: CubicBezier, t: f32, x_axis: bool) -> f32 {
    let (p1, p2) = if x_axis {
        (b.x1, b.x2)
    } else {
        (b.y1, b.y2)
    };
    let u = 1.0 - t;
    3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_hits_endpoints() {
        for curve in Curve::ALL {
            let f = easing(curve);
            assert_eq!(f(0.0), 0.0);
            assert_eq!(f(1.0), 1.0);
        }
    }

    #[test]
    fn linear_is_identity() {
        let f = easing(Curve::Linear);
        for i in 0..=10 {
            let x = i as f32 / 10.0;
            assert!((f(x) - x).abs() < 1e-4);
        }
    }

    #[test]
    fn overdamped_settles_near_duration() {
        let config = spring_overdamped(Duration::Faster, 2.0);
        let mut state = gpui::SpringState {
            position: 0.0,
            velocity: 0.0,
        };
        let dt = 1.0 / 60.0;
        let mut elapsed = 0.0;
        while state.position < 0.95 && elapsed < 2.0 {
            state = config.step(state, 1.0, dt);
            elapsed += dt;
        }
        assert!((0.1..=0.2).contains(&elapsed), "95% at {elapsed}");
    }

    #[test]
    fn spring_reaches_95_percent_near_duration() {
        let config = spring(Duration::Normal);
        let mut state = gpui::SpringState {
            position: 0.0,
            velocity: 0.0,
        };
        let dt = 1.0 / 60.0;
        let mut elapsed = 0.0;
        while state.position < 0.95 && elapsed < 2.0 {
            state = config.step(state, 1.0, dt);
            elapsed += dt;
        }
        // 临界阻尼 spring 到 95% 约在 4.7 / ω0 ≈ duration 处。
        assert!((0.2..=0.3).contains(&elapsed), "95% at {elapsed}");
    }
}
