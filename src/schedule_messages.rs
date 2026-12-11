//! Port map for upstream `lib/schedule.messages.ts`.
#![allow(non_snake_case)]

pub fn NO_SCHEDULER_FOUND(scheduler_name: &str, name: Option<&str>) -> String {
    match name {
        Some(name) => format!(
            "No {scheduler_name} was found with the given name ({name}). Check that you created one with a decorator or with the create API."
        ),
        None => format!("No {scheduler_name} was found. Check your configuration."),
    }
}

pub fn DUPLICATE_SCHEDULER(scheduler_name: &str, name: &str) -> String {
    format!("{scheduler_name} with the given name ({name}) already exists. Ignored.")
}
