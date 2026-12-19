-- Роль пользователя
create type user_role as enum ('Admin', 'User');

-- Пользователи
create table if not exists users
(
    id         bigserial primary key,
    email      text unique not null check (length(email) between 5 and 64),
    name       text        not null check (length(name) <= 64),
    password   text        not null check (length(password) >= 60),
    created_at timestamptz not null default now(),
    role       user_role   not null
);

-- Токены
create table if not exists refresh_tokens
(
    id         bigserial primary key,
    user_id    bigint      not null references users (id) on delete cascade,
    family_id  uuid        not null default uuidv7(),
    token_hash text        not null unique check (length(token_hash) = 64),
    revoked_at timestamptz,
    expires_at timestamptz not null,
    created_at timestamptz not null default now()
);

create index idx_refresh_tokens_user_id on refresh_tokens(user_id);

create index idx_refresh_tokens_family_id on refresh_tokens(family_id);

-- Тудушки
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
