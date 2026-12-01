use log::{error, trace};
use std::panic::PanicHookInfo;

pub fn install() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log_panic(info);
        default_hook(info);
    }));
}

fn log_panic(info: &PanicHookInfo<'_>) {
    let thread = std::thread::current();
    let thread_name = thread.name().unwrap_or("unnamed");
    match info.location() {
        Some(location) => error!(
            "Fatal: panic in thread '{}' at {}:{}:{}",
            thread_name,
            location.file(),
            location.line(),
            location.column()
        ),
        None => error!(
            "Fatal: panic in thread '{}' at an unknown location",
            thread_name
        ),
    }
    match payload_text(info) {
        Some(text) => trace!("Fatal: panic payload: {}", text),
        None => trace!("Fatal: panic payload is not a string"),
    }
}

fn payload_text<'a>(info: &'a PanicHookInfo<'_>) -> Option<&'a str> {
    let payload = info.payload();
    match payload.downcast_ref::<&str>() {
        Some(text) => Some(text),
        None => payload.downcast_ref::<String>().map(String::as_str),
    }
}
