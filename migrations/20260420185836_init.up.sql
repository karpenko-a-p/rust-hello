create table if not exists todos
(
    id      bigserial primary key,
    message text check (length(message) <= 1000)
);