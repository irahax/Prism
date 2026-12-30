//! The window: artwork stage, queue / lyrics side panel and transport bar.

use crate::{config::Config, engine::Engine, library, library::Track, lrc, lyrics, mpris, stage};
use gst::prelude::*;
use gtk::{gdk, gio, glib, glib::clone, prelude::*};
use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Duration};

#[derive(Default)]
struct State {
    config: Config,
    tracks: Vec<Track>,
    current: Option<usize>,
    playing: bool,
    history: Vec<usize>,
    lyrics: Option<lyrics::Lyrics>,
    line: Option<usize>,
    embedded: Option<String>,
    /// Bumped on every track / library change so late worker results are dropped.
    request: u64,
    scan: u64,
    errors: usize,
}

struct Ui {
    window: gtk::ApplicationWindow,
    background: gtk::DrawingArea,
    art: gtk::DrawingArea,
    model: gtk::StringList,
    selection: gtk::SingleSelection,
    filter: gtk::CustomFilter,
    filtered: gtk::FilterListModel,
    list: gtk::ListView,
    lyrics_box: gtk::Box,
    lyrics_scroll: gtk::ScrolledWindow,
    lyrics_status: gtk::Label,
    query: gtk::Entry,
    title: gtk::Label,
    artist: gtk::Label,
    play: gtk::Button,
    seek: gtk::Scale,
    elapsed: gtk::Label,
    total: gtk::Label,
    accent: gtk::CssProvider,
    status: gtk::Label,
}

struct App {
    ui: Ui,
    engine: Engine,
    state: RefCell<State>,
    scene: Rc<RefCell<stage::Scene>>,
    needle: Rc<RefCell<String>>,
    mpris: RefCell<Option<mpris::Mpris>>,
    bus_watch: RefCell<Option<gst::bus::BusWatchGuard>>,
}

fn clock(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

fn label(class: &str) -> gtk::Label {
    let l = gtk::Label::new(None);
    l.add_css_class(class);
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    l.set_xalign(0.0);
    l
}

fn icon_button(icon: &str, tip: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icon);
    b.set_tooltip_text(Some(tip));
    b.set_valign(gtk::Align::Center);
    b
}

fn set_accent(provider: &gtk::CssProvider, (r, g, b): (f64, f64, f64)) {
    let c = |v: f64| (v * 255.0) as u8;
    provider.load_from_data(&format!("@define-color accent rgb({},{},{});\n{}", c(r), c(g), c(b), include_str!("style.css")));
}

impl App {
    fn play_index(self: &Rc<Self>, index: usize, remember: bool) {
        let (track, request) = {
            let mut s = self.state.borrow_mut();
            let Some(track) = s.tracks.get(index).cloned() else { return };
            if remember {
                if let Some(c) = s.current {
                    s.history.push(c);
                }
            }
            s.current = Some(index);
            s.playing = true;
            s.request += 1;
            (track, s.request)
        };
        self.engine.load(&track.path);
        self.engine.play();
        self.ui.title.set_text(&track.name);
        self.ui.artist.set_text(&track.artist);
        self.ui.seek.set_value(0.0);
        self.ui.query.set_text(format!("{} {}", track.artist, track.name).trim());
        self.ui.window.set_title(Some(&format!("{} — Prism Player", track.name)));

        let (cover, embedded) = library::extras(&track.path);
        let cover = cover.and_then(|d| stage::load_cover(&d));
        {
            let mut scene = self.scene.borrow_mut();
            scene.color = cover.as_ref().map_or(stage::Scene::default().color, stage::accent);
            scene.cover = cover;
            set_accent(&self.ui.accent, scene.color);
        }
        self.state.borrow_mut().embedded = embedded;
        self.select_current();
        self.load_lyrics(request, None);
        self.refresh();
    }

    fn select_current(&self) {
        let Some(current) = self.state.borrow().current else { return };
        for pos in 0..self.ui.filtered.n_items() {
            let item = self.ui.filtered.item(pos).and_downcast::<gtk::StringObject>();
            if item.is_some_and(|o| o.string().parse() == Ok(current)) {
                self.ui.selection.set_selected(pos);
                self.ui.list.activate_action("list.scroll-to-item", Some(&pos.to_variant())).ok();
                return;
            }
        }
    }

