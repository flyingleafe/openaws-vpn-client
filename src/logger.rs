use std::sync::Arc;

pub trait Logger: Send + Sync {
    fn append(&self, text: &str);
    fn append_process(&self, pid: u32, text: &str);
}

pub struct StdoutLogger;

impl Logger for StdoutLogger {
    fn append(&self, text: &str) {
        eprintln!("{}", text);
    }

    fn append_process(&self, pid: u32, text: &str) {
        eprintln!("[{}] {}", pid, text);
    }
}

pub type LoggerRef = Arc<dyn Logger>;
