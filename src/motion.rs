//! 1:1 port of official HeroUI v3 (`@heroui/styles` 3.2.9) easing curves,
//! durations, enter/exit overlay animations, and component keyframes
//! (`theme.css`, `overlay-motion.css`, `drawer.css`, `modal.css`, `sheet.css`,
//! `toast.css`, `skeleton.css`, `progress-bar.css`, `input-otp.css`).
//!
//! All helpers honor HeroUI's **Animation** preference (`MotionPreference::System` follows
//! `nsh_core::element::reduce_motion()`, matching `[data-reduce-motion="true"|"false"]` in
//! `packages/styles/variants/index.css`).

use std::cell::RefCell;
use std::time::Duration;

use nsh_core::TransformKind;
use nsh_core::animation::{Keyframe, KeyframeTiming};
use nsh_core::element::{
    AnimatedValue, Animation, Easing, Timing, animated_value, reduce_motion, timer,
};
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
pub const DUR_FIELD_ERROR: f32 = 350.0; // field-error height reveal & toast enter

/// Global or subtree-scoped motion preference (`variants/index.css`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MotionPreference {
    #[default]
    System,
    Reduced,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct MotionScope(Signal<MotionPreference>);

thread_local! {
    static MOTION_PREF: RefCell<Option<(nsh_core::element::reactive::Owner, Signal<MotionPreference>)>> = const { RefCell::new(None) };
}

fn ensure_motion_pref() -> Signal<MotionPreference> {
    MOTION_PREF.with(|cell| {
        if let Some((owner, sig)) = *cell.borrow()
            && owner.is_live()
        {
            return sig;
        }
        let (owner, sig) =
            nsh_core::element::reactive::create_root(|| signal(MotionPreference::System));
        *cell.borrow_mut() = Some((owner, sig));
        sig
    })
}

/// Read the active global motion preference.
pub fn motion_preference() -> MotionPreference {
    ensure_motion_pref().get()
}

/// Override the global motion preference (`System`, `Reduced`, or `Full`).
pub fn set_motion_preference(pref: MotionPreference) {
    ensure_motion_pref().set(pref);
}

/// Resolve whether animations should currently be reduced (nearest [`MotionProvider`] -> global -> OS).
pub fn effective_reduce_motion() -> bool {
    let pref = nsh_core::element::reactive::use_context::<MotionScope>()
        .map(|s| s.0.get())
        .unwrap_or_else(|| ensure_motion_pref().get());
    match pref {
        MotionPreference::System => reduce_motion(),
        MotionPreference::Reduced => true,
        MotionPreference::Full => false,
    }
}

/// Subtree-scoped motion preference override (mirrors `[data-reduce-motion="true"|"false"]`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MotionProviderProps {
    #[prop(default)]
    pub preference: Prop<MotionPreference>,
    pub children: Prop<Children>,
}

#[component]
pub fn MotionProvider(props: MotionProviderProps) -> impl IntoElement {
    let pref = props.preference;
    let scoped = signal(pref.get_untracked());
    effect(move || {
        scoped.set(pref.get());
    });
    provide_context(MotionScope(scoped));
    view().child(props.children)
}