    fn load_lyrics(self: &Rc<Self>, request: u64, manual: Option<String>) {
        let req = {
            let mut s = self.state.borrow_mut();
            let Some(t) = s.current.and_then(|i| s.tracks.get(i)).cloned() else { return };
            s.lyrics = None;
            s.line = None;
            lyrics::Request { path: t.path, title: t.title, artist: t.artist, duration: t.duration, embedded: s.embedded.clone(), manual }
        };
        self.show_lyrics(Some("در حال جستجوی متن آهنگ…"));
        let app = self.clone();
        glib::spawn_future_local(async move {
            let result = gio::spawn_blocking(move || lyrics::fetch(&req)).await;
            if app.state.borrow().request != request {
                return;
            }
            match result {
                Ok(Ok(Some(l))) => {
                    app.state.borrow_mut().lyrics = Some(l);
                    app.show_lyrics(None);
                }
                Ok(Ok(None)) => app.show_lyrics(Some("متنی پیدا نشد. اسم آهنگ را بالا اصلاح کن و Enter بزن.")),
                Ok(Err(e)) => {
                    eprintln!("lyrics: {e}");
                    app.show_lyrics(Some("اتصال به LRCLIB ناموفق بود. برای تلاش دوباره Enter بزن."));
                }
                Err(_) => app.show_lyrics(Some("خطا در خواندن متن آهنگ")),
            }
        });
    }

    fn show_lyrics(&self, message: Option<&str>) {
        while let Some(child) = self.ui.lyrics_box.first_child() {
            self.ui.lyrics_box.remove(&child);
        }
        self.ui.lyrics_scroll.vadjustment().set_value(0.0);
        let s = self.state.borrow();
        let Some(l) = &s.lyrics else {
            self.ui.lyrics_status.set_text(message.unwrap_or(""));
            return;
        };
        let kind = if l.synced { "همگام" } else { "بدون زمان‌بندی" };
        let offset = self.offset(&s);
        let shift = if offset == 0 { String::new() } else { format!(" · {:+.1}s", offset as f64 / 1000.0) };
        self.ui.lyrics_status.set_text(&format!("{} · {kind}{shift}", l.source));
        for line in &l.lines {
            let w = gtk::Label::new(Some(if line.text.is_empty() { "♪" } else { &line.text }));
            w.set_wrap(true);
            w.set_justify(gtk::Justification::Center);
            w.add_css_class("lyric");
            if !l.synced {
                w.add_css_class("plain");
            }
            self.ui.lyrics_box.append(&w);
        }
    }

    fn offset(&self, s: &State) -> i64 {
        s.current
            .and_then(|i| s.tracks.get(i))
            .and_then(|t| s.config.offsets.get(t.path.to_string_lossy().as_ref()))
            .copied()
            .unwrap_or(0)
    }

    /// Positive values show lines earlier.
    fn shift_lyrics(&self, delta: i64) {
        {
            let mut s = self.state.borrow_mut();
            let Some(key) = s.current.and_then(|i| s.tracks.get(i)).map(|t| t.path.to_string_lossy().into_owned()) else { return };
            *s.config.offsets.entry(key).or_insert(0) += delta;
            s.line = None;
            s.config.save();
        }
        if self.state.borrow().lyrics.is_some() {
            self.show_lyrics(None);
        }
    }

    fn follow_lyrics(&self, pos: f64) {
        let (index, previous) = {
            let s = self.state.borrow();
            let Some(l) = s.lyrics.as_ref().filter(|l| l.synced) else { return };
            (lrc::current(&l.lines, (pos * 1000.0) as i64 + self.offset(&s)), s.line)
        };
        let nth = |i: usize| {
            let mut c = self.ui.lyrics_box.first_child();
            for _ in 0..i {
                c = c.and_then(|w| w.next_sibling());
            }
            c
        };
        if index != previous {
            if let Some(w) = previous.and_then(nth) {
                w.remove_css_class("active");
            }
            if let Some(w) = index.and_then(nth) {
                w.add_css_class("active");
            }
            self.state.borrow_mut().line = index;
        }
        // Glide towards the active line (also covers the first layout pass).
        if let Some(b) = index.and_then(nth).and_then(|w| w.compute_bounds(&self.ui.lyrics_box)) {
            let adj = self.ui.lyrics_scroll.vadjustment();
            let target = (f64::from(b.y() + b.height() / 2.0) + f64::from(self.ui.lyrics_box.margin_top()) - adj.page_size() / 2.0)
                .clamp(0.0, (adj.upper() - adj.page_size()).max(0.0));
            adj.set_value(adj.value() + (target - adj.value()) * 0.2);
        }
    }

