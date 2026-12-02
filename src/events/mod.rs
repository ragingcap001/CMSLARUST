use laravel::event::Event;
use serde::Serialize;

#[derive(Clone, Debug, Serialize, Event)]
pub struct ContentChanged {
    pub event_name: String,
    pub resource_type: String,
    pub resource_id: i64,
    pub payload: serde_json::Value,
}
