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

Use Posgresql super user to allow importing files with `copy`

    cargo build
    cargo run