    fn toggle(self: &Rc<Self>) {
        let (current, playing, empty) = {
            let s = self.state.borrow();
            (s.current, s.playing, s.tracks.is_empty())
        };
        if current.is_none() {
            if !empty {
                self.play_index(0, false);
            }
            return;
        }
        if playing {
            self.engine.pause();
        } else {
            self.engine.play();
        }
        self.state.borrow_mut().playing = !playing;
        self.refresh();
    }

    fn next(self: &Rc<Self>, finished: bool) {
        let target = {
            let s = self.state.borrow();
            let n = s.tracks.len();
            match s.current {
                _ if n == 0 => None,
                Some(c) if finished && s.config.repeat == 2 => Some(c),
                Some(c) if s.config.shuffle && n > 1 => {
                    Some((c + 1 + glib::random_int_range(0, n as i32 - 1) as usize) % n)
                }
                Some(c) if c + 1 < n => Some(c + 1),
                Some(_) if s.config.repeat == 1 || !finished => Some(0),
                Some(_) => None,
                None => Some(0),
            }
        };
        match target {
            Some(i) => self.play_index(i, true),
            None => {
                self.engine.stop();
                self.state.borrow_mut().playing = false;
                self.refresh();
            }
        }
    }

    fn previous(self: &Rc<Self>) {
        if self.engine.position().is_some_and(|p| p > 3.0) {
            self.engine.seek(0.0);
            return;
        }
        let target = {
            let mut s = self.state.borrow_mut();
            let back = s.history.pop();
            back.or_else(|| s.current.map(|c| c.checked_sub(1).unwrap_or(s.tracks.len().saturating_sub(1))))
        };
        if let Some(i) = target {
            self.play_index(i, false);
        }
    }

    fn refresh(&self) {
        let s = self.state.borrow();
        self.ui.play.set_icon_name(if s.playing { "media-playback-pause-symbolic" } else { "media-playback-start-symbolic" });
        if let Some(m) = self.mpris.borrow().as_ref() {
            let t = s.current.and_then(|i| s.tracks.get(i)).cloned().unwrap_or_default();
            m.update(mpris::State { playing: s.playing, title: t.name, artist: t.artist, album: t.album, duration: t.duration });
        }
        self.redraw();
    }

    fn redraw(&self) {
        self.ui.background.queue_draw();
        self.ui.art.queue_draw();
    }

    fn open(self: &Rc<Self>, roots: Vec<PathBuf>, autoplay: bool) {
        let scan = {
            let mut s = self.state.borrow_mut();
            s.scan += 1;
            s.scan
        };
        self.ui.status.set_text("در حال خواندن آهنگ‌ها…");
        let app = self.clone();
        glib::spawn_future_local(async move {
            let Ok(tracks) = gio::spawn_blocking(move || library::scan(&roots)).await else { return };
            if app.state.borrow().scan != scan {
                return;
            }
            app.engine.stop();
            let ids: Vec<String> = (0..tracks.len()).map(|i| i.to_string()).collect();
            let count = tracks.len();
            {
                let mut s = app.state.borrow_mut();
                s.tracks = tracks;
                s.current = None;
                s.playing = false;
                s.history.clear();
                s.lyrics = None;
                s.errors = 0;
                s.request += 1;
            }
            app.show_lyrics(None);
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            app.ui.model.splice(0, app.ui.model.n_items(), &ids);
            app.ui.status.set_text(&if count == 0 { "آهنگی پیدا نشد".to_string() } else { format!("{count} آهنگ") });
            if autoplay && count > 0 {
                app.play_index(0, false);
            } else {
                app.refresh();
            }
        });
    }

    fn choose_folder(self: &Rc<Self>) {
        let dialog = gtk::FileChooserNative::new(Some("پوشه‌ی موسیقی"), Some(&self.ui.window), gtk::FileChooserAction::SelectFolder, Some("باز کردن"), Some("لغو"));
        let app = self.clone();
        // The closure keeps the native dialog alive until it answers.
        let keep = RefCell::new(Some(dialog.clone()));
        dialog.connect_response(move |d, response| {
            if response == gtk::ResponseType::Accept {
                if let Some(path) = d.file().and_then(|f| f.path()) {
                    {
                        let mut s = app.state.borrow_mut();
                        s.config.folders = vec![path.clone()];
                        s.config.save();
                    }
                    app.open(vec![path], false);
                }
            }
            keep.borrow_mut().take();
        });
        dialog.show();
    }

