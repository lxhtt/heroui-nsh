//! 1:1 port of official HeroUI v3 (`@heroui/styles` 3.2.9) easing curves,
//! durations, and overlay/component entrance animations (`theme.css`,
//! `overlay-motion.css`, `drawer.css`, `modal.css`, `sheet.css`, `toast.css`).
//!
//! All helpers automatically honor `nsh_core::element::ambient::reduce_motion()`.

use nsh_core::TransformKind;
use nsh_core::element::reduce_motion;
use nsh_core::element::{AnimatedValue, Animation, Easing, Timing, animated_value};
use nsh_core::prelude::*;

// ---------------------------------------------------------------------------
// Official cubic-bezier curves from `packages/styles/themes/shared/theme.css`
// ---------------------------------------------------------------------------

/// `--ease-smooth: ease` (`cubic-bezier(0.25, 0.1, 0.25, 1.0)`).
pub const EASE_SMOOTH: (f32, f32, f32, f32) = (0.25, 0.1, 0.25, 1.0);
/// `--ease-out` (CSS default `ease-out`: `cubic-bezier(0.0, 0.0, 0.58, 1.0)`).
pub const EASE_OUT: (f32, f32, f32, f32) = (0.0, 0.0, 0.58, 1.0);
/// `--ease-out-quad: cubic-bezier(0.25, 0.46, 0.45, 0.94)`.
pub const EASE_OUT_QUAD: (f32, f32, f32, f32) = (0.25, 0.46, 0.45, 0.94);
/// `--ease-out-cubic: cubic-bezier(0.215, 0.61, 0.355, 1.0)`.
pub const EASE_OUT_CUBIC: (f32, f32, f32, f32) = (0.215, 0.61, 0.355, 1.0);
/// `--ease-out-quart: cubic-bezier(0.165, 0.84, 0.44, 1.0)`.
pub const EASE_OUT_QUART: (f32, f32, f32, f32) = (0.165, 0.84, 0.44, 1.0);
/// `--ease-out-quint: cubic-bezier(0.23, 1.0, 0.32, 1.0)`.
pub const EASE_OUT_QUINT: (f32, f32, f32, f32) = (0.23, 1.0, 0.32, 1.0);
/// `--ease-out-expo: cubic-bezier(0.19, 1.0, 0.22, 1.0)`.
pub const EASE_OUT_EXPO: (f32, f32, f32, f32) = (0.19, 1.0, 0.22, 1.0);
/// `--ease-out-circ: cubic-bezier(0.075, 0.82, 0.165, 1.0)`.
pub const EASE_OUT_CIRC: (f32, f32, f32, f32) = (0.075, 0.82, 0.165, 1.0);
/// `--ease-out-fluid: cubic-bezier(0.32, 0.72, 0.0, 1.0)` (Apple-style smooth stop).
pub const EASE_OUT_FLUID: (f32, f32, f32, f32) = (0.32, 0.72, 0.0, 1.0);
/// `--ease-in-out-cubic: cubic-bezier(0.645, 0.045, 0.355, 1.0)`.
pub const EASE_IN_OUT_CUBIC: (f32, f32, f32, f32) = (0.645, 0.045, 0.355, 1.0);
/// `--ease-in-out-quint: cubic-bezier(0.86, 0.0, 0.07, 1.0)`.
pub const EASE_IN_OUT_QUINT: (f32, f32, f32, f32) = (0.86, 0.0, 0.07, 1.0);

// ---------------------------------------------------------------------------
// Official component durations (ms)
// ---------------------------------------------------------------------------

pub const DUR_FAST: f32 = 100.0; // button bg/shadow, link color, overlay exit
pub const DUR_CONTROL: f32 = 150.0; // pills, fields, popover/select/modal backdrop enter
pub const DUR_PANEL: f32 = 200.0; // modal/alert-dialog/controls panel fade
pub const DUR_PRESS: f32 = 250.0; // button transform, progress indicator
pub const DUR_SLIDE: f32 = 300.0; // drawer/sheet/demo-controls slide
pub const DUR_FIELD_ERROR: f32 = 350.0; // field-error height reveal

/// Returns `0.0` when the user has requested reduced motion.
pub fn duration_ms(ms: f32) -> f32 {
    if reduce_motion() { 0.0 } else { ms }
}

/// Converts a cubic-bezier tuple to an `nsh_core` [`Easing`].
pub fn bezier(curve: (f32, f32, f32, f32)) -> Easing {
    Easing::Bezier(curve.0, curve.1, curve.2, curve.3)
}

/// Applies HeroUI's `--ease-smooth` transition curve (`duration` in ms).
pub fn style_smooth<S: Styled>(el: S, ms: f32) -> S {
    let d = duration_ms(ms);
    if d <= 0.0 {
        return el.transition_none();
    }
    let (x1, y1, x2, y2) = EASE_SMOOTH;
    el.duration(d).ease_bezier(x1, y1, x2, y2)
}

