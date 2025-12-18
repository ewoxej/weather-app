use crate::config;
use crate::config::PlaceInfo;
use crate::glib::clone;
use crate::gtk_get;
use anyhow::Result;
use gtk::prelude::*;
use gtk::{Application, Label, glib};
use nominatim::Place;
use std::cell::RefCell;
use std::rc::Rc;

pub struct AddCityDialog {
    window: gtk::ApplicationWindow,
    search_button: gtk::Button,
    places_list: gtk::ListBox,
    searchbar: gtk::Entry,
    config: Rc<RefCell<config::Config>>,
}

fn on_search_clicked(
    searchbar: &gtk::Entry,
    list: &gtk::ListBox,
    places_data: Rc<RefCell<Vec<Place>>>,
) {
    clear_results(list, &places_data);
    start_search_task(searchbar, list, places_data);
}

fn clear_results(list: &gtk::ListBox, places_data: &RefCell<Vec<Place>>) {
    while let Some(row) = list.first_child() {
        list.remove(&row);
    }
    places_data.borrow_mut().clear();
}
fn start_search_task(
    searchbar: &gtk::Entry,
    list: &gtk::ListBox,
    places_data: Rc<RefCell<Vec<Place>>>,
) {
    let query = searchbar.buffer().text().to_string();

    glib::spawn_future_local(clone!(
        #[weak]
        list,
        #[strong]
        places_data,
        async move {
            run_search(list, places_data, query).await;
        }
    ));
}

async fn run_search(list: gtk::ListBox, places_data: Rc<RefCell<Vec<Place>>>, query: String) {
    let loading = Label::new(Some("Loading..."));
    list.append(&loading);

    match request_places(query).await {
        Ok(results) => {
            list.remove_all();

            *places_data.borrow_mut() = results.clone();
            for result in results {
                let label = Label::new(Some(&result.display_name));
                list.append(&label);
            }
        }
        Err(e) => {
            list.remove_all();
            let error = Label::new(Some(&format!("Error: {}", e)));
            list.append(&error);
        }
    }
}

async fn request_places(query: String) -> Result<Vec<nominatim::Place>> {
    let client = nominatim::Client::new(nominatim::IdentificationMethod::from_user_agent(
        "WeatherAppTest",
    ));
    client.search(query).await.map_err(Into::into)
}

impl AddCityDialog {
    pub fn new(builder: &gtk::Builder, config: Rc<RefCell<config::Config>>) -> Self {
        Self {
            window: gtk_get!(builder, window: gtk::ApplicationWindow),
            search_button: gtk_get!(builder, search_button: gtk::Button),
            places_list: gtk_get!(builder, places_list: gtk::ListBox),
            searchbar: gtk_get!(builder, searchbar: gtk::Entry),
            config,
        }
    }
    pub fn init(&mut self, app: &Application) {
        let places_data: Rc<RefCell<Vec<nominatim::Place>>> = Rc::new(RefCell::new(Vec::new()));
        let config = self.config.clone();
        self.setup_callbacks(&places_data);
        self.places_list.connect_row_selected(clone!(
            #[strong]
            places_data,
            move |_, row| {
                if let Some(row) = row {
                    let index = row.index() as usize;
                    let places = places_data.borrow();

                    if let Some(place) = places.get(index) {
                        let info = PlaceInfo {
                            cityname: place.display_name.clone(),
                            lat: place.lat.clone(),
                            lon: place.lon.clone(),
                        };
                        config.borrow_mut().places.push(info);
                        config.borrow_mut().save().unwrap();
                    }
                }
            }
        ));
        self.window.set_application(Some(app));
        self.window.present();
    }

    pub fn setup_callbacks(&self, places_data: &Rc<RefCell<Vec<Place>>>) {
        self.search_button.connect_clicked(clone!(
            #[weak(rename_to = searchbar)]
            self.searchbar,
            #[weak(rename_to = list)]
            self.places_list,
            #[strong(rename_to=places)]
            places_data,
            move |_| {
                on_search_clicked(&searchbar, &list, places.clone());
            }
        ));
    }
}
