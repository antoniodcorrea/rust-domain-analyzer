create table if not exists "domains" ("id" serial, "domain" text);
create index if not exists dd on domains(domain);
