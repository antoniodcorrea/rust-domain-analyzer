# Script to find domain combinations

Script to find free domains from a txt file.

## Main dependencies

- PostgreSQL
- Tokio

## Download the .com zone file

Download the zone file from the CZDS API, not from the "Download" button on [czds.icann.org](https://czds.icann.org): the browser download usually stops before it finishes on a file this size (~5GB compressed).

Get an access token with your CZDS username and password:

    TOKEN=$(curl -s -X POST https://account-api.icann.org/api/authenticate \
      -H 'Content-Type: application/json' -H 'Accept: application/json' \
      -d '{"username":"YOUR_EMAIL","password":"YOUR_PASSWORD"}' | jq -r .accessToken)

Download the zone. `-C -` resumes the download if it gets interrupted:

    curl -L -C - -H "Authorization: Bearer $TOKEN" \
      -o com.txt.gz \
      https://czds-download-api.icann.org/czds/downloads/com.zone

Check that the file is complete:

    gzip -t com.txt.gz

## Install and run

Copy `.env.example` to `.env` and fill in the data for the database:

    cp .env.example .env


    DATABASE_NAME=[database_name]
    DATABASE_USER=[database_user]
    DATABASE_PASSWORD=[database_password]
    DATABASE_HOST=localhost

## Run with Docker Compose

The `db` container runs PostgreSQL and creates the tables from `db/init.sql` on first start. The `app` container connects to it through the host `db`. `DATABASE_HOST` from `.env` is ignored inside Docker.

Before running `setup`, prepare the files in `icann/` as described in [Prepare files](#prepare-files).

    docker compose build
    docker compose run --rm app setup
    docker compose run --rm app
    docker compose run --rm app create_combinations

`source_files/` and `icann/` are mounted into the `app` container, so results are written to the local folders.

## Create tables on DB

    create table if not exists "domains" ("id" serial, "domain" text);
    create index dd on domains(domain);

## Execute

    cargo run [OPTIONS]

Options:

- `setup`: `cargo run setup`, stores the data in the database.
- `create_combinations`: `cargo run create_combinations`, creates word combinations, expensive.

### Prepare files

If you have a large source file —ICANN .txt file for .com domains is over 24GB—, split it by lines. This will result in several smaller text files. Save the resulting files into `icann/` folder. The zone file can be split directly from the `.gz`, without extracting it first:

    mkdir -p icann
    gzcat com.txt.gz | split -l 20000000 - icann/com_

After saving the files, perform `cargo run setup`: the raw data of each file will be cleaned, saved into the database and removed from `icann/` folder.

    cargo run setup

When all files are loaded, it is recommended to ensure that `./source_files/domains_available.txt` is empty.

    rm ./source_files/domains_available.txt
    touch ./source_files/domains_available.txt

### Obtain available domain names

Provide list of desired words at:

- [./source_files/dictionary_glossary.txt](source_files/dictionary_glossary.txt)
- [./source_files/dictionary_prefixes.txt](./source_files/dictionary_prefixes.txt)
- [./source_files/dictionary_suffixes.txt](./source_files/dictionary_suffixes.txt)

Execute with or without options:

    cargo build
    cargo run [OPTIONS]

Results for available domain names will be stored in [./source_files/domains_available.txt](./source_files/domains_available.txt).
