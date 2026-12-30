# Native Rust Animation System

Implemented entirely in native Rust inside `crates/ui/src/animation/` (zero GSAP, JS, or browser runtimes).

## Architecture
- `easing.rs` — `Linear`, `EaseIn`, `EaseOut`, `EaseInOut`, `CubicOut`, `CubicInOut`, `ExponentialOut`, `SmoothStep`.
- `transition.rs` — Monotonic-time `Tween` supporting delayed starts, smooth mid-flight `retarget(...)`, `reverse(...)`, and immediate snap under `MotionPreference::Reduced`.
- `timeline.rs` — Parallel and sequential transition composition.
- `scheduler.rs` — Bounded `AnimationRegistry` (`MAX_ACTIVE_ANIMATIONS = 256`) using `AnimationId` keys.

## Zero-Idle Demand Model
`AnimationRegistry::tick_subscription()` returns `Subscription::none()` whenever no transition is active, preventing permanent 60/120 FPS redraw loops. Completed tweens are pruned immediately on `tick(now)`.

To satisfy Iced 0.14.0's const-eval zero-sized closure requirement on `Subscription::map`, `tick_subscription()` returns `Subscription<Instant>` and callers map it with a zero-sized enum constructor (`.map(MyMsg::AnimTick)`).

## Default Durations (`psm_theme::MotionDurations`)
| Interaction | Duration |
| --- | ---: |
| Button hover | 120 ms |
| Button press | 80 ms |
| Checkbox | 140 ms |
| Toggle switch | 180 ms |
| Dropdown | 160 ms |
| Tooltip | 120 ms |
| Tab indicator | 200 ms |
| Sidebar expansion | 240 ms |
| Modal | 220 ms |
| Toast | 260 ms |
| Page transition | 220 ms |
| Progress / Chart | 300–350 ms |
| Splash | 300 ms |
