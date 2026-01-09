use log::{Record, Level, Metadata, LevelFilter};    // log
use std::fs::{OpenOptions, File};   // file management
use std::io::Write;     // writeln! for File
use chrono::Local;      // datetime

pub struct Logger {
    pub file: File,
}

impl log::Log for Logger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        // metadata.level() <= Level::Info
        true // all logs type are accepted
    }

    fn log(&self, record: &Record) {
        // called by log::type("text")
        let now = Local::now(); // datetime
        if self.enabled(record.metadata()) {
            writeln!(&self.file, "{} [{}] {}", now.format("%d-%m-%Y %H:%M:%S"), record.level(), record.args()).unwrap();
            // src/game.log, 26-01-2005, message
        }
    }

    fn flush(&self) {}
}

pub fn init_logger(file_path: &str) {
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(file_path)
        .unwrap();

    let logger = Box::leak(Box::new(Logger { file }));
    log::set_logger(logger).unwrap();
    log::set_max_level(LevelFilter::Info);
}

/*
fn main() {
    init_logger("src/game.log");
    log::info!("info example");
    log::warn!("warning example");
    log::error!("error example");
}
*/