use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use amd_driver_ubuntu::{DisplayColorClient, Monitor};
use gtk::prelude::*;

#[derive(Clone, Copy)]
enum Action {
    Refresh,
    Preview,
    Keep,
    Revert,
    Reset,
}

struct Connection {
    client: DisplayColorClient,
    handlers: Option<(glib::SignalHandlerId, glib::SignalHandlerId)>,
}

impl Drop for Connection {
    fn drop(&mut self) {
        if let Some(handlers) = self.handlers.take() {
            self.client.disconnect_changed(handlers);
        }
    }
}

struct ActivePreview {
    monitor_id: String,
    value: f64,
    token: u32,
    deadline: Instant,
}

struct DisplayView {
    names: gtk::StringList,
    display: gtk::DropDown,
    saturation: gtk::Scale,
    current: gtk::Label,
    confirmed: gtk::Label,
    availability: gtk::Label,
    countdown: gtk::Label,
    status: gtk::Label,
    refresh: gtk::Button,
    preview_button: gtk::Button,
    keep: gtk::Button,
    revert: gtk::Button,
    reset: gtk::Button,
    connection: RefCell<Option<Connection>>,
    monitors: RefCell<Vec<Monitor>>,
    preview: RefCell<Option<ActivePreview>>,
    busy: Cell<bool>,
    refresh_pending: Cell<bool>,
    list_failed: Cell<bool>,
    replacing_monitors: Cell<bool>,
    closed: Cell<bool>,
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("io.github.abdulloh404.AmdDriverUbuntu")
        .build();
    app.connect_activate(|app| {
        if let Some(window) = app.active_window() {
            window.present();
        } else {
            DisplayView::open(app);
        }
    });
    app.run()
}

impl DisplayView {
    fn open(app: &gtk::Application) {
        let names = gtk::StringList::new(&[]);
        let display = gtk::DropDown::new(Some(names.clone()), None::<gtk::Expression>);
        display.set_hexpand(true);
        display.set_selected(gtk::INVALID_LIST_POSITION);

        let saturation = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 150.0, 1.0);
        saturation.set_hexpand(true);
        saturation.set_digits(1);
        saturation.set_draw_value(true);
        saturation.set_value_pos(gtk::PositionType::Top);
        saturation.set_format_value_func(|_, value| percent(value));

