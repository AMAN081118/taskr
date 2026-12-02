use crate::models::Task;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub tasks: Arc<Mutex<Vec<Task>>>,
    pub next_id: Arc<Mutex<u32>>,
}

impl AppState {
    pub fn new() -> Self {
        let seed = vec![
            Task {
                id: 1,
                title: "Learn Axum".to_string(),
                done: true,
            },
            Task {
                id: 2,
                title: "Learn Articx".to_string(),
                done: false,
            },
            Task {
                id: 3,
                title: "Learn Rust".to_string(),
                done: false,
            },
            Task {
                id: 4,
                title: "Learn Golang".to_string(),
                done: false,
            },
            Task {
                id: 5,
                title: "Learn OOPs".to_string(),
                done: false,
            },
            Task {
                id: 6,
                title: "Learn Python".to_string(),
                done: true,
            },
            Task {
                id: 7,
                title: "Learn LLM".to_string(),
                done: true,
            },
            Task {
                id: 8,
                title: "Learn Inference".to_string(),
                done: false,
            },
        ];
        Self {
            tasks: Arc::new(Mutex::new(seed)),
            next_id: Arc::new(Mutex::new(9)),
        }
    }
}
