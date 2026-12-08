use std::{
    f32::consts::TAU,
    time::{Duration, Instant},
};

use gpui::{prelude::*, *};

use super::{Mode, Notch, PAGE_BODY_WIDTH, Page, SettingsPage};
use crate::{
    appearance::AlertSound,
    icons::{TOMATO_RED, tomato},
    windows::audio::play_alert_sound,
};

pub(super) const PROMPT_HEIGHT: f32 = 38.0;
const REMINDER_INTERVAL: Duration = Duration::from_secs(30);
const ROUNDS: u8 = 4;
const PURPLE: u32 = 0xcf8fec;
const BREAK_GREEN: u32 = 0x83eea4;
const MUTED: u32 = 0xa7a2ae;
const CONTROL: u32 = 0x222126;
const RING_SIZE: f32 = 112.0;
const PICKER_HEIGHT: f32 = 22.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Focus,
    ShortBreak,
    LongBreak,
}

impl Phase {
    fn duration(self) -> Duration {
        Duration::from_secs(match self {
            Self::Focus => 25 * 60,
            Self::ShortBreak => 5 * 60,
            Self::LongBreak => 15 * 60,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    Idle,
    Ready,
    AwaitingChoice,
    Running(Instant),
    Paused(Duration),
}

#[derive(Clone, Copy)]
enum Action {
    Toggle,
    SkipPrompt,
    Stop,
    Reset,
}

#[derive(Default)]
struct Timer {
    phase: Phase,
    state: State,
    completed_rounds: u8,
    completed_short_breaks: [bool; (ROUNDS - 1) as usize],
}

impl Timer {
    fn remaining(&self, now: Instant) -> Duration {
        match self.state {
            State::Running(deadline) => deadline.saturating_duration_since(now),
            State::Paused(remaining) => remaining,
            State::Idle | State::Ready | State::AwaitingChoice => self.phase.duration(),
        }
    }

    fn progress(&self, now: Instant) -> f32 {
        let duration = self.phase.duration();
        let elapsed = duration.saturating_sub(self.remaining(now));
        elapsed.as_secs() as f32 / duration.as_secs_f32()
    }

    fn round(&self) -> u8 {
        match self.phase {
            Phase::Focus => self.completed_rounds + 1,
            _ => self.completed_rounds,
        }
    }

    fn break_progress(&self, after_round: u8, now: Instant) -> f32 {
        if self.completed_short_breaks[usize::from(after_round - 1)] {
            1.0
        } else if self.phase == Phase::ShortBreak && after_round == self.round() {
            self.progress(now)
        } else {
            0.0
        }
    }

    fn apply(&mut self, action: Action, now: Instant) {
        match action {
            Action::Toggle => {
                let remaining = self.remaining(now);
                self.state = match self.state {
                    State::Running(_) => State::Paused(remaining),
                    _ => State::Running(now + remaining),
                };
            }
            Action::SkipPrompt if self.state == State::AwaitingChoice => {
                if self.phase == Phase::Focus {
                    self.state = State::Ready;
                } else {
                    self.phase = Phase::Focus;
                    self.state = State::Running(now + self.phase.duration());
                }
            }
            Action::SkipPrompt => {}
            Action::Stop => *self = Self::default(),
            Action::Reset if self.state != State::Idle => self.state = State::Ready,
            Action::Reset => {}
        }
    }

    fn finish_if_due(&mut self, now: Instant) -> bool {
        if !matches!(self.state, State::Running(deadline) if now >= deadline) {
            return false;
        }
        match self.phase {
            Phase::Focus => {
                self.completed_rounds += 1;
                self.phase = if self.completed_rounds == ROUNDS {
                    self.completed_rounds = 0;
                    self.completed_short_breaks.fill(false);
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                };
            }
            Phase::ShortBreak => {
                self.completed_short_breaks[usize::from(self.completed_rounds - 1)] = true;
                self.phase = Phase::Focus;
            }
            Phase::LongBreak => self.phase = Phase::Focus,
        }
        self.state = State::AwaitingChoice;
        true
    }
}

#[derive(Default)]
pub(super) struct Pomodoro {
    timer: Timer,
    refresh: Option<Task<()>>,
    reminder: Option<Task<()>>,
    label: Option<String>,
    menu_open: bool,
}

impl Pomodoro {
    pub(super) fn in_cycle(&self) -> bool {
        self.timer.state != State::Idle
    }

    pub(super) fn awaiting_choice(&self) -> bool {
        self.timer.state == State::AwaitingChoice
    }

    pub(super) fn clear_removed_session(&mut self, names: &[String]) {
        if self
            .label
            .as_ref()
            .is_some_and(|label| !names.contains(label))
        {
            self.label = None;
        }
    }
}

impl Notch {
    pub(super) fn close_pomodoro_menu(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.pomodoro.menu_open) {
            cx.notify();
        }
    }

    fn show_pomodoro_prompt(&mut self, cx: &mut Context<Self>) {
        if matches!(self.mode, Mode::Preview(_)) {
            self.set_mode(self.hover_mode(), cx);
        }
        play_alert_sound(
            AlertSound::Pomodoro,
            &self.appearance.read(cx).notification_sounds,
        );
        self.sync_pomodoro_reminder(cx);
        self.sync_idle_policy(cx);
        cx.notify();
    }

    fn should_repeat_pomodoro_sound(&self, cx: &App) -> bool {
        let settings = self.appearance.read(cx);
        self.pomodoro.awaiting_choice()
            && settings.pomodoro_repeat_sound
            && settings
                .notification_sounds
                .get(AlertSound::Pomodoro)
                .enabled
    }

    pub(super) fn sync_pomodoro_reminder(&mut self, cx: &mut Context<Self>) {
        if !self.should_repeat_pomodoro_sound(cx) {
            self.pomodoro.reminder = None;
            return;
        }
        if self.pomodoro.reminder.is_some() {
            return;
        }
        self.pomodoro.reminder = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(REMINDER_INTERVAL).await;
                if !matches!(
                    this.update(cx, |notch, cx| {
                        if !notch.should_repeat_pomodoro_sound(cx) {
                            return false;
                        }
                        play_alert_sound(
                            AlertSound::Pomodoro,
                            &notch.appearance.read(cx).notification_sounds,
                        );
                        true
                    }),
                    Ok(true)
                ) {
                    break;
                }
            }
        }));
    }

    fn pomodoro_action(&mut self, action: Action, cx: &mut Context<Self>) {
        if matches!(action, Action::SkipPrompt) && !self.pomodoro.awaiting_choice() {
            return;
        }
        let now = Instant::now();
        self.pomodoro.refresh = None;
        if self.pomodoro.timer.finish_if_due(now) && matches!(action, Action::Toggle) {
            self.show_pomodoro_prompt(cx);
            return;
        }
        self.pomodoro.reminder = None;
        self.pomodoro.timer.apply(action, now);
        if let State::Running(deadline) = self.pomodoro.timer.state {
            self.pomodoro.refresh = Some(cx.spawn(async move |this, cx| {
                loop {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if !remaining.is_zero() {
                        // Wake when the next displayed second begins or the phase ends.
                        let next_tick =
                            remaining - Duration::from_secs(whole_seconds(remaining) - 1);
                        cx.background_executor().timer(next_tick).await;
                    }
                    let running = this.update(cx, |notch, cx| {
                        if notch.pomodoro.timer.finish_if_due(Instant::now()) {
                            notch.show_pomodoro_prompt(cx);
                            return false;
                        }
                        if matches!(
                            notch.mode,
                            Mode::Compact | Mode::Expanded(Some(Page::Pomodoro))
                        ) {
                            cx.notify();
                        }
                        true
                    });
                    if !matches!(running, Ok(true)) {
                        break;
                    }
                }
            }));
        }
        self.sync_idle_policy(cx);
        cx.notify();
    }

    pub(super) fn pomodoro_prompt(&self, cx: &Context<Self>) -> Div {
        let label = match self.pomodoro.timer.phase {
            Phase::Focus => "Start next focus session",
            Phase::ShortBreak => "Start 5 minute break",
            Phase::LongBreak => "Start 15 minute break",
        };
        div()
            .w_full()
            .h(px(PROMPT_HEIGHT))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(7.0))
            .px(px(12.0))
            .border_t_1()
            .border_color(rgba(0xffffff20))
            .text_size(px(13.0))
            .child(tomato(15.0))
            .child(div().flex_1().min_w(px(0.0)).truncate().child(label))
            .child(
                timer_button("pomodoro-prompt-start")
                    .flex_none()
                    .px(px(12.0))
                    .bg(rgb(0x8144b8))
                    .hover(|button| button.bg(rgb(0x9657cc)))
                    .cursor_pointer()
                    .child("Start")
                    .on_click(cx.listener(|notch, _, _, cx| {
                        if notch.pomodoro.awaiting_choice() {
                            notch.pomodoro_action(Action::Toggle, cx);
                        }
                    })),
            )
            .child(
                secondary_button("pomodoro-prompt-skip", true)
                    .flex_none()
                    .text_size(px(18.0))
                    .child("×")
                    .on_click(cx.listener(|notch, _, _, cx| {
                        notch.pomodoro_action(Action::SkipPrompt, cx);
                    })),
            )
    }

    pub(super) fn compact_pomodoro(&self, now: Instant) -> Div {
        div()
            .relative()
            .size(px(24.0))
            .flex()
            .items_center()
            .justify_center()
            .child(progress_ring(
                self.pomodoro.timer.progress(now),
                px(2.0),
                px(4.0),
            ))
            .child(tomato(13.0).top(px(-1.0)))
    }

    pub(super) fn pomodoro_panel(&self, now: Instant, cx: &Context<Self>) -> Div {
        let timer = &self.pomodoro.timer;
        let remaining = timer.remaining(now);
        let (symbol, action) = match timer.state {
            State::Running(_) => ("Ⅱ", "Pause"),
            State::Paused(_) => ("▶", "Resume"),
            State::Ready | State::Idle | State::AwaitingChoice => ("▶", "Start"),
        };
        div()
            .w(px(PAGE_BODY_WIDTH))
            .h(px(127.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .relative()
                    .size(px(RING_SIZE))
                    .flex_none()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(progress_ring(timer.progress(now), px(5.0), px(10.0)))
                    .child(tomato(16.0).top(px(-4.0)))
                    .child(
                        div()
                            .text_size(px(26.0))
                            .line_height(px(28.0))
                            .child(countdown(remaining)),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w(px(0.0))
                    .h(px(116.0))
                    .flex()
                    .flex_col()
                    .justify_center()
                    .when(self.pomodoro.menu_open, |panel| {
                        panel.child(self.pomodoro_picker_menu(cx))
                    })
                    .when(!self.pomodoro.menu_open, |panel| {
                        panel
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .text_size(px(20.0))
                                    .line_height(px(22.0))
                                    .child(tomato(17.0))
                                    .child("Pomodoro"),
                            )
                            .child(
                                div()
                                    .mt(px(7.0))
                                    .h(px(PICKER_HEIGHT))
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .child(focus_rounds(timer, now))
                                    .child(self.pomodoro_picker_toggle(cx)),
                            )
                            .child(
                                div()
                                    .mt(px(9.0))
                                    .flex()
                                    .gap(px(7.0))
                                    .child(
                                        timer_button("pomodoro-start-pause")
                                            .flex_1()
                                            .gap(px(6.0))
                                            .bg(rgb(0x8144b8))
                                            .cursor_pointer()
                                            .hover(|button| button.bg(rgb(0x9657cc)))
                                            .text_size(px(13.0))
                                            .child(div().text_size(px(10.0)).child(symbol))
                                            .child(action)
                                            .on_click(cx.listener(|notch, _, _, cx| {
                                                notch.pomodoro_action(Action::Toggle, cx);
                                            })),
                                    )
                                    .child(
                                        secondary_button("pomodoro-stop", self.pomodoro.in_cycle())
                                            .child(div().size(px(9.0)).bg(rgb(0xffffff)))
                                            .on_click(cx.listener(|notch, _, _, cx| {
                                                if notch.pomodoro.in_cycle() {
                                                    notch.pomodoro_action(Action::Stop, cx);
                                                }
                                            })),
                                    )
                                    .child(
                                        secondary_button(
                                            "pomodoro-reset",
                                            self.pomodoro.in_cycle(),
                                        )
                                        .text_size(px(19.0))
                                        .child("↺")
                                        .on_click(
                                            cx.listener(|notch, _, _, cx| {
                                                if notch.pomodoro.in_cycle() {
                                                    notch.pomodoro_action(Action::Reset, cx);
                                                }
                                            }),
                                        ),
                                    ),
                            )
                    }),
            )
    }

    fn pomodoro_picker_toggle(&self, cx: &Context<Self>) -> Stateful<Div> {
        let names = &self.appearance.read(cx).pomodoro_session_names;
        let selected = self.pomodoro.label.as_ref().or_else(|| names.first());
        div()
            .id("pomodoro-picker-toggle")
            .flex_1()
            .min_w(px(0.0))
            .h(px(PICKER_HEIGHT))
            .px(px(7.0))
            .flex()
            .items_center()
            .gap(px(5.0))
            .rounded_md()
            .border_1()
            .border_color(rgb(0x45424c))
            .bg(rgb(CONTROL))
            .hover(|button| button.bg(rgb(0x302e35)))
            .cursor_pointer()
            .text_size(px(13.0))
            .line_height(px(16.0))
            .child(picker_icon("list-bullets.svg"))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .truncate()
                    .children(selected.cloned()),
            )
            .child(picker_icon("chevron-down.svg"))
            .on_click(cx.listener(|notch, _, _, cx| {
                notch.pomodoro.menu_open = true;
                cx.notify();
            }))
    }

    fn pomodoro_picker_menu(&self, cx: &Context<Self>) -> Stateful<Div> {
        let names = &self.appearance.read(cx).pomodoro_session_names;
        let selected = self.pomodoro.label.as_ref().or_else(|| names.first());
        div()
            .id("pomodoro-picker-menu")
            .absolute()
            .top(px(-5.0))
            .right(px(0.0))
            .w(px(136.0))
            .h(px(123.0))
            .flex()
            .flex_col()
            .rounded_md()
            .overflow_hidden()
            .occlude()
            .bg(rgb(CONTROL))
            .border_1()
            .border_color(rgb(0x45424c))
            .text_size(px(13.0))
            .line_height(px(16.0))
            .on_mouse_down_out(cx.listener(|notch, _, _, cx| notch.close_pomodoro_menu(cx)))
            .child(
                div()
                    .h(px(26.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pl(px(8.0))
                    .pr(px(3.0))
                    .border_b_1()
                    .border_color(rgb(0x45424c))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .child(picker_icon("list-bullets.svg"))
                            .child("Sessions"),
                    )
                    .child(
                        div()
                            .id("close-pomodoro-picker")
                            .size(px(20.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_sm()
                            .cursor_pointer()
                            .hover(|button| button.bg(rgb(0x36343c)))
                            .child(picker_icon("x.svg"))
                            .on_click(cx.listener(|notch, _, _, cx| {
                                notch.close_pomodoro_menu(cx);
                            })),
                    ),
            )
            .child(
                div()
                    .id("pomodoro-picker-names")
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_y_scroll()
                    .when(names.is_empty(), |list| {
                        list.child(
                            div()
                                .p(px(8.0))
                                .text_color(rgb(MUTED))
                                .child("No saved sessions"),
                        )
                    })
                    .children(names.iter().enumerate().map(|(index, name)| {
                        let row = picker_row(index, name)
                            .when(Some(name) == selected, |row| row.text_color(rgb(PURPLE)));
                        let name = name.clone();
                        row.on_click(cx.listener(move |notch, _, _, cx| {
                            notch.pomodoro.label = Some(name.clone());
                            notch.close_pomodoro_menu(cx);
                        }))
                    })),
            )
            .child(
                picker_row("add-pomodoro-name", "+ Add")
                    .h(px(26.0))
                    .border_t_1()
                    .border_color(rgb(0x45424c))
                    .on_click(cx.listener(|notch, _, _, cx| {
                        notch.close_pomodoro_menu(cx);
                        notch.open_settings_page(Some(SettingsPage::Pomodoro), cx);
                    })),
            )
    }
}

fn timer_button(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
}

fn secondary_button(id: &'static str, enabled: bool) -> Stateful<Div> {
    timer_button(id)
        .w(px(28.0))
        .bg(rgb(CONTROL))
        .when(enabled, |button| {
            button
                .cursor_pointer()
                .hover(|style| style.bg(rgb(0x36343c)))
        })
        .when(!enabled, |button| button.opacity(0.45))
}

fn picker_icon(path: &'static str) -> Svg {
    svg()
        .path(path)
        .size(px(12.0))
        .flex_none()
        .text_color(rgb(MUTED))
}

fn picker_row(id: impl Into<ElementId>, label: &str) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(23.0))
        .px(px(8.0))
        .flex_none()
        .flex()
        .items_center()
        .hover(|style| style.bg(rgb(0x36343c)))
        .cursor_pointer()
        .child(div().min_w(px(0.0)).truncate().child(label.to_owned()))
}

