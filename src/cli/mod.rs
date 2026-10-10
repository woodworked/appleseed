pub mod args;
pub mod output;
pub mod sync;
pub mod doctor;

pub fn dispatch() {
    let _ = args::parse_defaults();
}
