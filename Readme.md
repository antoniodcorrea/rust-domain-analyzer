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

Tip: use Posgresql super user to allow importing files with `copy`.

## Create tables on DB

create table if not exists "domains" ("id" serial, "domain" text);
create index dd on domains(domain);

## Prepare source files for run

If you have a large source file —ICANN .txt file for .com domains is over 24GB—, split it by lines:

    split -l 20000000 ./com.txt

This will result in several smaller text files.
Move each file to [./src/source_files/domains_original.txt](./src/source_files/domains_original.txt) and perform `cargo run setup`, with the option `setup``. On each run the domain list will be cleaned and saved on the database.

    mv [SOURCE_FILE_PATH] ./src/source_files/domains_original.txt
    cargo run setup

When all files are loaded, empty `./src/source_files/domains_original.txt` and `./src/source_files/domains_available.txt`.

    rm ./src/source_files/domains_original.txt ./src/source_files/domains_available.txt
    touch ./src/source_files/domains_original.txt ./src/source_files/domains_available.txt

Provide list of desired words at

- [./src/source_files/dictionary_glossary.txt](./src/source_files/dictionary_glossary.txt).
- [./src/source_files/dictionary_prefixes.txt](./src/source_files/dictionary_prefixes.txt).
- [./src/source_files/dictionary_suffixes.txt](./src/source_files/dictionary_suffixes.txt).

## Execute

    cargo build
    cargo run [OPTIONS]

### Options

- `setup`: `cargo run setup`, stores the data in the database.create_combinations.
- `create_combinations`: `cargo run create_combinations`, creates work combinations, expensive.

Results for available domain names will be stored on [./src/source_files/domains_available.txt](./src/source_files/domains_available.txt)
