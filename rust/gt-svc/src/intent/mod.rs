//! `src/services/intent/`: the pieces gt-intent leaves to the services layer (library detection, corroboration of
//! ordinary-word aliases, verb routes) and thin calls to what gt-intent ports.

pub mod corroborate;
pub mod detect;
pub mod library_detect;
pub mod types;
pub mod verb_parse;
pub mod verb_routes;