        let view = Rc::new(Self {
            names,
            display,
            saturation,
            current: readout(),
            confirmed: readout(),
            availability: caption(),
            countdown: caption(),
            status: gtk::Label::builder()
                .accessible_role(gtk::AccessibleRole::Status)
                .wrap(true)
                .xalign(0.0)
                .build(),
            refresh: gtk::Button::with_mnemonic("_Refresh"),
            preview_button: gtk::Button::with_mnemonic("_Preview"),
            keep: gtk::Button::with_mnemonic("_Keep changes"),
            revert: gtk::Button::with_mnemonic("Re_vert"),
            reset: gtk::Button::with_mnemonic("R_eset"),
            connection: RefCell::new(None),
            monitors: RefCell::new(Vec::new()),
            preview: RefCell::new(None),
            busy: Cell::new(false),
            refresh_pending: Cell::new(false),
            list_failed: Cell::new(false),
            replacing_monitors: Cell::new(false),
            closed: Cell::new(false),
        });
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("AMD Driver Ubuntu")
            .default_width(560)
            .child(&view.layout())
            .build();
        view.bind();
        view.show_status("Loading displays…");
        view.request(Action::Refresh);
        window.connect_destroy(move |_| {
            view.closed.set(true);
            view.connection.borrow_mut().take();
        });
        window.present();
    }

    fn layout(&self) -> gtk::Box {
        let body = gtk::Box::new(gtk::Orientation::Vertical, 16);
        body.set_margin_top(24);
        body.set_margin_bottom(24);
        body.set_margin_start(24);
        body.set_margin_end(24);

        let title = left_label("");
        title.set_markup("<span size=\"xx-large\" weight=\"bold\">Display color</span>");
        body.append(&title);

        let monitor = gtk::Box::new(gtk::Orientation::Vertical, 6);
        monitor.append(&mnemonic_label("_Monitor", &self.display));
        let chooser = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        chooser.append(&self.display);
        chooser.append(&self.refresh);
        monitor.append(&chooser);
        monitor.append(&self.availability);
        body.append(&monitor);

        let readouts = gtk::Box::new(gtk::Orientation::Horizontal, 16);
        readouts.set_homogeneous(true);
        readouts.set_margin_top(12);
        readouts.set_margin_bottom(12);
        readouts.set_margin_start(16);
        readouts.set_margin_end(16);
        for (name, value) in [
            ("Current saturation", &self.current),
            ("Confirmed saturation", &self.confirmed),
        ] {
            let reading = gtk::Box::new(gtk::Orientation::Vertical, 4);
            let label = left_label(name);
            label.add_css_class("dim-label");
            reading.append(&label);
            reading.append(value);
            readouts.append(&reading);
        }
        let panel = gtk::Frame::new(None);
        panel.set_child(Some(&readouts));
        body.append(&panel);

        let adjustment = gtk::Box::new(gtk::Orientation::Vertical, 6);
        adjustment.append(&mnemonic_label("_Saturation", &self.saturation));
        adjustment.append(&self.saturation);
        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        self.preview_button.add_css_class("suggested-action");
        self.keep.add_css_class("suggested-action");
        actions.append(&self.preview_button);
        actions.append(&self.reset);
        actions.append(&self.keep);
        actions.append(&self.revert);
        adjustment.append(&actions);
        adjustment.append(&self.countdown);
        body.append(&adjustment);
        body.append(&self.status);
        body
    }

    fn bind(self: &Rc<Self>) {
        for (button, action) in [
            (&self.refresh, Action::Refresh),
            (&self.preview_button, Action::Preview),
            (&self.keep, Action::Keep),
            (&self.revert, Action::Revert),
            (&self.reset, Action::Reset),
        ] {
            let view = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                if let Some(view) = view.upgrade() {
                    view.request(action);
                }
            });
        }

        let view = Rc::downgrade(self);
        self.display.connect_selected_notify(move |_| {
            if let Some(view) = view.upgrade().filter(|view| !view.replacing_monitors.get()) {
                view.paint_selection(false);
            }
        });
        let view = Rc::downgrade(self);
        self.saturation.connect_value_changed(move |_| {
            if let Some(view) = view.upgrade() {
                view.update_controls();
            }
        });
    }

    fn request(self: &Rc<Self>, action: Action) {
        if self.closed.get() {
            return;
        }
        if self.busy.replace(true) {
            if matches!(action, Action::Refresh) {
                self.refresh_pending.set(true);
            }
            return;
        }
        self.update_controls();

        let view = self.clone();
        glib::MainContext::default().spawn_local(async move {
            let result = view.execute(action).await;
            if view.closed.get() {
                return;
            }
            view.busy.set(false);
            match result {
                Ok(Some(message)) => view.show_status(message),
                Ok(None) => {}
                Err(error) => view.show_status(&error),
            }
            view.update_controls();
            if view.refresh_pending.replace(false) {
                view.request(Action::Refresh);
            }
        });
    }

    async fn get_connection(self: &Rc<Self>) -> Result<DisplayColorClient, glib::Error> {
        if let Some(connection) = self.connection.borrow().as_ref() {
            return Ok(connection.client.clone());
        }
        let client = DisplayColorClient::connect().await?;
        if self.closed.get() {
            return Ok(client);
        }
        let view = Rc::downgrade(self);
        let handlers = client.connect_changed(move || {
            if let Some(view) = view.upgrade() {
                view.request(Action::Refresh);
            }
        });
        *self.connection.borrow_mut() = Some(Connection {
            client: client.clone(),
            handlers: Some(handlers),
        });
        Ok(client)
    }

    async fn execute(self: &Rc<Self>, action: Action) -> Result<Option<&'static str>, String> {
        let client = self.get_connection().await.map_err(|error| {
            self.list_failed.set(true);
            format!(
                "Could not connect to the display color service. {}",
                error.message()
            )
        })?;
        if self.closed.get() {
            return Ok(None);
        }
        let operation = self.apply(&client, action).await;

        // การอ่านสถานะหลังคำสั่งครอบคลุม Changed ที่ได้รับก่อนเริ่มอ่าน
        self.refresh_pending.set(false);
        let listing = client.list_monitors().await;
        if self.closed.get() {
            return Ok(None);
        }
        match listing {
            Ok(monitors) => {
                let recovered = self.list_failed.replace(false);
                let empty = monitors.is_empty();
                self.update_monitors(monitors, matches!(action, Action::Refresh));
                if matches!(action, Action::Refresh) {
                    if empty {
                        return Ok(Some("No active displays."));
                    }
                    if recovered
                        || self.status.text() == "Loading displays…"
                        || self.status.text() == "No active displays."
                    {
                        return Ok(Some(""));
                    }
                }
            }
            Err(error) => {
                self.list_failed.set(true);
                if self.preview.borrow().is_none() {
                    self.update_monitors(Vec::new(), false);
                }
                let read_error = format!("Could not read display state. {}", error.message());
                return Err(match operation {
                    Ok(Some(message)) if !message.is_empty() => format!("{message} {read_error}"),
                    Err(error) => format!("{} {} {read_error}", action.failure(), error.message()),
                    _ => read_error,
                });
            }
        }
        operation.map_err(|error| format!("{} {}", action.failure(), error.message()))
    }

    async fn apply(
        self: &Rc<Self>,
        client: &DisplayColorClient,
        action: Action,
    ) -> Result<Option<&'static str>, glib::Error> {
        match action {
            Action::Refresh => Ok(None),
            Action::Preview => {
                let Some(monitor) = self.selected_monitor().filter(|monitor| monitor.available)
                else {
                    return Ok(Some("Choose an available display."));
                };
                let value = self.saturation.value();
                let preview = client.preview(&monitor.id, value).await?;
                if !self.closed.get() {
                    self.show_status("");
                    self.track_preview(ActivePreview {
                        monitor_id: monitor.id,
                        value,
                        token: preview.token,
                        deadline: Instant::now()
                            + Duration::from_secs(u64::from(preview.timeout_seconds)),
                    });
                }
                Ok(None)
            }
            Action::Keep | Action::Revert => {
                let token = self.preview.borrow().as_ref().map(|preview| preview.token);
                let Some(token) = token else {
                    return Ok(Some("The preview has ended."));
                };
                let message = if matches!(action, Action::Keep) {
                    client.confirm(token).await?;
                    "Saturation confirmed."
                } else {
                    client.cancel(token).await?;
                    "Preview reverted."
                };
                self.clear_preview();
                Ok(Some(message))
            }
            Action::Reset => {
                let Some(monitor) = self.selected_monitor().filter(|monitor| monitor.available)
                else {
                    return Ok(Some("Choose an available display."));
                };
                client.reset(&monitor.id).await?;
                Ok(Some("Display saturation reset."))
            }
        }
    }

    fn selected_monitor(&self) -> Option<Monitor> {
        self.monitors
            .borrow()
            .get(self.display.selected() as usize)
            .cloned()
    }

    fn update_monitors(&self, mut monitors: Vec<Monitor>, preserve_draft: bool) {
        for monitor in &mut monitors {
            if monitor.available
                && (!monitor.min.is_finite()
                    || !monitor.max.is_finite()
                    || monitor.min >= monitor.max
                    || !monitor.effective.is_finite()
                    || !monitor.confirmed.is_finite())
            {
                monitor.available = false;
                monitor.reason =
                    "This display reported an invalid saturation range or value.".into();
            }
        }
        let previous = self.selected_monitor();
        let preserve_draft = preserve_draft
            && previous.as_ref().is_some_and(|monitor| {
                monitor.available && (monitor.effective - self.saturation.value()).abs() >= 0.01
            });
        let mut state = self.monitors.borrow_mut();
        let matching = previous.as_ref().and_then(|previous| {
            monitors
                .iter()
                .position(|monitor| monitor.id == previous.id)
        });
        let selected = match matching {
            Some(index) => index as u32,
            None if state.is_empty() && !monitors.is_empty() => 0,
            None => gtk::INVALID_LIST_POSITION,
        };
        let rebuild = !state
            .iter()
            .map(|monitor| (&monitor.id, &monitor.label))
            .eq(monitors.iter().map(|monitor| (&monitor.id, &monitor.label)));
        let preview_invalid = self.preview.borrow().as_ref().is_some_and(|preview| {
            !monitors.iter().any(|monitor| {
                monitor.id == preview.monitor_id
                    && monitor.available
                    && (monitor.effective - preview.value).abs() < 0.01
            })
        });
        let replaced_count = state.len() as u32;
        *state = monitors;
        drop(state);

        if preview_invalid {
            self.clear_preview();
            self.show_status("Preview ended. Display state was refreshed.");
        }
        self.replacing_monitors.set(true);
        if rebuild {
            let monitors = self.monitors.borrow();
            let names: Vec<_> = monitors
                .iter()
                .map(|monitor| monitor.label.as_str())
                .collect();
            self.names.splice(0, replaced_count, &names);
        }
        self.display.set_selected(selected);
        self.replacing_monitors.set(false);
        self.paint_selection(preserve_draft && matching.is_some() && !preview_invalid);
    }

    fn paint_selection(&self, preserve_draft: bool) {
        let selection = self.selected_monitor();
        if let Some(monitor) = selection.as_ref() {
            if monitor.available {
                let draft = if preserve_draft {
                    self.saturation.value()
                } else {
                    monitor.effective
                };
                self.saturation.set_range(monitor.min, monitor.max);
                self.saturation
                    .set_value(draft.clamp(monitor.min, monitor.max));
                self.current.set_text(&percent(monitor.effective));
                self.confirmed.set_text(&percent(monitor.confirmed));
            } else {
                self.current.set_text("—");
                self.confirmed.set_text("—");
            }
            self.availability.set_text(&monitor.reason);
        } else {
            self.current.set_text("—");
            self.confirmed.set_text("—");
            self.availability
                .set_text(if self.monitors.borrow().is_empty() {
                    ""
                } else {
                    "Choose a monitor to view its saturation."
                });
        }
        self.availability
            .set_visible(!self.availability.text().is_empty());
        self.update_controls();
    }

    fn update_controls(&self) {
        let pending = self.preview.borrow().is_some();
        let ready = !self.busy.get();
        let monitor = self.selected_monitor().filter(|monitor| monitor.available);
        let editable = ready && !pending && monitor.is_some();
        self.display
            .set_sensitive(ready && !pending && !self.monitors.borrow().is_empty());
        self.saturation.set_sensitive(editable);
        self.refresh.set_sensitive(ready);
        self.preview_button.set_visible(!pending);
        self.preview_button.set_sensitive(
            editable
                && monitor.as_ref().is_some_and(|monitor| {
                    (monitor.effective - self.saturation.value()).abs() >= 0.01
                }),
        );
        self.reset.set_visible(!pending);
        self.reset.set_sensitive(
            editable
                && monitor.as_ref().is_some_and(|monitor| {
                    (monitor.effective - 100.0).abs() >= 0.01
                        || (monitor.confirmed - 100.0).abs() >= 0.01
                }),
        );
        self.keep.set_visible(pending);
        self.keep.set_sensitive(ready);
        self.revert.set_visible(pending);
        self.revert.set_sensitive(ready);
        self.countdown.set_visible(pending);
    }

    fn track_preview(self: &Rc<Self>, preview: ActivePreview) {
        let token = preview.token;
        *self.preview.borrow_mut() = Some(preview);
        if self.tick_preview(token).is_break() {
            return;
        }
        let view = Rc::downgrade(self);
        glib::timeout_add_local(Duration::from_secs(1), move || {
            view.upgrade()
                .filter(|view| !view.closed.get())
                .map_or(glib::ControlFlow::Break, |view| view.tick_preview(token))
        });
    }

    fn tick_preview(self: &Rc<Self>, token: u32) -> glib::ControlFlow {
        let remaining = self
            .preview
            .borrow()
            .as_ref()
            .filter(|preview| preview.token == token)
            .map(|preview| preview.deadline.saturating_duration_since(Instant::now()));
        let Some(remaining) = remaining else {
            return glib::ControlFlow::Break;
        };
        if remaining.is_zero() {
            self.clear_preview();
            self.show_status("Preview expired.");
            self.request(Action::Refresh);
            return glib::ControlFlow::Break;
        }
        let seconds = remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0);
        self.countdown.set_text(&format!(
            "Reverts in {seconds} s unless you keep the change."
        ));
        glib::ControlFlow::Continue
    }

    fn clear_preview(&self) {
        self.preview.borrow_mut().take();
        self.countdown.set_visible(false);
    }

    fn show_status(&self, message: &str) {
        self.status.set_text(message);
        self.status.set_visible(!message.is_empty());
    }
}

impl Action {
    fn failure(self) -> &'static str {
        match self {
            Self::Refresh => "Could not refresh displays.",
            Self::Preview => "Could not preview saturation.",
            Self::Keep => "Could not confirm saturation.",
            Self::Revert => "Could not revert saturation.",
            Self::Reset => "Could not reset saturation.",
        }
    }
}

fn left_label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label
}

fn caption() -> gtk::Label {
    let label = left_label("");
    label.set_wrap(true);
    label.add_css_class("dim-label");
    label.set_visible(false);
    label
}

fn readout() -> gtk::Label {
    let value = left_label("—");
    value.add_css_class("monospace");
    value.add_css_class("title-2");
    value
}

fn mnemonic_label(text: &str, widget: &impl IsA<gtk::Widget>) -> gtk::Label {
    let label = gtk::Label::with_mnemonic(text);
    label.set_xalign(0.0);
    label.set_mnemonic_widget(Some(widget));
    label
}

fn percent(value: f64) -> String {
    if value.fract().abs() < 0.01 {
        format!("{value:.0}%")
    } else {
        format!("{value:.1}%")
    }
}