/// Applies HeroUI's `--ease-out-fluid` transition curve (`duration` in ms).
pub fn style_fluid<S: Styled>(el: S, ms: f32) -> S {
    let d = duration_ms(ms);
    if d <= 0.0 {
        return el.transition_none();
    }
    let (x1, y1, x2, y2) = EASE_OUT_FLUID;
    el.duration(d).ease_bezier(x1, y1, x2, y2)
}

/// Applies HeroUI's `--ease-out-quint` transition curve (`duration` in ms).
pub fn style_quint<S: Styled>(el: S, ms: f32) -> S {
    let d = duration_ms(ms);
    if d <= 0.0 {
        return el.transition_none();
    }
    let (x1, y1, x2, y2) = EASE_OUT_QUINT;
    el.duration(d).ease_bezier(x1, y1, x2, y2)
}

// ---------------------------------------------------------------------------
// Keyframe-backed entrance animations matching `overlay-motion.css` & `drawer.css`
// ---------------------------------------------------------------------------

/// `heroui-overlay-fade-in` (`opacity: 0 -> 1`).
pub fn overlay_fade_in<E: Element>(el: E, ms: f32) -> E {
    if reduce_motion() {
        return el;
    }
    let op = animated_value(0.0);
    let _ = op.timing(1.0, ms, bezier(EASE_OUT));
    el.bind_opacity(&op)
}

/// `heroui-overlay-enter-95` / `-105` with optional `translate` offset.
pub fn overlay_pop_in<E: Element>(el: E, initial_scale: f32, dx: f32, dy: f32, ms: f32) -> E {
    if reduce_motion() {
        return el;
    }
    let op = animated_value(0.0);
    let sc = animated_value(initial_scale);
    let tx = animated_value(dx);
    let ty = animated_value(dy);
    let timing = Timing::new(ms, bezier(EASE_SMOOTH));
    let mut anims = vec![
        Animation::timing(&op, 1.0, timing),
        Animation::timing(&sc, 1.0, timing),
    ];
    if dx.abs() > 0.01 {
        anims.push(Animation::timing(&tx, 0.0, timing));
    }
    if dy.abs() > 0.01 {
        anims.push(Animation::timing(&ty, 0.0, timing));
    }
    let _ = Animation::parallel(anims).start();
    let el = el
        .bind_opacity(&op)
        .bind_transform(TransformKind::Scale, &sc);
    let el = if dx.abs() > 0.01 {
        el.bind_transform(TransformKind::TranslateX, &tx)
    } else {
        el
    };
    if dy.abs() > 0.01 {
        el.bind_transform(TransformKind::TranslateY, &ty)
    } else {
        el
    }
}

/// `heroui-drawer-enter-{top,bottom,left,right}` (`--ease-out-fluid`, 300ms).
pub fn drawer_slide_in<E: Element>(el: E, dx: f32, dy: f32) -> E {
    if reduce_motion() {
        return el;
    }
    let op = animated_value(0.85);
    let tx = animated_value(dx);
    let ty = animated_value(dy);
    let timing = Timing::new(DUR_SLIDE, bezier(EASE_OUT_FLUID));
    let _ = Animation::parallel([
        Animation::timing(&op, 1.0, timing),
        Animation::timing(&tx, 0.0, timing),
        Animation::timing(&ty, 0.0, timing),
    ])
    .start();
    let el = el.bind_opacity(&op);
    let el = if dx.abs() > 0.01 {
        el.bind_transform(TransformKind::TranslateX, &tx)
    } else {
        el
    };
    if dy.abs() > 0.01 {
        el.bind_transform(TransformKind::TranslateY, &ty)
    } else {
        el
    }
}

/// `slot-value-in` subtle scale/fade for InputOTP slots & toast indicators.
pub fn slot_pop_in<E: Element>(el: E) -> E {
    if reduce_motion() {
        return el;
    }
    let sc: AnimatedValue = animated_value(0.85);
    let op: AnimatedValue = animated_value(0.0);
    let timing = Timing::new(150.0, bezier(EASE_OUT_QUINT));
    let _ = Animation::parallel([
        Animation::timing(&sc, 1.0, timing),
        Animation::timing(&op, 1.0, timing),
    ])
    .start();
    el.bind_opacity(&op)
        .bind_transform(TransformKind::Scale, &sc)
}

/// `toast-indicator-scale` + fade entrance for newly pushed toasts.
pub fn toast_enter<E: Element>(el: E) -> E {
    overlay_pop_in(el, 0.94, 0.0, 12.0, 220.0)
}