fn focus_rounds(timer: &Timer, now: Instant) -> Div {
    let mut row = div().flex().flex_none().items_center().gap(px(1.0));
    for round in 1..=ROUNDS {
        let complete = round <= timer.completed_rounds;
        let color = if complete {
            0x8e60a8
        } else if round == timer.round() {
            PURPLE
        } else {
            0x68656d
        };
        row = row.child(
            div()
                .size(px(8.0))
                .rounded_full()
                .border_1()
                .border_color(rgb(color))
                .when(complete, |dot| dot.bg(rgb(color))),
        );
        if round < ROUNDS {
            row = row.child(break_connector(timer.break_progress(round, now)));
        }
    }
    row
}

fn break_connector(progress: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let at = |x, y| bounds.origin + point(px(x), px(y));
            let mut connector = PathBuilder::fill();
            connector.move_to(at(0.0, 0.0));
            connector.curve_to(at(10.0, 0.0), at(5.0, 3.5));
            connector.line_to(at(10.0, 6.0));
            connector.curve_to(at(0.0, 6.0), at(5.0, 2.5));
            connector.close();
            if let Ok(path) = connector.build() {
                if progress >= 1.0 {
                    window.paint_path(path, rgb(BREAK_GREEN));
                } else if progress > 0.0 {
                    window.paint_path(path.clone(), rgb(0x68656d));
                    let fill_bounds = Bounds::new(
                        bounds.origin,
                        size(bounds.size.width * progress, bounds.size.height),
                    );
                    window.with_content_mask(
                        Some(ContentMask {
                            bounds: fill_bounds,
                        }),
                        |window| {
                            window.paint_path(path, rgb(BREAK_GREEN));
                        },
                    );
                } else {
                    window.paint_path(path, rgb(0x68656d));
                }
            }
        },
    )
    .w(px(10.0))
    .h(px(6.0))
}