    fn on_message(self: &Rc<Self>, msg: &gst::Message) {
        match msg.view() {
            gst::MessageView::Eos(_) => self.next(true),
            gst::MessageView::Error(e) => {
                eprintln!("playback: {}", e.error());
                let give_up = {
                    let mut s = self.state.borrow_mut();
                    s.errors += 1;
                    s.errors >= 5.min(s.tracks.len())
                };
                if give_up {
                    self.engine.stop();
                    self.state.borrow_mut().playing = false;
                    self.ui.status.set_text("پخش نشد؛ پلاگین‌های GStreamer را نصب کن");
                    self.refresh();
                } else {
                    self.next(false);
                }
            }
            gst::MessageView::Element(e) => {
                if let Some(levels) = e.structure().filter(|s| s.name() == "spectrum").and_then(crate::engine::levels) {
                    let mut scene = self.scene.borrow_mut();
                    for (old, new) in scene.levels.iter_mut().zip(levels) {
                        // Fast attack, slow release.
                        *old = if new > *old { new } else { *old * 0.82 + new * 0.18 };
                    }
                }
            }
            _ => {}
        }
    }

    fn tick(&self) {
        if !self.state.borrow().playing {
            return;
        }
        if let Some(pos) = self.engine.position() {
            let dur = self.engine.duration().unwrap_or(0.0);
            if dur > 0.0 {
                self.ui.seek.set_range(0.0, dur);
                self.ui.seek.set_value(pos);
                self.ui.total.set_text(&clock(dur));
            }
            self.ui.elapsed.set_text(&clock(pos));
            self.follow_lyrics(pos);
            if pos > 1.0 {
                self.state.borrow_mut().errors = 0;
            }
        }
        {
            let mut scene = self.scene.borrow_mut();
            scene.angle += 0.025;
            scene.phase += 0.045;
        }
        // Nothing to animate while minimised or covered by another workspace.
        if self.ui.art.is_mapped() {
            self.ui.art.queue_draw();
        }
    }
}

