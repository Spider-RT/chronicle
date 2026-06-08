use slint::ModelNotify;

use crate::EventUI;


#[derive(Debug, Default, PartialEq, Eq, Clone)]
pub struct Event {
    pub label: String,
    pub short_descr: String,
    pub time: isize,
    pub next_event: Option<Box<Event>>,
}

impl Event {
    pub fn as_event_ui(&self) -> EventUI {
        EventUI {
            label: self.label.clone().into(),
            short_descr: self.short_descr.clone().into(),
            short_descr_line_count: self.short_descr.chars().filter(|c| *c == '\n').count() as i32,
            time: self.time as i32,
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Timeline {
    start: usize,
    end: usize,
    event_count: usize,
    root: Option<Event>,
}

impl Timeline {
    pub fn get_event(&self, idx: usize) -> Option<&Event> {
        let mut event = self.root.as_ref()?;
        for _ in 0..idx {
            event = event.next_event.as_ref()?;
        }

        Some(event)
    }

    pub fn add_event(&mut self, mut event: Event) {
        self.event_count += 1;
        let mut current_node = match &mut self.root {
            Some(root) => if root.time > event.time {
                let root = self.root.take();
                event.next_event = root.map(Box::new);
                self.root = Some(event);
                return;
            } else {
                root
            },
            None => {
                self.root = Some(event);
                return;
            }
        };

        while current_node.time > event.time {
            if current_node.next_event.is_none() {
                break;
            }
            current_node = current_node.next_event.as_mut().unwrap();
        }

        let old_node = current_node.next_event.take();
        event.next_event = old_node;
        current_node.next_event = Some(Box::new(event));
    }
}

#[derive(Default)]
pub struct TimelineModel {
    timeline: std::cell::RefCell<Timeline>,
    notify: ModelNotify,
}

impl TimelineModel {
    pub fn new(timeline: Timeline) -> Self {
        TimelineModel {
            timeline: std::cell::RefCell::new(timeline),
            ..Default::default()
        }
    }
}

impl slint::Model for TimelineModel {
    type Data = EventUI;
    fn row_count(&self) -> usize {
        self.timeline.borrow().event_count
    }

    fn row_data(&self, row: usize) -> Option<Self::Data> {
        self.timeline.borrow().get_event(row).map(|event| event.as_event_ui())
    }

    fn model_tracker(&self) -> &dyn slint::ModelTracker {
        &self.notify
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeline_add_event() {
        let mut timeline = Timeline::default();

        timeline.add_event(Event {
            label: String::from("Hello"),
            time: 3,
            next_event: None,
            short_descr: String::new(),
        });

        timeline.add_event(Event {
            label: String::from("Bye"),
            time: 16,
            short_descr: String::new(),
            next_event: None,
        });

        timeline.add_event(Event {
            label: String::from("Talking"),
            time: 13,
            short_descr: String::new(),
            next_event: None,
        });

        let expected_timeline = Timeline {
            start: 0,
            end: 0,
            event_count: 3,
            root: Some(Event {
                label: "Hello".to_string(),
                short_descr: String::new(),
                time: 3,
                next_event: Some(Box::new(Event {
                    label: "Talking".to_string(),
                    short_descr: String::new(),
                    time: 13,
                    next_event: Some(Box::new(Event {
                        label: "Bye".to_string(),
                        short_descr: String::new(),
                        time: 16,
                        next_event: None,
                    }))
                }))
            })
        };

        assert_eq!(expected_timeline, timeline);
    }
}
