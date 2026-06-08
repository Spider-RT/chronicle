#![allow(unused)]

use std::rc::Rc;

use slint::ModelRc;

use crate::timeline::{Event, Timeline, TimelineModel};
slint::include_modules!();

mod template;
mod timeline;

fn main() {
    let app = ChronicleApp::new().unwrap();
    let mut timeline = Timeline::default();
    timeline.add_event(Event {
        label: "Hello".to_string(),
        time: 2,
        short_descr: String::from("Saying hello to my friend"),
        ..Default::default()
    });
    timeline.add_event(Event {
        label: "Bye".to_string(),
        short_descr: String::from("Going Home"),
        time: 6,
        ..Default::default()
    });
    let timeline = Rc::new(TimelineModel::new(timeline));
    app.set_tab(Tab::Timeline);
    app.set_timeline_events(ModelRc::from(timeline.clone()));
    app.on_searchbar_accepted(|search| {
        println!("Got Search: {search}");
    });
    app.run().unwrap();
}
