# Script to find domain combinations

Script to find free domains from a txt file.

## Main dependencies

- PostgreSQL
- Tokio

## Install and run

Add `.env` file with data for the database as well as the absolute project path:

    DATABASE_NAME=[database_name]
    DATABASE_USER=[database_user]
    DATABASE_PASSWORD=[database_password]
    PROJECT_PATH=[/absolute/project/path/domain_analyzer/]

Use Posgresql super user to allow importing files with `copy`.
Add existing domain list to [src/source_files/domains_original.txt](src/source_files/domains_original.txt). On each run the domain list will be cleaned and saved on the database.

    cargo build
    cargo run

Provide list of favourite words at [src/source_files/dictionary.txt](src/source_files/dictionary.txt).

When run, results for single domain names will be stored on [src/source_files/domains_available.txt](src/source_files/domains_available.txt), and for two word combinations on [src/source_files/domains_available_combinations.txt](src/source_files/domains_available_combinations.txt).