fn progress_ring(progress: f32, stroke: Pixels, marker_size: Pixels) -> impl IntoElement {
    div()
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .size_full()
        .child(
            div()
                .size_full()
                .rounded_full()
                .border(stroke)
                .border_color(rgb(if progress >= 1.0 {
                    TOMATO_RED
                } else {
                    0x383541
                })),
        )
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, (), window, _| {
                    let center = bounds.center();
                    let radius = (bounds.size.width - stroke) / 2.0;
                    let angle = progress * TAU;
                    let start = point(center.x, center.y - radius);
                    let marker = point(
                        center.x + radius * angle.sin(),
                        center.y - radius * angle.cos(),
                    );
                    let color = rgb(TOMATO_RED);
                    if progress > 0.0 && progress < 1.0 {
                        let mut arc = PathBuilder::stroke(stroke);
                        arc.move_to(start);
                        arc.arc_to(point(radius, radius), px(0.0), progress > 0.5, true, marker);
                        if let Ok(path) = arc.build() {
                            window.paint_path(path, color);
                        }
                    }
                    for (center, diameter) in [(start, stroke), (marker, marker_size)] {
                        let radius = diameter / 2.0;
                        let bounds =
                            Bounds::new(center - point(radius, radius), size(diameter, diameter));
                        window.paint_quad(fill(bounds, color).corner_radii(radius));
                    }
                },
            )
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .size_full(),
        )
}

