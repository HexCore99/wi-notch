use gpui::{prelude::*, *};

use super::{save_error, setting_group, setting_row, step_button, update_settings};
use crate::appearance::{AppearanceSettings, MAX_ANIMATION_MS, MIN_ANIMATION_MS};

const STEP_MS: u32 = 25;

pub(super) struct AnimationPage {
    settings: Entity<AppearanceSettings>,
    save_failed: bool,
}

impl AnimationPage {
    pub(super) fn new(settings: Entity<AppearanceSettings>) -> Self {
        Self {
            settings,
            save_failed: false,
        }
    }

    fn duration_row(&self, label: &'static str, expanding: bool, cx: &Context<Self>) -> Div {
        let duration = self.settings.read(cx).animation.duration_ms(expanding);
        let button = |increase, enabled| {
            step_button(
                increase,
                enabled,
                cx.listener(move |page, _, _, cx| {
                    page.save_failed = update_settings(
                        &page.settings,
                        |settings| {
                            let duration = settings.animation.duration_ms(expanding);
                            let next = if increase {
                                duration + STEP_MS
                            } else {
                                duration - STEP_MS
                            };
                            settings.animation.set_duration_ms(expanding, next);
                        },
                        cx,
                    )
                    .is_err();
                    cx.notify();
                }),
            )
        };
        setting_row(
            label,
            div()
                .id(label)
                .flex()
                .items_center()
                .child(button(false, duration > MIN_ANIMATION_MS))
                .child(
                    div()
                        .w(px(74.0))
                        .text_center()
                        .child(format!("{duration} ms")),
                )
                .child(button(true, duration < MAX_ANIMATION_MS)),
        )
    }
}

impl Render for AnimationPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(setting_group(
                "Notch timing",
                [
                    self.duration_row("Expand duration", true, cx),
                    self.duration_row("Shrink duration", false, cx),
                ],
            ))
            .when(self.save_failed, |page| page.child(save_error()))
    }
}
