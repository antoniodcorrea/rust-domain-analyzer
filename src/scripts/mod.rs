mod clean_data_to_file;
mod constants;
mod create_combinations;
mod create_non_registered_domains_file;
mod domain;
mod find_affix_domains;
mod remove_duplicates;
mod save_into_database;
mod setup;

pub use constants::{DICTIONARY_PREFIXES, DICTIONARY_SUFFIXES};
pub use create_combinations::create_combinations;
pub use create_non_registered_domains_file::create_non_registered_domains_file;
pub use find_affix_domains::{find_affix_domains, AffixPosition};
pub use remove_duplicates::remove_duplicates;
pub use setup::setup;
