-- Rouille Academy : sauvegarde de la progression des comptes (version en ligne).
-- À exécuter une fois dans Supabase → SQL Editor. Voir docs/COMPTES.md.

create table if not exists public.progress (
  user_id    uuid primary key references auth.users (id) on delete cascade,
  data       jsonb not null default '{}'::jsonb,
  updated_at timestamptz not null default now()
);

-- Chaque personne ne voit et ne modifie que sa propre ligne.
alter table public.progress enable row level security;

drop policy if exists "lire sa progression" on public.progress;
create policy "lire sa progression" on public.progress
  for select using (auth.uid() = user_id);

drop policy if exists "créer sa progression" on public.progress;
create policy "créer sa progression" on public.progress
  for insert with check (auth.uid() = user_id);

drop policy if exists "modifier sa progression" on public.progress;
create policy "modifier sa progression" on public.progress
  for update using (auth.uid() = user_id) with check (auth.uid() = user_id);

drop policy if exists "supprimer sa progression" on public.progress;
create policy "supprimer sa progression" on public.progress
  for delete using (auth.uid() = user_id);

-- Garde-fou : 256 Ko maximum par personne.
alter table public.progress drop constraint if exists progress_taille;
alter table public.progress add constraint progress_taille check (pg_column_size(data) < 262144);

-- La progression est toujours un objet JSON (jamais un tableau, un texte ou null).
alter table public.progress drop constraint if exists progress_objet;
alter table public.progress add constraint progress_objet check (jsonb_typeof(data) = 'object');

-- La date de mise à jour vient du serveur, pas du navigateur : elle sert à repérer les comptes inactifs.
create or replace function public.touch_updated_at()
returns trigger
language plpgsql
set search_path = ''
as $$
begin
  new.updated_at := now();
  return new;
end;
$$;

drop trigger if exists progress_updated_at on public.progress;
create trigger progress_updated_at before insert or update on public.progress
  for each row execute function public.touch_updated_at();

