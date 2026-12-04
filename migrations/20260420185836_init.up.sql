drop type if exists user_role;

create type user_role as enum ('Admin', 'User');

create table if not exists users
(
    id         bigserial primary key,
    email      text unique not null check (length(email) between 5 and 64),
    name       text        not null check (length(name) <= 64),
    password   text        not null check (length(password) >= 60),
    created_at timestamptz not null default now(),
    role       user_role   not null
);

create table if not exists todos
(
    id         bigserial primary key,
    owner_id   bigint      not null references users (id) on delete cascade,
    title      text        not null check (length(title) <= 255),
    content    text        not null check (length(content) <= 1000),
    completed  bool        not null default false,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);
