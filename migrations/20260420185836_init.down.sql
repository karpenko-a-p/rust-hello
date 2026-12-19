drop table if exists todos;

drop index if exists idx_refresh_tokens_family_id;

drop index if exists idx_refresh_tokens_user_id;

drop table if exists refresh_tokens;

drop table if exists users;

drop type if exists user_role;