-- Pseudos : un par compte, choisi à la première connexion, modifiable ensuite.
-- Unique sans tenir compte des majuscules. Personne ne peut lire le pseudo des autres, sauf celles et ceux qui rejoignent le classement (plus bas).
create table if not exists public.profiles (
  user_id    uuid primary key references auth.users (id) on delete cascade,
  pseudo     text not null,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

alter table public.profiles drop constraint if exists pseudo_format;
alter table public.profiles add constraint pseudo_format check (pseudo ~ '^[A-Za-z0-9_-]{3,20}$');
create unique index if not exists profiles_pseudo_unique on public.profiles (lower(pseudo));

alter table public.profiles enable row level security;

drop trigger if exists profiles_updated_at on public.profiles;
create trigger profiles_updated_at before insert or update on public.profiles
  for each row execute function public.touch_updated_at();

-- Les visiteurs non connectés n'ont rien à faire dans ces tables (en plus des règles RLS).
revoke all on public.progress, public.profiles from anon;

drop policy if exists "lire son profil" on public.profiles;
create policy "lire son profil" on public.profiles
  for select using (auth.uid() = user_id);

drop policy if exists "créer son profil" on public.profiles;
create policy "créer son profil" on public.profiles
  for insert with check (auth.uid() = user_id);

drop policy if exists "modifier son profil" on public.profiles;
create policy "modifier son profil" on public.profiles
  for update using (auth.uid() = user_id) with check (auth.uid() = user_id);

-- Classement : seulement les personnes qui l'ont demandé (case dans le profil, décochée par défaut).
-- L'XP est envoyée par le site à chaque synchronisation ; plafond large au-dessus du maximum du cours
-- (site/test/security.js vérifie qu'il reste au-dessus).
alter table public.profiles add column if not exists in_ranking boolean not null default false;
alter table public.profiles add column if not exists xp integer not null default 0;
alter table public.profiles drop constraint if exists xp_borne;
alter table public.profiles add constraint xp_borne check (xp between 0 and 10000);

-- Le haut du classement : pseudo, XP et avatar, rien d'autre. Lisible par tout le monde, même sans compte.
-- L'avatar vient de l'identité GitHub ou Discord (auth.identities, écrite à la connexion), pas des
-- métadonnées que l'utilisateur peut modifier lui-même ; seules les adresses de ces deux services passent.
drop function if exists public.leaderboard(integer);
create function public.leaderboard(lim integer default 50)
returns table (rang bigint, pseudo text, xp integer, moi boolean, avatar text)
language sql
stable
security definer
set search_path = ''
as $$
  select rank() over (order by f.xp desc), f.pseudo, f.xp, f.user_id = auth.uid(),
    (select a.url from (
       select i.identity_data->>'avatar_url' as url
       from auth.identities i
       where i.user_id = f.user_id and i.provider in ('github', 'discord')
       order by i.last_sign_in_at desc nulls last
       limit 1
     ) a
     where a.url ~ '^https://(avatars\.githubusercontent\.com|cdn\.discordapp\.com)/[A-Za-z0-9/._?=&-]+$')
  from public.profiles f
  where f.in_ranking and f.xp > 0
  order by f.xp desc, f.updated_at asc
  limit least(greatest(coalesce(lim, 50), 1), 100);
$$;

-- Sa propre place, même hors du haut du classement, et la personne juste devant.
create or replace function public.my_rank()
returns table (rang bigint, xp integer, inscrits bigint, devant text, devant_xp integer)
language sql
stable
security definer
set search_path = ''
as $$
  select
    (select count(*) + 1 from public.profiles o where o.in_ranking and o.xp > f.xp),
    f.xp,
    (select count(*) from public.profiles o where o.in_ranking and o.xp > 0),
    r.pseudo,
    r.xp
  from public.profiles f
  left join lateral (
    select o.pseudo, o.xp from public.profiles o
    where o.in_ranking and o.xp > f.xp
    order by o.xp asc, o.updated_at desc
    limit 1
  ) r on true
  where f.user_id = auth.uid() and f.in_ranking;
$$;

revoke all on function public.leaderboard(integer) from public;
grant execute on function public.leaderboard(integer) to anon, authenticated;
revoke all on function public.my_rank() from public, anon;
grant execute on function public.my_rank() to authenticated;

-- Supprimer son compte : efface la personne connectée, et elle seule.
-- La progression et le profil partent avec (on delete cascade).
create or replace function public.delete_my_account()
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if auth.uid() is null then
    raise exception 'non connecté';
  end if;
  delete from auth.users where id = auth.uid();
end;
$$;

revoke all on function public.delete_my_account() from public, anon;
grant execute on function public.delete_my_account() to authenticated;

-- RGPD : suppression automatique des comptes inactifs depuis 2 ans.
-- « Activité » = dernière connexion, dernière synchronisation de la progression ou dernier changement de pseudo.
-- La progression et le profil partent avec le compte (on delete cascade).
create or replace function public.delete_inactive_accounts()
returns integer
language plpgsql
security definer
set search_path = ''
as $$
declare
  n integer;
begin
  with gone as (
    delete from auth.users u
    where greatest(
            u.created_at,
            u.last_sign_in_at,
            (select p.updated_at from public.progress p where p.user_id = u.id),
            (select f.updated_at from public.profiles f where f.user_id = u.id)
          ) < now() - interval '2 years'
    returning 1
  )
  select count(*) into n from gone;
  return n;
end;
$$;

-- Personne ne peut l'appeler depuis le site : seule la tâche planifiée la lance.
revoke all on function public.delete_inactive_accounts() from public, anon, authenticated;

-- Tous les jours à 3 h 17 (UTC). Relancer ce script remplace la tâche au lieu de la dupliquer.
create extension if not exists pg_cron;
select cron.schedule('rouille-comptes-inactifs', '17 3 * * *', 'select public.delete_inactive_accounts()');
