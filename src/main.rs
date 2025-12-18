mod add_city_dialog;
mod config;
mod utils;

use add_city_dialog::AddCityDialog;
use config::Config;
use gtk::prelude::*;
use gtk::{Application, glib};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

const APP_ID: &str = "site.ewoxej.WeatherApp";

#[tokio::main]
async fn main() -> glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &Application) {
    let builder = gtk::Builder::from_file("ui/add_city_dialog.xml");
    let config = Rc::new(RefCell::new(
        Config::load(Path::new("/home/ilya/weatherconf.toml")).unwrap(),
    ));
    let mut dialog = AddCityDialog::new(&builder, config.clone());
    dialog.init(&app);
    //TODO: if no places - show AddCityDialog, else MainWindow
    //replace async with messages
    //In AddCityDialog - 'Add' button adds city to the config, and proceed to mainwindow. Add is active only when some city is selected from the list
}
