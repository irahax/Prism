mod config;
mod engine;
mod library;
mod lrc;
mod lyrics;
mod mpris;
mod stage;
mod title;
mod ui;

use gtk::{gio, glib, prelude::*};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

type Opener = Rc<dyn Fn(Vec<PathBuf>)>;

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("ir.prism.Player")
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    let opener: Rc<RefCell<Option<Opener>>> = Rc::default();
    let launch = move |app: &gtk::Application, paths: Vec<PathBuf>| {
        let existing = opener.borrow().clone();
        match existing {
            Some(open) if !app.windows().is_empty() => open(paths),
            _ => {
                let new = ui::build(app, paths);
                *opener.borrow_mut() = Some(new);
            }
        }
    };
    let on_open = launch.clone();
    app.connect_activate(move |a| launch(a, Vec::new()));
    app.connect_open(move |a, files, _| on_open(a, files.iter().filter_map(|f| f.path()).collect()));
    app.run()
}
