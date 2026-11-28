create type user_role as enum ('Admin', 'User');

create table if not exists users
(
    id          bigserial primary key,
    email       text unique not null check (length(email) >= 5 and length(email) <= 64),
    name        text not null check (length(email) <= 64),
    password    text        not null,
    created_at  timestamp   not null default now(),
    role        user_role   not null
);

create table if not exists todos
(
    id       bigserial primary key,
    owner_id bigint not null references users (id) on delete cascade,
    message  text check (length(message) <= 1000)
);
