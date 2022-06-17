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

## Create tables on DB

    create table if not exists "domains" ("id" serial, "domain" text);
    create index dd on domains(domain);

## Prepare source files for run

If you have a large source file —ICANN .txt file for .com domains is over 24GB—, split it by lines with `split` command:

    split -l 20000000 ./com.txt

Copy files to [src/source_files/domains_original.txt](src/source_files/domains_original.txt). On each run the domain list will be cleaned and saved on the database.

When all files are loaded, empty `src/source_files/domains_original.txt`, clean `src/source_files/domains_available_combinations.txt` as well as `src/source_files/domains_available.txt`.

Provide list of desired words for domain or combinations at [src/source_files/dictionary.txt](src/source_files/dictionary.txt).

## Execute

    cargo build
    cargo run

When executed, results for single domain names will be stored on [src/source_files/domains_available.txt](src/source_files/domains_available.txt), and for two word combinations on [src/source_files/domains_available_combinations.txt](src/source_files/domains_available_combinations.txt).
