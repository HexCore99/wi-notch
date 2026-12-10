#![windows_subsystem = "windows"]
mod appearance;
mod icons;
mod notch_geometry;
mod prayer;
mod ui;
mod update;
mod windows;

use appearance::AppearanceSettings;
use gpui::{prelude::*, *};
use notch_geometry::notch_origin;
use ui::notch::Notch;
use windows::display::{monitors, selected_monitor};

fn main() {
    let app = gpui_platform::application().with_assets(icons::Icons);
    app.run(|cx: &mut App| {
        let width = 150.0;
        let height = 35.0;

        let mut settings = AppearanceSettings::load();
        if !windows::startup::is_packaged()
            && let Err(error) = windows::startup::set_portable_enabled(settings.open_on_startup)
        {
            eprintln!("Couldn’t configure wi-notch to open on startup: {error}");
        }
        let displays = monitors();
        let monitor = selected_monitor(&displays, settings.monitor.as_deref())
            .expect("Failed to get a display");
        if settings.monitor.as_deref() == Some(monitor.device.as_str())
            && monitor.identity() != monitor.device
        {
            settings.monitor = Some(monitor.identity().to_owned());
            if let Err(error) = settings.save() {
                eprintln!("Failed to save the monitor selection: {error}");
            }
        }
        let surface = Notch::surface_size(height, monitor.bounds.size.height);
        let origin = notch_origin(monitor.bounds, surface.width, settings.top_gap);
        let bounds = Bounds::new(origin, surface);
        let appearance = cx.new(|_| settings);

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                display_id: Some(monitor.display_id),
                titlebar: None,
                kind: WindowKind::PopUp,
                // The notch animates on hover without taking keyboard focus.
                inactive_frame_interval: None,
                is_resizable: false,
                is_minimizable: false,
                window_background: WindowBackgroundAppearance::Transparent,
                ..Default::default()
            },
            |window, cx| {
                windows::window::configure_window(window)
                    .expect("Failed to remove the window border");
                cx.new(|cx| Notch::new(width, height, displays, appearance, window, cx))
            },
        )
        .expect("Failed to open the notch window");
        cx.activate(true);
        update::confirm_startup();
    });
}
