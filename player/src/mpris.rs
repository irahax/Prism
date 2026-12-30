//! MPRIS over D-Bus: media keys, headset buttons and desktop widgets.

use gtk::{gio, glib, glib::variant::ToVariant};
use std::{collections::HashMap, rc::Rc};

const XML: &str = r#"<node>
<interface name="org.mpris.MediaPlayer2">
 <method name="Raise"/><method name="Quit"/>
 <property name="CanQuit" type="b" access="read"/>
 <property name="CanRaise" type="b" access="read"/>
 <property name="HasTrackList" type="b" access="read"/>
 <property name="Identity" type="s" access="read"/>
 <property name="SupportedUriSchemes" type="as" access="read"/>
 <property name="SupportedMimeTypes" type="as" access="read"/>
</interface>
<interface name="org.mpris.MediaPlayer2.Player">
 <method name="Next"/><method name="Previous"/><method name="Pause"/>
 <method name="PlayPause"/><method name="Stop"/><method name="Play"/>
 <property name="PlaybackStatus" type="s" access="read"/>
 <property name="Metadata" type="a{sv}" access="read"/>
 <property name="CanGoNext" type="b" access="read"/>
 <property name="CanGoPrevious" type="b" access="read"/>
 <property name="CanPlay" type="b" access="read"/>
 <property name="CanPause" type="b" access="read"/>
 <property name="CanSeek" type="b" access="read"/>
 <property name="CanControl" type="b" access="read"/>
</interface></node>"#;

const PATH: &str = "/org/mpris/MediaPlayer2";

#[derive(Clone, Default)]
pub struct State {
    pub playing: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: f64,
}

impl State {
    fn status(&self) -> &'static str {
        match (self.title.is_empty(), self.playing) {
            (true, _) => "Stopped",
            (_, true) => "Playing",
            _ => "Paused",
        }
    }

    fn metadata(&self) -> glib::Variant {
        let mut m: HashMap<&str, glib::Variant> = HashMap::new();
        let id = glib::variant::ObjectPath::try_from("/ir/prism/track/current".to_string()).unwrap();
        m.insert("mpris:trackid", id.to_variant());
        m.insert("xesam:title", self.title.to_variant());
        m.insert("xesam:artist", vec![self.artist.clone()].to_variant());
        m.insert("xesam:album", self.album.to_variant());
        m.insert("mpris:length", ((self.duration * 1e6) as i64).to_variant());
        m.to_variant()
    }
}

pub struct Mpris {
    connection: gio::DBusConnection,
    state: Rc<std::cell::RefCell<State>>,
}

impl Mpris {
    /// `command` receives the MPRIS method name.
    pub fn new(command: impl Fn(&str) + 'static) -> Option<Self> {
        let connection = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()?;
        let node = gio::DBusNodeInfo::for_xml(XML).ok()?;
        let state = Rc::new(std::cell::RefCell::new(State::default()));
        let command = Rc::new(command);
        for name in ["org.mpris.MediaPlayer2", "org.mpris.MediaPlayer2.Player"] {
            let info = node.lookup_interface(name)?;
            let state = state.clone();
            let command = command.clone();
            connection
                .register_object(PATH, &info)
                .method_call(move |_, _, _, _, method, _, invocation| {
                    command(method);
                    invocation.return_value(None);
                })
                .property(move |_, _, _, _, prop| {
                    let s = state.borrow();
                    match prop {
                        "Identity" => "Prism Player".to_variant(),
                        "PlaybackStatus" => s.status().to_variant(),
                        "Metadata" => s.metadata(),
                        "SupportedUriSchemes" | "SupportedMimeTypes" => Vec::<String>::new().to_variant(),
                        "HasTrackList" | "CanSeek" => false.to_variant(),
                        _ => true.to_variant(),
                    }
                })
                .build()
                .ok()?;
        }
        gio::bus_own_name_on_connection(
            &connection,
            "org.mpris.MediaPlayer2.prismplayer",
            gio::BusNameOwnerFlags::NONE,
            |_, _| {},
            |_, _| {},
        );
        Some(Self { connection, state })
    }

    pub fn update(&self, new: State) {
        let mut changed: HashMap<&str, glib::Variant> = HashMap::new();
        changed.insert("PlaybackStatus", new.status().to_variant());
        changed.insert("Metadata", new.metadata());
        *self.state.borrow_mut() = new;
        let args = ("org.mpris.MediaPlayer2.Player", changed, Vec::<String>::new()).to_variant();
        let _ = self.connection.emit_signal(None, PATH, "org.freedesktop.DBus.Properties", "PropertiesChanged", Some(&args));
    }
}