fn whole_seconds(remaining: Duration) -> u64 {
    remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0)
}

fn countdown(remaining: Duration) -> String {
    let seconds = whole_seconds(remaining);
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::{Action, Duration, Instant, Phase, ROUNDS, State, Timer, countdown};

    #[test]
    fn pause_and_resume_keep_the_remaining_time() {
        let start = Instant::now();
        let mut timer = Timer::default();
        timer.apply(Action::Toggle, start);
        let paused = start + Duration::from_millis(1200);
        timer.apply(Action::Toggle, paused);
        let resumed = start + Duration::from_secs(120);
        assert_eq!(countdown(timer.remaining(resumed)), "24:59");
        timer.apply(Action::Toggle, resumed);
        assert_eq!(
            countdown(timer.remaining(resumed + Duration::from_secs(2))),
            "24:57"
        );
    }

    #[test]
    fn short_break_progress_pauses_and_stays_filled_after_completion() {
        let start = Instant::now();
        let mut timer = Timer::default();
        timer.apply(Action::Toggle, start);
        let break_start = start + Phase::Focus.duration();
        assert!(timer.finish_if_due(break_start));
        assert_eq!(timer.break_progress(1, break_start), 0.0);

        timer.apply(Action::Toggle, break_start);
        let halfway = break_start + Phase::ShortBreak.duration() / 2;
        assert_eq!(timer.break_progress(1, halfway), 0.5);
        assert_eq!(timer.break_progress(2, halfway), 0.0);
        timer.apply(Action::Toggle, halfway);
        let resumed = halfway + Duration::from_secs(60);
        assert_eq!(timer.break_progress(1, resumed), 0.5);
        timer.apply(Action::Toggle, resumed);
        let break_end = resumed + Phase::ShortBreak.duration() / 2;
        assert!(timer.finish_if_due(break_end));
        assert_eq!(timer.break_progress(1, break_end), 1.0);
        assert_eq!(timer.completed_rounds, 1);

        timer.apply(Action::Toggle, break_end);
        let focus_end = break_end + Phase::Focus.duration();
        assert!(!timer.finish_if_due(focus_end - Duration::from_millis(1)));
        assert_eq!(timer.completed_rounds, 1);
        assert!(timer.finish_if_due(focus_end));
        assert_eq!(timer.completed_rounds, 2);
        assert_eq!(timer.break_progress(1, focus_end), 1.0);
        assert_eq!(timer.break_progress(2, focus_end), 0.0);
    }

    #[test]
    fn phases_advance_once_and_each_waits_for_start() {
        let mut now = Instant::now();
        let mut timer = Timer::default();
        for round in 1..=ROUNDS {
            assert_eq!(timer.phase, Phase::Focus);
            assert_eq!(timer.round(), round);
            timer.apply(Action::Toggle, now);
            now += Duration::from_secs(25 * 60);
            assert!(!timer.finish_if_due(now - Duration::from_millis(1)));
            assert!(timer.finish_if_due(now));
            assert_eq!(timer.state, State::AwaitingChoice);
            assert!(!timer.finish_if_due(now + Duration::from_secs(3600)));
            let expected_break = if round == ROUNDS {
                assert_eq!(timer.completed_rounds, 0);
                assert_eq!(timer.round(), 0);
                for after_round in 1..ROUNDS {
                    assert_eq!(timer.break_progress(after_round, now), 0.0);
                }
                Phase::LongBreak
            } else {
                assert_eq!(timer.round(), round);
                Phase::ShortBreak
            };
            assert_eq!(timer.phase, expected_break);
            assert_eq!(
                countdown(timer.remaining(now)),
                if round == ROUNDS { "15:00" } else { "05:00" }
            );
            timer.apply(Action::Toggle, now);
            if expected_break == Phase::LongBreak {
                let halfway = now + Phase::LongBreak.duration() / 2;
                assert_eq!(timer.round(), 0);
                for after_round in 1..ROUNDS {
                    assert_eq!(timer.break_progress(after_round, halfway), 0.0);
                }
            }
            now += expected_break.duration();
            assert!(timer.finish_if_due(now));
            assert_eq!(timer.phase, Phase::Focus);
            assert_eq!(timer.state, State::AwaitingChoice);
            assert_eq!(countdown(timer.remaining(now)), "25:00");
            if expected_break == Phase::ShortBreak {
                for completed in 1..=round {
                    assert_eq!(timer.break_progress(completed, now), 1.0);
                }
            }
        }
        assert_eq!(timer.round(), 1);
        for round in 1..ROUNDS {
            assert_eq!(timer.break_progress(round, now), 0.0);
        }
    }

    #[test]
    fn skipping_a_break_starts_the_next_focus_and_rolls_over_after_the_fourth() {
        for (completed_rounds, next_round) in [(0, 2), (ROUNDS - 1, 1)] {
            let start = Instant::now();
            let mut timer = Timer {
                completed_rounds,
                completed_short_breaks: [completed_rounds == ROUNDS - 1; (ROUNDS - 1) as usize],
                ..Timer::default()
            };
            timer.apply(Action::Toggle, start);
            let finished = start + Phase::Focus.duration();
            assert!(timer.finish_if_due(finished));

            let skipped = finished + Duration::from_secs(40);
            timer.apply(Action::SkipPrompt, skipped);
            assert_eq!(timer.phase, Phase::Focus);
            assert_eq!(timer.round(), next_round);
            for round in 1..ROUNDS {
                assert_eq!(timer.break_progress(round, skipped), 0.0);
            }
            assert_eq!(
                timer.state,
                State::Running(skipped + Phase::Focus.duration())
            );
            timer.apply(Action::SkipPrompt, skipped + Duration::from_secs(1));
            assert_eq!(
                timer.state,
                State::Running(skipped + Phase::Focus.duration())
            );
        }
    }

    #[test]
    fn dismissing_a_focus_prompt_leaves_that_round_ready() {
        let start = Instant::now();
        let mut timer = Timer::default();
        timer.apply(Action::Toggle, start);
        let break_start = start + Phase::Focus.duration();
        assert!(timer.finish_if_due(break_start));
        timer.apply(Action::Toggle, break_start);
        let break_end = break_start + Phase::ShortBreak.duration();
        assert!(timer.finish_if_due(break_end));

        timer.apply(Action::SkipPrompt, break_end);
        assert_eq!(timer.phase, Phase::Focus);
        assert_eq!(timer.round(), 2);
        assert_eq!(timer.state, State::Ready);
        assert_eq!(
            timer.remaining(break_end + Duration::from_secs(40)),
            Phase::Focus.duration()
        );
    }

    #[test]
    fn reset_keeps_the_phase_but_stop_ends_the_cycle() {
        let start = Instant::now();
        let mut timer = Timer::default();
        timer.apply(Action::Toggle, start);
        let break_start = start + Phase::Focus.duration();
        assert!(timer.finish_if_due(break_start));
        timer.apply(Action::Reset, break_start);
        assert_eq!(timer.state, State::Ready);
        timer.apply(Action::Toggle, break_start);
        let later = break_start + Duration::from_secs(10);
        assert!(timer.break_progress(1, later) > 0.0);
        timer.apply(Action::Reset, later);
        assert_eq!(timer.state, State::Ready);
        assert_eq!(timer.phase, Phase::ShortBreak);
        assert_eq!(countdown(timer.remaining(later)), "05:00");
        assert_eq!(timer.break_progress(1, later), 0.0);
        timer.apply(Action::Toggle, later);
        let break_end = later + Phase::ShortBreak.duration();
        assert!(timer.finish_if_due(break_end));
        assert_eq!(timer.break_progress(1, break_end), 1.0);
        timer.apply(Action::Stop, break_end);
        assert_eq!(timer.state, State::Idle);
        assert_eq!(timer.phase, Phase::Focus);
        assert_eq!(timer.round(), 1);
        assert_eq!(timer.break_progress(1, break_end), 0.0);
    }
}