/// Returns `0.0` when reduced motion is active via system setting or [`MotionProvider`].
pub fn duration_ms(ms: f32) -> f32 {
    if effective_reduce_motion() { 0.0 } else { ms }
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
// Delayed-unmount presence hook (`enter` + `exit` animations)
// ---------------------------------------------------------------------------

/// Tracks `(mounted, exiting)` for overlays so closing plays exit keyframes
/// before the overlay portal is unmounted.
pub fn use_presence(open: Prop<bool>, exit_ms: f32) -> (Signal<bool>, Signal<bool>) {
    let mounted = signal(open.get_untracked());
    let exiting = signal(false);
    let generation = stored(0_u64);

    effect(move || {
        let is_open = open.get();
        let cur_gen = generation.get().wrapping_add(1);
        generation.replace(cur_gen);

        if is_open {
            exiting.set(false);
            mounted.set(true);
        } else if mounted.get_untracked() {
            let d = duration_ms(exit_ms);
            if d <= 0.0 {
                exiting.set(false);
                mounted.set(false);
            } else {
                exiting.set(true);
                spawn(async move {
                    timer(Duration::from_millis(d.round() as u64)).await;
                    if generation.get() == cur_gen && !open.get_untracked() {
                        exiting.set(false);
                        mounted.set(false);
                    }
                });
            }
        }
    });

    (mounted, exiting)
}

/// Same as [`use_presence`], for overlays backed by a local `Signal<bool>`.
pub fn use_presence_signal(open: Signal<bool>, exit_ms: f32) -> (Signal<bool>, Signal<bool>) {
    let mounted = signal(open.get_untracked());
    let exiting = signal(false);
    let generation = stored(0_u64);

    effect(move || {
        let is_open = open.get();
        let cur_gen = generation.get().wrapping_add(1);
        generation.replace(cur_gen);

        if is_open {
            exiting.set(false);
            mounted.set(true);
        } else if mounted.get_untracked() {
            let d = duration_ms(exit_ms);
            if d <= 0.0 {
                exiting.set(false);
                mounted.set(false);
            } else {
                exiting.set(true);
                spawn(async move {
                    timer(Duration::from_millis(d.round() as u64)).await;
                    if generation.get() == cur_gen && !open.get_untracked() {
                        exiting.set(false);
                        mounted.set(false);
                    }
                });
            }
        }
    });

    (mounted, exiting)
}

// ---------------------------------------------------------------------------
// Keyframe-backed entrance & exit animations (`overlay-motion.css` & `drawer.css`)
// ---------------------------------------------------------------------------

/// `heroui-overlay-fade-in` (`opacity: 0 -> 1`) or `heroui-overlay-fade-out` (`1 -> 0`).
pub fn overlay_fade<E: Element>(el: E, exiting: bool, enter_ms: f32, exit_ms: f32) -> E {
    if effective_reduce_motion() {
        return el;
    }
    let op = animated_value(if exiting { 1.0 } else { 0.0 });
    let _ = op.timing(
        if exiting { 0.0 } else { 1.0 },
        if exiting { exit_ms } else { enter_ms },
        bezier(EASE_OUT),
    );
    el.bind_opacity(&op)
}

/// `heroui-overlay-fade-in` (`opacity: 0 -> 1`).
pub fn overlay_fade_in<E: Element>(el: E, ms: f32) -> E {
    overlay_fade(el, false, ms, DUR_FAST)
}

/// `heroui-overlay-enter-95`/`-105` on enter, `heroui-overlay-exit` (`1 -> 0.95`, 100ms) on exit.
pub fn overlay_pop<E: Element>(
    el: E,
    exiting: bool,
    initial_scale: f32,
    dx: f32,
    dy: f32,
    enter_ms: f32,
    exit_ms: f32,
) -> E {
    if effective_reduce_motion() {
        return el;
    }
    if exiting {
        let op = animated_value(1.0);
        let sc = animated_value(1.0);
        let timing = Timing::new(exit_ms, bezier(EASE_SMOOTH));
        let _ = Animation::parallel([
            Animation::timing(&op, 0.0, timing),
            Animation::timing(&sc, 0.95, timing),
        ])
        .start();
        el.bind_opacity(&op)
            .bind_transform(TransformKind::Scale, &sc)
    } else {
        overlay_pop_in(el, initial_scale, dx, dy, enter_ms)
    }
}

/// `heroui-overlay-enter-95` / `-105` with optional `translate` offset.
pub fn overlay_pop_in<E: Element>(el: E, initial_scale: f32, dx: f32, dy: f32, ms: f32) -> E {
    if effective_reduce_motion() {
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

/// `heroui-drawer-enter-{top,bottom,left,right}` (300ms) & exit slide (220ms).
pub fn drawer_slide<E: Element>(el: E, exiting: bool, dx: f32, dy: f32) -> E {
    if effective_reduce_motion() {
        return el;
    }
    let (from_op, to_op, from_x, to_x, from_y, to_y, dur) = if exiting {
        (1.0, 0.0, 0.0, dx, 0.0, dy, 220.0)
    } else {
        (0.85, 1.0, dx, 0.0, dy, 0.0, DUR_SLIDE)
    };
    let op = animated_value(from_op);
    let tx = animated_value(from_x);
    let ty = animated_value(from_y);
    let timing = Timing::new(dur, bezier(EASE_OUT_FLUID));
    let _ = Animation::parallel([
        Animation::timing(&op, to_op, timing),
        Animation::timing(&tx, to_x, timing),
        Animation::timing(&ty, to_y, timing),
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

/// Reactive `overlay_fade` that drives enter/exit in-place without remounting children.
pub fn overlay_fade_reactive<E: Element>(
    el: E,
    exiting: Signal<bool>,
    enter_ms: f32,
    exit_ms: f32,
) -> E {
    if effective_reduce_motion() {
        return el;
    }
    let op = animated_value(0.0);
    effect(move || {
        if exiting.get() {
            let _ = op.timing(0.0, exit_ms, bezier(EASE_OUT));
        } else {
            let _ = op.timing(1.0, enter_ms, bezier(EASE_OUT));
        }
    });
    el.bind_opacity(&op)
}

/// Reactive `overlay_pop` that drives enter/exit in-place without remounting children.
pub fn overlay_pop_reactive<E: Element>(
    el: E,
    exiting: Signal<bool>,
    initial_scale: f32,
    dx: f32,
    dy: f32,
    enter_ms: f32,
    exit_ms: f32,
) -> E {
    if effective_reduce_motion() {
        return el;
    }
    let op = animated_value(0.0);
    let sc = animated_value(initial_scale);
    let tx = animated_value(dx);
    let ty = animated_value(dy);
    effect(move || {
        if exiting.get() {
            let timing = Timing::new(exit_ms, bezier(EASE_SMOOTH));
            let _ = Animation::parallel([
                Animation::timing(&op, 0.0, timing),
                Animation::timing(&sc, 0.95, timing),
            ])
            .start();
        } else {
            let timing = Timing::new(enter_ms, bezier(EASE_SMOOTH));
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
        }
    });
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

/// Reactive `drawer_slide` that drives enter/exit in-place without remounting children.
pub fn drawer_slide_reactive<E: Element>(el: E, exiting: Signal<bool>, dx: f32, dy: f32) -> E {
    if effective_reduce_motion() {
        return el;
    }
    let op = animated_value(0.85);
    let tx = animated_value(dx);
    let ty = animated_value(dy);
    effect(move || {
        if exiting.get() {
            let timing = Timing::new(220.0, bezier(EASE_OUT_FLUID));
            let _ = Animation::parallel([
                Animation::timing(&op, 0.0, timing),
                Animation::timing(&tx, dx, timing),
                Animation::timing(&ty, dy, timing),
            ])
            .start();
        } else {
            let timing = Timing::new(DUR_SLIDE, bezier(EASE_OUT_FLUID));
            let _ = Animation::parallel([
                Animation::timing(&op, 1.0, timing),
                Animation::timing(&tx, 0.0, timing),
                Animation::timing(&ty, 0.0, timing),
            ])
            .start();
        }
    });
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

/// `heroui-drawer-enter-{top,bottom,left,right}` (`--ease-out-fluid`, 300ms).
#[allow(dead_code)]
pub fn drawer_slide_in<E: Element>(el: E, dx: f32, dy: f32) -> E {
    drawer_slide(el, false, dx, dy)
}

/// `slot-value-in` subtle scale/fade for InputOTP slots.
pub fn slot_pop_in<E: Element>(el: E) -> E {
    if effective_reduce_motion() {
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

/// `toast-indicator-fade` (150ms) + `toast-indicator-scale` (200ms, `0.92 -> 1.0`).
pub fn indicator_swap_in<E: Element>(el: E) -> E {
    if effective_reduce_motion() {
        return el;
    }
    let op = animated_value(0.0);
    let sc = animated_value(0.92);
    let _ = Animation::parallel([
        Animation::timing(&op, 1.0, Timing::new(150.0, bezier(EASE_OUT_FLUID))),
        Animation::timing(&sc, 1.0, Timing::new(200.0, bezier(EASE_OUT_FLUID))),
    ])
    .start();
    el.bind_opacity(&op)
        .bind_transform(TransformKind::Scale, &sc)
}

/// Infinite horizontal shimmer sweep (`@keyframes skeleton`: `-100% -> 200%`, `2s linear infinite`).
pub fn shimmer_sweep<E: Element>(el: E, width_px: f32, rtl: bool) -> E {
    if effective_reduce_motion() {
        return el;
    }
    let span = width_px.max(120.0);
    let (start_x, end_x) = if rtl {
        (span, -span * 2.0)
    } else {
        (-span, span * 2.0)
    };
    let tx = animated_value(start_x);
    let mut timing = KeyframeTiming::new(2000.0);
    timing.easing = Easing::Linear;
    timing.iterations = None;
    let _ = tx.keyframes(
        [Keyframe::at(0.0, start_x), Keyframe::at(1.0, end_x)],
        timing,
    );
    el.bind_transform(TransformKind::TranslateX, &tx)
}

/// Infinite blinking caret (`@keyframes caret-blink`, `1.2s ease-out infinite`).
pub fn caret_blink<E: Element>(el: E) -> E {
    if effective_reduce_motion() {
        return el;
    }
    let op = animated_value(1.0);
    let mut timing = KeyframeTiming::new(1200.0);
    timing.easing = bezier(EASE_OUT);
    timing.iterations = None;
    let _ = op.keyframes(
        [
            Keyframe::at(0.0, 1.0),
            Keyframe::at(0.20, 0.0),
            Keyframe::at(0.50, 0.0),
            Keyframe::at(0.70, 1.0),
            Keyframe::at(1.0, 1.0),
        ],
        timing,
    );
    el.bind_opacity(&op)
}

/// Infinite indeterminate progress bar sweep (`@keyframes progress-bar-indeterminate`).
pub fn indeterminate_sweep<E: Element>(el: E, track_width_px: f32) -> E {
    if effective_reduce_motion() {
        return el;
    }
    let w = track_width_px.max(160.0);
    let tx = animated_value(-w * 0.45);
    let mut timing = KeyframeTiming::new(1500.0);
    timing.easing = bezier(EASE_IN_OUT_CUBIC);
    timing.iterations = None;
    let _ = tx.keyframes([Keyframe::at(0.0, -w * 0.45), Keyframe::at(1.0, w)], timing);
    el.bind_transform(TransformKind::TranslateX, &tx)
}

/// `toast-enter` physics helper (`350ms var(--ease-out-fluid)`).
#[allow(dead_code)]
pub fn toast_enter<E: Element>(el: E) -> E {
    overlay_pop_in(el, 0.96, 0.0, 24.0, DUR_FIELD_ERROR)
}
