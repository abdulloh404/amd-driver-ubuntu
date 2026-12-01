use std::rc::Rc;

use gio::{DBusCallFlags, DBusError, DBusProxy, DBusProxyFlags, prelude::*};
use glib::{SignalHandlerId, Variant};

const SERVICE: &str = "io.github.abdulloh404.AmdDriverUbuntu.DisplayColor1";
const PATH: &str = "/io/github/abdulloh404/AmdDriverUbuntu/DisplayColor1";
const CALL_TIMEOUT_MS: i32 = 10_000;

type MonitorRow = (String, String, bool, f64, f64, f64, f64, String);

#[derive(Clone, Debug)]
pub struct Monitor {
    pub id: String,
    pub label: String,
    pub available: bool,
    pub min: f64,
    pub max: f64,
    pub effective: f64,
    pub confirmed: f64,
    pub reason: String,
}

#[derive(Clone, Copy, Debug)]
pub struct Preview {
    pub token: u32,
    pub timeout_seconds: u32,
}

#[derive(Clone)]
pub struct DisplayColorClient {
    proxy: DBusProxy,
}

impl DisplayColorClient {
    pub async fn connect() -> Result<Self, glib::Error> {
        let proxy = DBusProxy::for_bus_future(
            gio::BusType::Session,
            DBusProxyFlags::DO_NOT_AUTO_START | DBusProxyFlags::DO_NOT_LOAD_PROPERTIES,
            None,
            SERVICE,
            PATH,
            SERVICE,
        )
        .await?;
        Ok(Self { proxy })
    }

    pub async fn list_monitors(&self) -> Result<Vec<Monitor>, glib::Error> {
        let reply = self.call("ListMonitors", None).await?;
        let (rows,) = reply
            .get::<(Vec<MonitorRow>,)>()
            .ok_or_else(|| invalid_reply("ListMonitors"))?;
        Ok(rows
            .into_iter()
            .map(
                |(id, label, available, min, max, effective, confirmed, reason)| Monitor {
                    id,
                    label,
                    available,
                    min,
                    max,
                    effective,
                    confirmed,
                    reason,
                },
            )
            .collect())
    }

    pub async fn preview(&self, id: &str, saturation: f64) -> Result<Preview, glib::Error> {
        if !saturation.is_finite() {
            return Err(glib::Error::new(
                DBusError::InvalidArgs,
                "Enter a finite saturation value.",
            ));
        }
        let reply = self
            .call("Preview", Some((id, saturation).to_variant()))
            .await?;
        let (token, timeout_seconds) = reply
            .get::<(u32, u32)>()
            .ok_or_else(|| invalid_reply("Preview"))?;
        Ok(Preview {
            token,
            timeout_seconds,
        })
    }

    pub async fn confirm(&self, token: u32) -> Result<(), glib::Error> {
        self.call_without_reply("Confirm", (token,).to_variant())
            .await
    }

    pub async fn cancel(&self, token: u32) -> Result<(), glib::Error> {
        self.call_without_reply("Cancel", (token,).to_variant())
            .await
    }

    pub async fn reset(&self, id: &str) -> Result<(), glib::Error> {
        self.call_without_reply("Reset", (id,).to_variant()).await
    }

    pub fn connect_changed(
        &self,
        callback: impl Fn() + 'static,
    ) -> (SignalHandlerId, SignalHandlerId) {
        let callback = Rc::new(callback);
        let state_callback = callback.clone();
        let changed = self
            .proxy
            .connect_local("g-signal::Changed", false, move |_| {
                state_callback();
                None
            });
        let owner = self
            .proxy
            .connect_notify_local(Some("g-name-owner"), move |_, _| callback());
        (changed, owner)
    }

    pub fn disconnect_changed(&self, (changed, owner): (SignalHandlerId, SignalHandlerId)) {
        self.proxy.disconnect(changed);
        self.proxy.disconnect(owner);
    }

    async fn call(&self, method: &str, input: Option<Variant>) -> Result<Variant, glib::Error> {
        if self.proxy.name_owner().is_none() {
            return Err(glib::Error::new(
                DBusError::ServiceUnknown,
                "Display Color is unavailable. Sign in to GNOME Wayland with a compatible Mutter build.",
            ));
        }
        self.proxy
            .call_future(
                method,
                input.as_ref(),
                DBusCallFlags::NO_AUTO_START,
                CALL_TIMEOUT_MS,
            )
            .await
    }

    async fn call_without_reply(&self, method: &str, input: Variant) -> Result<(), glib::Error> {
        let reply = self.call(method, Some(input)).await?;
        reply.get::<()>().ok_or_else(|| invalid_reply(method))
    }
}

fn invalid_reply(method: &str) -> glib::Error {
    glib::Error::new(
        DBusError::InvalidSignature,
        &format!("Unexpected Display Color response to {method}."),
    )
}