pub fn build(application: &gtk::Application, initial: Vec<PathBuf>) -> Rc<dyn Fn(Vec<PathBuf>)> {
    let config = Config::load();
    let engine = match Engine::new() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    engine.set_volume(config.volume);

    let accent = gtk::CssProvider::new();
    set_accent(&accent, stage::Scene::default().color);
    gtk::style_context_add_provider_for_display(&gdk::Display::default().expect("no display"), &accent, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    if let Some(settings) = gtk::Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(true);
    }

    let scene = Rc::new(RefCell::new(stage::Scene { style: config.style % stage::STYLES.len(), ..Default::default() }));
    let window = gtk::ApplicationWindow::builder().application(application).title("Prism Player").default_width(1040).default_height(680).build();

    let background = gtk::DrawingArea::new();
    background.set_draw_func(clone!(#[strong] scene, move |_, cr, w, h| stage::draw(cr, w.into(), h.into(), &scene.borrow())));
    let art = gtk::DrawingArea::builder().hexpand(true).vexpand(true).width_request(320).build();
    art.set_draw_func(clone!(#[strong] scene, move |_, cr, w, h| stage::draw_art(cr, w.into(), h.into(), &scene.borrow())));

    // Header
    let open = icon_button("folder-open-symbolic", "باز کردن پوشه (Ctrl+O)");
    let status = label("dim");
    status.set_hexpand(true);
    let styles = gtk::DropDown::from_strings(&stage::STYLES);
    styles.set_selected(scene.borrow().style as u32);
    styles.set_tooltip_text(Some("مدل نمایش (V)"));
    let header = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    header.append(&open);
    header.append(&status);
    header.append(&styles);

    // Queue
    let model = gtk::StringList::new(&[]);
    let needle = Rc::new(RefCell::new(String::new()));
    let filter = gtk::CustomFilter::new(|_| true);
    let filtered = gtk::FilterListModel::new(Some(model.clone()), Some(filter.clone()));
    let selection = gtk::SingleSelection::new(Some(filtered.clone()));
    selection.set_autoselect(false);
    selection.set_can_unselect(true);
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        let row = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let name = label("name");
        let by = label("dim");
        row.append(&name);
        row.append(&by);
        item.set_child(Some(&row));
    });
    let list = gtk::ListView::new(Some(selection.clone()), Some(factory.clone()));
    list.set_single_click_activate(true);
    let search = gtk::SearchEntry::builder().placeholder_text("جستجو در آهنگ‌ها").build();
    let queue = gtk::Box::new(gtk::Orientation::Vertical, 8);
    queue.append(&search);
    queue.append(&gtk::ScrolledWindow::builder().vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).child(&list).build());

    // Lyrics
    let query = gtk::Entry::builder().placeholder_text("خواننده و اسم آهنگ، بعد Enter").hexpand(true).build();
    let earlier = icon_button("go-up-symbolic", "متن زودتر ([)");
    let later = icon_button("go-down-symbolic", "متن دیرتر (])");
    let tools = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    tools.append(&query);
    tools.append(&earlier);
    tools.append(&later);
    let lyrics_status = label("dim");
    lyrics_status.set_wrap(true);
    lyrics_status.set_ellipsize(gtk::pango::EllipsizeMode::None);
    let lyrics_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    lyrics_box.set_margin_top(120);
    lyrics_box.set_margin_bottom(200);
    let lyrics_scroll = gtk::ScrolledWindow::builder().vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).child(&lyrics_box).build();
    let lyrics_page = gtk::Box::new(gtk::Orientation::Vertical, 8);
    lyrics_page.append(&tools);
    lyrics_page.append(&lyrics_status);
    lyrics_page.append(&lyrics_scroll);

    let pages = gtk::Stack::new();
    pages.set_transition_type(gtk::StackTransitionType::Crossfade);
    pages.add_titled(&lyrics_page, Some("lyrics"), "متن آهنگ");
    pages.add_titled(&queue, Some("queue"), "فهرست");
    let switcher = gtk::StackSwitcher::builder().stack(&pages).halign(gtk::Align::Center).build();
    let side = gtk::Box::new(gtk::Orientation::Vertical, 8);
    side.add_css_class("panel");
    side.set_width_request(380);
    for w in [switcher.upcast_ref::<gtk::Widget>(), pages.upcast_ref()] {
        w.set_margin_start(10);
        w.set_margin_end(10);
    }
    switcher.set_margin_top(10);
    pages.set_margin_bottom(10);
    side.append(&switcher);
    side.append(&pages);

    let center = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    center.set_vexpand(true);
    center.append(&art);
    center.append(&side);

    // Transport bar
    let title = label("title");
    let artist = label("dim");
    let names = gtk::Box::new(gtk::Orientation::Vertical, 0);
    names.set_width_request(190);
    names.set_valign(gtk::Align::Center);
    title.set_max_width_chars(22);
    artist.set_max_width_chars(28);
    names.append(&title);
    names.append(&artist);
    let shuffle = gtk::ToggleButton::builder().icon_name("media-playlist-shuffle-symbolic").tooltip_text("درهم").active(config.shuffle).valign(gtk::Align::Center).build();
    let previous = icon_button("media-skip-backward-symbolic", "قبلی (Ctrl+←)");
    let play = icon_button("media-playback-start-symbolic", "پخش / توقف (Space)");
    play.add_css_class("play");
    let next = icon_button("media-skip-forward-symbolic", "بعدی (Ctrl+→)");
    let repeat = icon_button("media-playlist-consecutive-symbolic", "");
    let show_repeat = |b: &gtk::Button, mode: u8| {
        let (icon, tip) = match mode {
            1 => ("media-playlist-repeat-symbolic", "تکرار همه"),
            2 => ("media-playlist-repeat-song-symbolic", "تکرار یک آهنگ"),
            _ => ("media-playlist-consecutive-symbolic", "بدون تکرار"),
        };
        b.set_icon_name(icon);
        b.set_tooltip_text(Some(tip));
    };
    show_repeat(&repeat, config.repeat);
    let elapsed = gtk::Label::new(Some("0:00"));
    let total = gtk::Label::new(Some("0:00"));
    let seek = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 1.0, 1.0);
    seek.set_hexpand(true);
    let volume = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 1.0, 0.02);
    volume.set_value(config.volume);
    volume.set_width_request(90);
    volume.set_tooltip_text(Some("صدا"));
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    bar.add_css_class("bar");
    for w in [names.upcast_ref::<gtk::Widget>(), shuffle.upcast_ref(), previous.upcast_ref(), play.upcast_ref(), next.upcast_ref(), repeat.upcast_ref(), elapsed.upcast_ref(), seek.upcast_ref(), total.upcast_ref(), volume.upcast_ref()] {
        bar.append(w);
    }

    let root = gtk::Box::new(gtk::Orientation::Vertical, 12);
    root.set_margin_top(12);
    root.set_margin_bottom(12);
    root.set_margin_start(12);
    root.set_margin_end(12);
    root.append(&header);
    root.append(&center);
    root.append(&bar);
    // Controls are laid out left to right even on RTL locales.
    root.set_direction(gtk::TextDirection::Ltr);
    bar.set_direction(gtk::TextDirection::Ltr);
    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&background));
    overlay.add_overlay(&root);
    overlay.set_measure_overlay(&root, true);
    window.set_child(Some(&overlay));

    let app = Rc::new(App {
        ui: Ui {
            window: window.clone(), background, art, model, selection, filter, filtered, list: list.clone(), lyrics_box, lyrics_scroll,
            lyrics_status, query: query.clone(), title, artist, play: play.clone(), seek: seek.clone(), elapsed, total, accent, status,
        },
        engine,
        state: RefCell::new(State { config, ..Default::default() }),
        scene,
        needle,
        mpris: RefCell::new(None),
        bus_watch: RefCell::new(None),
    });

    factory.connect_bind(clone!(#[weak] app, move |_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        let Some(index) = item.item().and_downcast::<gtk::StringObject>().and_then(|o| o.string().parse::<usize>().ok()) else { return };
        let Some(row) = item.child() else { return };
        let s = app.state.borrow();
        let Some(t) = s.tracks.get(index) else { return };
        let name = row.first_child().and_downcast::<gtk::Label>().unwrap();
        name.set_text(&t.name);
        let by = name.next_sibling().and_downcast::<gtk::Label>().unwrap();
        by.set_text(&[t.artist.as_str(), &clock(t.duration)].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · "));
    }));

    let weak = Rc::downgrade(&app);
    let needle = app.needle.clone();
    app.ui.filter.set_filter_func(move |o| {
        let needle = needle.borrow();
        if needle.is_empty() {
            return true;
        }
        let Some(app) = weak.upgrade() else { return true };
        let s = app.state.borrow();
        o.downcast_ref::<gtk::StringObject>()
            .and_then(|o| o.string().parse::<usize>().ok())
            .and_then(|i| s.tracks.get(i))
            .is_some_and(|t| format!("{} {} {}", t.title, t.artist, t.album).to_lowercase().contains(needle.as_str()))
    });
    search.connect_search_changed(clone!(#[weak] app, move |e| {
        *app.needle.borrow_mut() = e.text().to_lowercase();
        app.ui.filter.changed(gtk::FilterChange::Different);
    }));
    list.connect_activate(clone!(#[weak] app, move |_, pos| {
        let index = app.ui.filtered.item(pos).and_downcast::<gtk::StringObject>().and_then(|o| o.string().parse().ok());
        if let Some(i) = index {
            app.play_index(i, true);
        }
    }));

    open.connect_clicked(clone!(#[weak] app, move |_| app.choose_folder()));
    play.connect_clicked(clone!(#[weak] app, move |_| app.toggle()));
    next.connect_clicked(clone!(#[weak] app, move |_| app.next(false)));
    previous.connect_clicked(clone!(#[weak] app, move |_| app.previous()));
    earlier.connect_clicked(clone!(#[weak] app, move |_| app.shift_lyrics(500)));
    later.connect_clicked(clone!(#[weak] app, move |_| app.shift_lyrics(-500)));
    query.connect_activate(clone!(#[weak] app, move |e| {
        let text = e.text().trim().to_string();
        if !text.is_empty() {
            let request = {
                let mut s = app.state.borrow_mut();
                s.request += 1;
                s.request
            };
            app.load_lyrics(request, Some(text));
        }
    }));
    shuffle.connect_toggled(clone!(#[weak] app, move |b| {
        let mut s = app.state.borrow_mut();
        s.config.shuffle = b.is_active();
        s.config.save();
    }));
    repeat.connect_clicked(clone!(#[weak] app, move |b| {
        let mut s = app.state.borrow_mut();
        s.config.repeat = (s.config.repeat + 1) % 3;
        show_repeat(b, s.config.repeat);
        s.config.save();
    }));
    styles.connect_selected_notify(clone!(#[weak] app, move |d| {
        let style = d.selected() as usize % stage::STYLES.len();
        app.scene.borrow_mut().style = style;
        let mut s = app.state.borrow_mut();
        s.config.style = style;
        s.config.save();
        app.ui.art.queue_draw();
    }));
    volume.connect_value_changed(clone!(#[weak] app, move |v| {
        app.engine.set_volume(v.value());
        app.state.borrow_mut().config.volume = v.value();
    }));
    seek.connect_change_value(clone!(#[weak] app, #[upgrade_or] glib::Propagation::Proceed, move |_, _, value| {
        app.engine.seek(value);
        app.ui.elapsed.set_text(&clock(value));
        glib::Propagation::Proceed
    }));

    // Keyboard shortcuts (ignored while typing).
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(clone!(#[weak] app, #[weak] styles, #[upgrade_or] glib::Propagation::Proceed, move |_, key, _, mods| {
        let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
        let typing = gtk::prelude::RootExt::focus(&app.ui.window).is_some_and(|w| w.is::<gtk::Text>());
        match key {
            gdk::Key::o if ctrl => app.choose_folder(),
            gdk::Key::Right if ctrl && !typing => app.next(false),
            gdk::Key::Left if ctrl && !typing => app.previous(),
            gdk::Key::space if !typing => app.toggle(),
            gdk::Key::Right if !typing => app.engine.seek(app.engine.position().unwrap_or(0.0) + 5.0),
            gdk::Key::Left if !typing => app.engine.seek(app.engine.position().unwrap_or(0.0) - 5.0),
            gdk::Key::v if !typing => styles.set_selected((styles.selected() + 1) % stage::STYLES.len() as u32),
            gdk::Key::bracketleft if !typing => app.shift_lyrics(500),
            gdk::Key::bracketright if !typing => app.shift_lyrics(-500),
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    }));
    window.add_controller(keys);

    let weak = Rc::downgrade(&app);
    *app.mpris.borrow_mut() = mpris::Mpris::new(move |method| {
        let Some(app) = weak.upgrade() else { return };
        let playing = app.state.borrow().playing;
        match method {
            "PlayPause" => app.toggle(),
            "Play" if !playing => app.toggle(),
            "Pause" | "Stop" if playing => app.toggle(),
            "Next" => app.next(false),
            "Previous" => app.previous(),
            "Raise" => app.ui.window.present(),
            "Quit" => app.ui.window.close(),
            _ => {}
        }
    });

    let weak = Rc::downgrade(&app);
    let guard = app.engine.playbin.bus().expect("playbin bus").add_watch_local(move |_, msg| {
        if let Some(app) = weak.upgrade() {
            app.on_message(msg);
        }
        glib::ControlFlow::Continue
    });
    *app.bus_watch.borrow_mut() = guard.ok();

    let weak = Rc::downgrade(&app);
    glib::timeout_add_local(Duration::from_millis(33), move || match weak.upgrade() {
        Some(app) => {
            app.tick();
            glib::ControlFlow::Continue
        }
        None => glib::ControlFlow::Break,
    });

    // This handler owns the App for the lifetime of the window.
    let owner = RefCell::new(Some(app.clone()));
    window.connect_close_request(move |_| {
        if let Some(app) = owner.borrow_mut().take() {
            app.engine.stop();
            app.state.borrow().config.save();
        }
        glib::Propagation::Proceed
    });

    window.present();
    if initial.is_empty() {
        let mut folders = app.state.borrow().config.folders.clone();
        if folders.is_empty() {
            folders.extend(glib::user_special_dir(glib::UserDirectory::Music));
        }
        app.open(folders, false);
    } else {
        app.open(initial, true);
    }

    let weak = Rc::downgrade(&app);
    Rc::new(move |paths| {
        if let Some(app) = weak.upgrade() {
            app.ui.window.present();
            if !paths.is_empty() {
                app.open(paths, true);
            }
        }
    })
}
