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
  for select using ((select auth.uid()) = user_id);

drop policy if exists "créer sa progression" on public.progress;
create policy "créer sa progression" on public.progress
  for insert with check ((select auth.uid()) = user_id);

drop policy if exists "modifier sa progression" on public.progress;
create policy "modifier sa progression" on public.progress
  for update using ((select auth.uid()) = user_id) with check ((select auth.uid()) = user_id);

drop policy if exists "supprimer sa progression" on public.progress;
create policy "supprimer sa progression" on public.progress
  for delete using ((select auth.uid()) = user_id);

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
  for select using ((select auth.uid()) = user_id);

drop policy if exists "créer son profil" on public.profiles;
create policy "créer son profil" on public.profiles
  for insert with check ((select auth.uid()) = user_id);

drop policy if exists "modifier son profil" on public.profiles;
create policy "modifier son profil" on public.profiles
  for update using ((select auth.uid()) = user_id) with check ((select auth.uid()) = user_id);

-- Classement : seulement les personnes qui l'ont demandé (case dans le profil, décochée par défaut).
-- L'XP du classement n'est jamais envoyée par le navigateur : c'est la somme des réussites vérifiées
-- par la fonction « verify » (supabase/functions/verify), recalculée par la base. Plafond large
-- au-dessus du maximum du cours (site/test/security.js vérifie qu'il reste au-dessus).
-- xp_at : le moment (à la microseconde) où cette XP a été atteinte, pour départager les égalités.
alter table public.profiles add column if not exists in_ranking boolean not null default false;
alter table public.profiles add column if not exists xp integer not null default 0;
alter table public.profiles add column if not exists xp_at timestamptz not null default now();
alter table public.profiles drop constraint if exists xp_borne;
alter table public.profiles add constraint xp_borne check (xp between 0 and 1000000);

-- Le navigateur ne peut écrire que son pseudo et son choix de classement, jamais son XP.
revoke insert, update on public.profiles from authenticated;
grant insert (user_id, pseudo, updated_at) on public.profiles to authenticated;
grant update (user_id, pseudo, in_ranking, updated_at) on public.profiles to authenticated;

-- Réussites vérifiées par le serveur. Le navigateur peut les lire (les siennes), pas les écrire :
-- seule la fonction « verify » (clé de service, côté Supabase) y ajoute des lignes.
create table if not exists public.validations (
  user_id uuid not null references auth.users (id) on delete cascade,
  item    text not null check (item ~ '^(ex|defi):[a-z0-9_]{1,40}$'),
  xp      integer not null check (xp between 0 and 100),
  ms      integer check (ms >= 0),
  at      timestamptz not null default now(),
  primary key (user_id, item)
);
-- Le Bug du jour (bug:AAAA-MM-JJ) et le golf (golf:<semaine>) rapportent aussi de l'XP, une fois chacun.
alter table public.validations drop constraint if exists validations_item_check;
alter table public.validations add constraint validations_item_check
  check (item ~ '^(ex|defi):[a-z0-9_]{1,40}$' or item ~ '^bug:[0-9]{4}-[0-9]{2}-[0-9]{2}$' or item ~ '^golf:[0-9]{1,5}$' or item ~ '^comm:[0-9]{1,12}$');
alter table public.validations enable row level security;
revoke all on public.validations from anon, authenticated;
grant select on public.validations to authenticated;
drop policy if exists "lire ses réussites" on public.validations;
create policy "lire ses réussites" on public.validations
  for select using ((select auth.uid()) = user_id);

-- Départ du chrono d'un défi, noté par le serveur (le temps ne vient pas du navigateur).
create table if not exists public.defi_starts (
  user_id    uuid not null references auth.users (id) on delete cascade,
  defi       text not null,
  started_at timestamptz not null default now(),
  primary key (user_id, defi)
);
alter table public.defi_starts enable row level security;
revoke all on public.defi_starts from anon, authenticated;

-- Bug du jour : une partie par jour et par compte. Départ et temps notés par la fonction « verify »,
-- jamais par le navigateur. Pas d'XP : seulement le classement du jour. Effacé au bout de 60 jours.
create table if not exists public.bug_runs (
  user_id    uuid not null references auth.users (id) on delete cascade,
  day        date not null,
  bug        text not null check (bug ~ '^[a-z0-9_]{1,40}$'),
  started_at timestamptz not null default now(),
  ms         integer check (ms between 0 and 3600000),
  primary key (user_id, day)
);
alter table public.bug_runs enable row level security;
revoke all on public.bug_runs from anon, authenticated;

-- Golf Rust : le plus court code de chaque joueur pour le défi de la semaine, vérifié par « verify ».
-- Le code n'est montré aux autres qu'une fois la semaine finie (le lundi). Effacé au bout d'un an.
create table if not exists public.golf_entries (
  user_id uuid not null references auth.users (id) on delete cascade,
  week    integer not null check (week between 1 and 10000),
  defi    text not null check (defi ~ '^[a-z0-9_]{1,40}$'),
  chars   integer not null check (chars between 1 and 20000),
  code    text not null check (length(code) <= 20000),
  at      timestamptz not null default now(),
  primary key (user_id, week)
);
alter table public.golf_entries enable row level security;
revoke all on public.golf_entries from anon, authenticated;

-- Notifications push : un abonnement par navigateur, écrit et lu seulement par la fonction « push ».
-- L'adresse ne peut être que celle d'un service de push de navigateur. Effacé avec le compte, ou quand le
-- service répond que l'abonnement n'existe plus.
create table if not exists public.push_subs (
  endpoint   text primary key check (length(endpoint) <= 1000 and endpoint ~ '^https://(fcm\.googleapis\.com|updates\.push\.services\.mozilla\.com|[a-z0-9-]+\.notify\.windows\.com|web\.push\.apple\.com)/'),
  user_id    uuid not null references auth.users (id) on delete cascade,
  p256dh     text not null check (length(p256dh) <= 200),
  auth       text not null check (length(auth) <= 100),
  hour       smallint not null check (hour between 0 and 23),
  tz         text not null check (length(tz) <= 64),
  lang       text not null check (lang in ('fr', 'en')),
  last_sent  date,
  created_at timestamptz not null default now()
);
create index if not exists push_subs_user on public.push_subs (user_id);
alter table public.push_subs enable row level security;
revoke all on public.push_subs from anon, authenticated;

-- Garde-fou contre les abus : la fonction compte les vérifications de chaque compte.
create table if not exists public.verify_calls (
  user_id uuid not null references auth.users (id) on delete cascade,
  at      timestamptz not null default now()
);
create index if not exists verify_calls_user_at on public.verify_calls (user_id, at);
alter table public.verify_calls enable row level security;
revoke all on public.verify_calls from anon, authenticated;

-- L'XP du profil suit les réussites vérifiées.
create or replace function public.validated_xp(uid uuid)
returns integer
language sql
stable
security definer
set search_path = ''
as $$
  select least(coalesce(sum(v.xp), 0), 1000000)::integer from public.validations v where v.user_id = uid;
$$;
revoke all on function public.validated_xp(uuid) from public, anon, authenticated;

create or replace function public.validations_xp()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
  uid uuid := coalesce(new.user_id, old.user_id);
  total integer := public.validated_xp(uid);
begin
  update public.profiles set xp = total, xp_at = clock_timestamp()
  where user_id = uid and xp is distinct from total;
  return null;
end;
$$;

drop trigger if exists validations_xp on public.validations;
create trigger validations_xp after insert or update or delete on public.validations
  for each row execute function public.validations_xp();
revoke all on function public.validations_xp() from public, anon, authenticated;

-- Un profil créé après coup reprend les réussites déjà vérifiées (et jamais une XP fournie par le navigateur).
create or replace function public.profiles_xp()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
  new.xp := public.validated_xp(new.user_id);
  if tg_op = 'INSERT' then new.xp_at := clock_timestamp(); end if;
  return new;
end;
$$;

drop trigger if exists profiles_xp on public.profiles;
create trigger profiles_xp before insert on public.profiles
  for each row execute function public.profiles_xp();
revoke all on function public.profiles_xp() from public, anon, authenticated;

-- Passage au classement vérifié : l'ancienne XP, envoyée par les navigateurs, est remplacée par celle des réussites vérifiées.
update public.profiles p set xp = public.validated_xp(p.user_id) where p.xp <> public.validated_xp(p.user_id);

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
  select rank() over (order by f.xp desc, f.xp_at asc), f.pseudo, f.xp, f.user_id = auth.uid(),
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
  order by f.xp desc, f.xp_at asc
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
    (select count(*) + 1 from public.profiles o where o.in_ranking and o.xp > 0 and (o.xp > f.xp or (o.xp = f.xp and o.xp_at < f.xp_at))),
    f.xp,
    (select count(*) from public.profiles o where o.in_ranking and o.xp > 0),
    r.pseudo,
    r.xp
  from public.profiles f
  left join lateral (
    select o.pseudo, o.xp from public.profiles o
    where o.in_ranking and o.xp > 0 and (o.xp > f.xp or (o.xp = f.xp and o.xp_at < f.xp_at))
    order by o.xp asc, o.xp_at desc
    limit 1
  ) r on true
  where f.user_id = auth.uid() and f.in_ranking;
$$;

-- Classement du jour du Bug du jour : les plus rapides à l'avoir réparé, parmi les personnes inscrites au
-- classement, plus sa propre ligne si elle est plus bas. Mêmes informations que le classement général.
drop function if exists public.bug_leaderboard(date, integer);
create function public.bug_leaderboard(d date, lim integer default 20)
returns table (rang bigint, pseudo text, ms integer, moi boolean, avatar text)
language sql
stable
security definer
set search_path = ''
as $$
  with r as (
    select rank() over (order by b.ms asc, b.started_at asc) as rang, f.pseudo, b.ms, f.user_id = auth.uid() as moi, f.user_id
    from public.bug_runs b
    join public.profiles f on f.user_id = b.user_id
    where b.day = d and b.ms is not null and f.in_ranking
  )
  select r.rang, r.pseudo, r.ms, r.moi,
    (select a.url from (
       select i.identity_data->>'avatar_url' as url
       from auth.identities i
       where i.user_id = r.user_id and i.provider in ('github', 'discord')
       order by i.last_sign_in_at desc nulls last
       limit 1
     ) a
     where a.url ~ '^https://(avatars\.githubusercontent\.com|cdn\.discordapp\.com)/[A-Za-z0-9/._?=&-]+$')
  from r
  where r.rang <= least(greatest(coalesce(lim, 20), 1), 50) or r.moi
  order by r.rang
  limit 51;
$$;
revoke all on function public.bug_leaderboard(date, integer) from public;
grant execute on function public.bug_leaderboard(date, integer) to anon, authenticated;

-- Records des défis : le meilleur temps vérifié de chaque défi, parmi les personnes inscrites au classement.
-- Sert au « fantôme du n°1 » : sa barre court avec la personne qui joue. Pseudo et temps seulement.
drop function if exists public.defi_records();
create function public.defi_records()
returns table (defi text, pseudo text, ms integer, moi boolean)
language sql
stable
security definer
set search_path = ''
as $$
  select distinct on (v.item) substr(v.item, 6), f.pseudo, v.ms, f.user_id = auth.uid()
  from public.validations v
  join public.profiles f on f.user_id = v.user_id
  where v.item like 'defi:%' and v.ms between 1000 and 3600000 and f.in_ranking
  order by v.item, v.ms asc, v.at asc;
$$;
revoke all on function public.defi_records() from public;
grant execute on function public.defi_records() to anon, authenticated;

-- Défis proposés par les joueurs. La fonction « verify » les ajoute (statut « pending ») après avoir vérifié que
-- la solution passe les tests et que le code de départ ne les passe pas. La propriétaire du site les relit dans le
-- tableau de bord et passe le statut à « approved » (ou « rejected »). Le navigateur ne lit la table que par les
-- fonctions ci-dessous : jamais la solution d'un défi.
create table if not exists public.community_defis (
  id          bigint generated always as identity primary key,
  user_id     uuid not null references auth.users (id) on delete cascade,
  lang        text not null check (lang in ('fr', 'en')),
  title       text not null check (char_length(title) between 3 and 60),
  description text not null check (char_length(description) between 10 and 600),
  starter     text not null check (char_length(starter) <= 21000),
  tests       text not null check (char_length(tests) <= 21000),
  solution    text not null check (char_length(solution) <= 21000),
  status      text not null default 'pending' check (status in ('pending', 'approved', 'rejected')),
  created_at  timestamptz not null default now()
);
create index if not exists community_defis_status on public.community_defis (status, lang);
create index if not exists community_defis_user on public.community_defis (user_id);
alter table public.community_defis enable row level security;
revoke all on public.community_defis from anon, authenticated;

-- Réussites des défis de la communauté, vérifiées par « verify » (comme les autres) : elles ne rapportent pas d'XP,
-- elles comptent les joueurs qui ont réussi chaque défi et ouvrent le vote.
create table if not exists public.community_solves (
  user_id uuid not null references auth.users (id) on delete cascade,
  defi_id bigint not null references public.community_defis (id) on delete cascade,
  at      timestamptz not null default now(),
  primary key (user_id, defi_id)
);
create index if not exists community_solves_defi on public.community_solves (defi_id);
alter table public.community_solves enable row level security;
revoke all on public.community_solves from anon, authenticated;

-- Un pouce par joueur et par défi, seulement après l'avoir réussi (vérifié), et jamais sur le sien.
create table if not exists public.community_votes (
  user_id uuid not null references auth.users (id) on delete cascade,
  defi_id bigint not null references public.community_defis (id) on delete cascade,
  at      timestamptz not null default now(),
  primary key (user_id, defi_id)
);
create index if not exists community_votes_defi on public.community_votes (defi_id);
alter table public.community_votes enable row level security;
revoke all on public.community_votes from anon, authenticated;

drop function if exists public.community_vote(bigint, boolean);
create function public.community_vote(pid bigint, up boolean)
returns bigint
language plpgsql
security definer
set search_path = ''
as $$
declare
  n bigint;
begin
  if auth.uid() is null then
    raise exception 'non connecté';
  end if;
  if not exists (select 1 from public.community_solves s where s.user_id = auth.uid() and s.defi_id = pid) then
    raise exception 'not_solved';
  end if;
  if exists (select 1 from public.community_defis c where c.id = pid and c.user_id = auth.uid()) then
    raise exception 'own';
  end if;
  if up then
    insert into public.community_votes (user_id, defi_id) values (auth.uid(), pid) on conflict do nothing;
  else
    delete from public.community_votes where user_id = auth.uid() and defi_id = pid;
  end if;
  select count(*) into n from public.community_votes v where v.defi_id = pid;
  return n;
end;
$$;
revoke all on function public.community_vote(bigint, boolean) from public, anon;
grant execute on function public.community_vote(bigint, boolean) to authenticated;

-- Les défis approuvés d'une langue (sans la solution), avec leurs votes et le nombre de joueurs qui les ont
-- réussis. L'auteur n'est nommé que s'il est inscrit au classement.
drop function if exists public.community_list(text);
create function public.community_list(lng text)
returns table (id bigint, title text, description text, starter text, tests text, auteur text, created_at timestamptz,
  votes bigint, solves bigint, voted boolean, solved boolean, mine boolean)
language sql
stable
security definer
set search_path = ''
as $$
  select c.id, c.title, c.description, c.starter, c.tests,
    (select f.pseudo from public.profiles f where f.user_id = c.user_id and f.in_ranking), c.created_at,
    (select count(*) from public.community_votes v where v.defi_id = c.id),
    (select count(*) from public.community_solves s where s.defi_id = c.id),
    exists (select 1 from public.community_votes v where v.defi_id = c.id and v.user_id = auth.uid()),
    exists (select 1 from public.community_solves s where s.defi_id = c.id and s.user_id = auth.uid()),
    c.user_id = auth.uid()
  from public.community_defis c
  where c.status = 'approved' and c.lang = lng
  order by c.created_at desc
  limit 100;
$$;
revoke all on function public.community_list(text) from public;
grant execute on function public.community_list(text) to anon, authenticated;

-- Mes propositions, leur statut, et pour celles publiées : combien de joueurs les ont réussies et aimées.
drop function if exists public.my_proposals();
create function public.my_proposals()
returns table (id bigint, title text, status text, created_at timestamptz, votes bigint, solves bigint)
language sql
stable
security definer
set search_path = ''
as $$
  select c.id, c.title, c.status, c.created_at,
    (select count(*) from public.community_votes v where v.defi_id = c.id),
    (select count(*) from public.community_solves s where s.defi_id = c.id)
  from public.community_defis c
  where c.user_id = auth.uid()
  order by c.created_at desc
  limit 20;
$$;
revoke all on function public.my_proposals() from public, anon;
grant execute on function public.my_proposals() to authenticated;

-- Signaler un défi publié (contenu illicite, choquant, plagiat, hors sujet…). Un signalement par joueur et par défi,
-- dix par jour au plus. La propriétaire du site les lit sur la page d'admin ; ils s'effacent avec le défi, le compte,
-- ou au bout d'un an.
create table if not exists public.community_reports (
  user_id uuid not null references auth.users (id) on delete cascade,
  defi_id bigint not null references public.community_defis (id) on delete cascade,
  reason  text not null check (char_length(reason) between 3 and 500),
  at      timestamptz not null default now(),
  done    boolean not null default false,
  primary key (user_id, defi_id)
);
create index if not exists community_reports_defi on public.community_reports (defi_id);
alter table public.community_reports enable row level security;
revoke all on public.community_reports from anon, authenticated;

drop function if exists public.community_report(bigint, text);
create function public.community_report(pid bigint, why text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if auth.uid() is null then
    raise exception 'non connecté';
  end if;
  if char_length(trim(coalesce(why, ''))) < 3 or char_length(why) > 500 then
    raise exception 'reason';
  end if;
  if not exists (select 1 from public.community_defis c where c.id = pid and c.status = 'approved') then
    raise exception 'missing';
  end if;
  if (select count(*) from public.community_reports r where r.user_id = auth.uid() and r.at > now() - interval '1 day') >= 10 then
    raise exception 'too_many';
  end if;
  insert into public.community_reports (user_id, defi_id, reason) values (auth.uid(), pid, trim(why))
  on conflict (user_id, defi_id) do update set reason = excluded.reason, at = now(), done = false;
end;
$$;
revoke all on function public.community_report(bigint, text) from public, anon;
grant execute on function public.community_report(bigint, text) to authenticated;

-- ------------------------------------------------------------------ duels
-- Deux joueurs, le même défi officiel, au même moment : le premier dont le code passe les tests (vérifiés par
-- « verify », tests cachés compris) gagne. Pas d'XP : seulement la victoire. Un duel se rejoint par son code
-- (6 caractères, dans le lien partagé) pendant une heure ; il démarre 5 secondes après l'arrivée du second.
create table if not exists public.duels (
  code       text primary key check (code ~ '^[a-f0-9]{6}$'),
  lang       text not null check (lang in ('fr', 'en')),
  defi       text not null check (defi ~ '^[a-z0-9_]{1,40}$'),
  host       uuid not null references auth.users (id) on delete cascade,
  guest      uuid references auth.users (id) on delete cascade,
  created_at timestamptz not null default now(),
  started_at timestamptz,
  winner     uuid references auth.users (id) on delete set null,
  winner_ms  integer check (winner_ms >= 0)
);
create index if not exists duels_host on public.duels (host);
create index if not exists duels_guest on public.duels (guest);
create index if not exists duels_winner on public.duels (winner);
alter table public.duels enable row level security;
revoke all on public.duels from anon, authenticated;

drop function if exists public.duel_create(text, text);
create function public.duel_create(lng text, d text)
returns text
language plpgsql
security definer
set search_path = ''
as $$
declare
  c text;
begin
  if auth.uid() is null then
    raise exception 'non connecté';
  end if;
  -- un duel ouvert à la fois par joueur ; les vieux duels s'effacent
  delete from public.duels where (host = auth.uid() and guest is null) or created_at < now() - interval '1 day';
  if (select count(*) from public.duels where host = auth.uid() and created_at > now() - interval '1 hour') >= 20 then
    raise exception 'trop de duels';
  end if;
  c := substr(md5(random()::text || clock_timestamp()::text), 1, 6);
  insert into public.duels (code, lang, defi, host) values (c, lng, d, auth.uid());
  return c;
end;
$$;

drop function if exists public.duel_join(text);
create function public.duel_join(c text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if auth.uid() is null then
    raise exception 'non connecté';
  end if;
  update public.duels set guest = auth.uid(), started_at = now() + interval '5 seconds'
  where code = c and guest is null and host <> auth.uid() and created_at > now() - interval '1 hour';
  if not found and not exists (select 1 from public.duels where code = c and auth.uid() in (host, guest)) then
    raise exception 'duel_gone';
  end if;
end;
$$;

-- L'état d'un duel pour ses deux joueurs (et pour celui qui s'apprête à le rejoindre) : l'heure du serveur sert à
-- caler le compte à rebours, quelle que soit l'horloge du navigateur.
drop function if exists public.duel_state(text);
create function public.duel_state(c text)
returns table (code text, lang text, defi text, host_pseudo text, guest_pseudo text, role text, started_at timestamptz,
  server_now timestamptz, winner text, winner_ms integer, open boolean)
language sql
stable
security definer
set search_path = ''
as $$
  select d.code, d.lang, d.defi,
    coalesce((select f.pseudo from public.profiles f where f.user_id = d.host), '?'),
    (select f.pseudo from public.profiles f where f.user_id = d.guest),
    case when auth.uid() = d.host then 'host' when auth.uid() = d.guest then 'guest' else '' end,
    d.started_at, now(),
    case when d.winner is null then null when d.winner = d.host then 'host' else 'guest' end,
    d.winner_ms,
    d.guest is null and d.created_at > now() - interval '1 hour'
  from public.duels d
  where d.code = c;
$$;

revoke all on function public.duel_create(text, text) from public, anon;
revoke all on function public.duel_join(text) from public, anon;
revoke all on function public.duel_state(text) from public, anon;
grant execute on function public.duel_create(text, text) to authenticated;
grant execute on function public.duel_join(text) to authenticated;
grant execute on function public.duel_state(text) to authenticated;

-- ------------------------------------------------------------------ administration
-- Une seule page d'admin sur le site (#/admin). Le navigateur n'y voit rien par lui-même : chaque fonction ci-dessous
-- vérifie d'abord que la personne connectée est dans « admins », sinon elle refuse. La table n'est lisible par personne.
create table if not exists public.admins (
  user_id uuid primary key references auth.users (id) on delete cascade
);
alter table public.admins enable row level security;
revoke all on public.admins from anon, authenticated;

-- Premier lancement seulement : le compte « Mathildeuh » devient admin, et seulement si la table est encore vide
-- (relancer le script plus tard ne donne jamais les droits à quelqu'un qui aurait repris ce pseudo).
insert into public.admins (user_id)
select f.user_id from public.profiles f
where lower(f.pseudo) = 'mathildeuh' and not exists (select 1 from public.admins);

create or replace function public.is_admin()
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (select 1 from public.admins a where a.user_id = auth.uid());
$$;
revoke all on function public.is_admin() from public, anon;
grant execute on function public.is_admin() to authenticated;

create or replace function public.admin_check()
returns void
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  if not exists (select 1 from public.admins a where a.user_id = auth.uid()) then
    raise exception 'réservé à l''admin' using errcode = '42501';
  end if;
end;
$$;
revoke all on function public.admin_check() from public, anon, authenticated;

-- Les chiffres du site, d'un coup d'œil.
drop function if exists public.admin_overview();
create function public.admin_overview()
returns table (accounts bigint, active_7d bigint, in_ranking bigint, banned bigint, proposals_pending bigint, push_subs bigint, validations_7d bigint, reports_open bigint)
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  perform public.admin_check();
  return query select
    (select count(*) from auth.users),
    (select count(*) from auth.users u where greatest(u.last_sign_in_at, (select p.updated_at from public.progress p where p.user_id = u.id)) > now() - interval '7 days'),
    (select count(*) from public.profiles f where f.in_ranking),
    (select count(*) from auth.users u where u.banned_until > now()),
    (select count(*) from public.community_defis c where c.status = 'pending'),
    (select count(*) from public.push_subs),
    (select count(*) from public.validations v where v.at > now() - interval '7 days'),
    (select count(*) from public.community_reports r where not r.done);
end;
$$;

-- Les comptes, les plus récents d'abord ; q filtre sur le pseudo ou l'adresse.
drop function if exists public.admin_accounts(text, integer);
create function public.admin_accounts(q text, lim integer)
returns table (user_id uuid, pseudo text, email text, providers text, created_at timestamptz, last_seen timestamptz,
  xp integer, in_ranking boolean, validations bigint, proposals bigint, banned_until timestamptz, is_admin boolean)
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  perform public.admin_check();
  return query
  select u.id, f.pseudo, u.email::text,
    (select string_agg(distinct i.provider, ', ') from auth.identities i where i.user_id = u.id),
    u.created_at,
    greatest(u.last_sign_in_at, (select p.updated_at from public.progress p where p.user_id = u.id)),
    coalesce(f.xp, 0), coalesce(f.in_ranking, false),
    (select count(*) from public.validations v where v.user_id = u.id),
    (select count(*) from public.community_defis c where c.user_id = u.id),
    u.banned_until,
    exists (select 1 from public.admins a where a.user_id = u.id)
  from auth.users u
  left join public.profiles f on f.user_id = u.id
  where coalesce(q, '') = '' or f.pseudo ilike '%' || q || '%' or u.email ilike '%' || q || '%'
  order by u.created_at desc
  limit least(greatest(coalesce(lim, 100), 1), 500);
end;
$$;

-- Agir sur un compte. Jamais sur le sien (on ne se bannit pas, on ne se supprime pas par erreur).
--   ranking_on / ranking_off : l'inscrire ou le retirer du classement
--   rename      : changer son pseudo (arg = nouveau pseudo)
--   reset_xp    : effacer ses réussites vérifiées, parties du Bug du jour et entrées de golf (triche)
--   ban         : le bloquer arg jours (il ne peut plus se connecter, il sort du classement) ; unban : lever le blocage
--   delete      : supprimer le compte et tout ce qui va avec
drop function if exists public.admin_account(uuid, text, text);
create function public.admin_account(uid uuid, act text, arg text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform public.admin_check();
  if uid is null or uid = auth.uid() then
    raise exception 'pas sur ton propre compte';
  end if;
  if act = 'ranking_on' then
    update public.profiles set in_ranking = true where user_id = uid;
  elsif act = 'ranking_off' then
    update public.profiles set in_ranking = false where user_id = uid;
  elsif act = 'rename' then
    update public.profiles set pseudo = arg where user_id = uid;
  elsif act = 'reset_xp' then
    delete from public.validations where user_id = uid;
    delete from public.bug_runs where user_id = uid;
    delete from public.golf_entries where user_id = uid;
    delete from public.defi_starts where user_id = uid;
    update public.profiles set xp = 0, xp_at = now() where user_id = uid;
  elsif act = 'ban' then
    update auth.users set banned_until = now() + make_interval(days => least(greatest(coalesce(arg::integer, 7), 1), 36500)) where id = uid;
    delete from public.push_subs where user_id = uid;
    update public.profiles set in_ranking = false where user_id = uid;
  elsif act = 'unban' then
    update auth.users set banned_until = null where id = uid;
  elsif act = 'delete' then
    delete from auth.users where id = uid;
  else
    raise exception 'action inconnue';
  end if;
end;
$$;

-- Les défis proposés, avec tout (solution comprise) : pour les relire.
drop function if exists public.admin_proposals(text);
create function public.admin_proposals(st text)
returns table (id bigint, lang text, title text, description text, starter text, tests text, solution text, status text,
  created_at timestamptz, user_id uuid, pseudo text)
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  perform public.admin_check();
  return query
  select c.id, c.lang, c.title, c.description, c.starter, c.tests, c.solution, c.status, c.created_at, c.user_id,
    (select f.pseudo from public.profiles f where f.user_id = c.user_id)
  from public.community_defis c
  where coalesce(st, '') = '' or c.status = st
  order by (c.status = 'pending') desc, c.created_at desc
  limit 200;
end;
$$;

-- Relire un défi : approved, rejected ou pending (remettre en attente), le corriger (edit : chaque champ non nul remplace
-- l'ancien, par exemple après « Corriger avec l'IA » sur la page d'admin), ou l'effacer.
drop function if exists public.admin_proposal(bigint, text, text, text);
drop function if exists public.admin_proposal(bigint, text, text, text, text, text, text);
create function public.admin_proposal(pid bigint, act text, new_title text, new_description text, new_starter text, new_tests text, new_solution text)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform public.admin_check();
  if act in ('approved', 'rejected', 'pending') then
    update public.community_defis set status = act where id = pid;
    -- l'auteur gagne 50 XP tant que son défi est publié
    if act = 'approved' then
      insert into public.validations (user_id, item, xp)
      select c.user_id, 'comm:' || c.id, 50 from public.community_defis c where c.id = pid
      on conflict (user_id, item) do nothing;
    else
      delete from public.validations where item = 'comm:' || pid;
    end if;
  elsif act = 'edit' then
    update public.community_defis set
      title = coalesce(new_title, title), description = coalesce(new_description, description),
      starter = coalesce(new_starter, starter), tests = coalesce(new_tests, tests), solution = coalesce(new_solution, solution)
    where id = pid;
  elsif act = 'delete' then
    delete from public.validations where item = 'comm:' || pid;
    delete from public.community_defis where id = pid;
  else
    raise exception 'action inconnue';
  end if;
end;
$$;

-- Les signalements à traiter (les plus récents d'abord), avec le défi visé et qui l'a signalé.
drop function if exists public.admin_reports();
create function public.admin_reports()
returns table (defi_id bigint, title text, status text, reason text, at timestamptz, reporter text, user_id uuid)
language plpgsql
stable
security definer
set search_path = ''
as $$
begin
  perform public.admin_check();
  return query
  select r.defi_id, c.title, c.status, r.reason, r.at, (select f.pseudo from public.profiles f where f.user_id = r.user_id), r.user_id
  from public.community_reports r join public.community_defis c on c.id = r.defi_id
  where not r.done
  order by r.at desc
  limit 200;
end;
$$;

-- Marquer les signalements d'un défi comme traités.
drop function if exists public.admin_reports_done(bigint);
create function public.admin_reports_done(pid bigint)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  perform public.admin_check();
  update public.community_reports set done = true where defi_id = pid;
end;
$$;
revoke all on function public.admin_reports() from public, anon;
revoke all on function public.admin_reports_done(bigint) from public, anon;
grant execute on function public.admin_reports() to authenticated;
grant execute on function public.admin_reports_done(bigint) to authenticated;

-- Les défis déjà publiés avant cette règle rapportent aussi leurs 50 XP à leur auteur.
insert into public.validations (user_id, item, xp)
select c.user_id, 'comm:' || c.id, 50 from public.community_defis c where c.status = 'approved'
on conflict (user_id, item) do nothing;

revoke all on function public.admin_overview() from public, anon;
revoke all on function public.admin_accounts(text, integer) from public, anon;
revoke all on function public.admin_account(uuid, text, text) from public, anon;
revoke all on function public.admin_proposals(text) from public, anon;
revoke all on function public.admin_proposal(bigint, text, text, text, text, text, text) from public, anon;
grant execute on function public.admin_overview() to authenticated;
grant execute on function public.admin_accounts(text, integer) to authenticated;
grant execute on function public.admin_account(uuid, text, text) to authenticated;
grant execute on function public.admin_proposals(text) to authenticated;
grant execute on function public.admin_proposal(bigint, text, text, text, text, text, text) to authenticated;

-- Saisons : un classement par mois, en trois ligues (0 Bronze, 1 Rouille, 2 Acier). L'XP de saison est celle des
-- réussites vérifiées datées du mois (un défi amélioré compte au mois de l'amélioration). L'XP totale ne bouge pas.
-- Le 1er du mois, close_season() fait monter les 3 premiers de chaque ligue et descendre les 3 derniers.
create table if not exists public.leagues (
  user_id    uuid primary key references auth.users (id) on delete cascade,
  tier       smallint not null default 0 check (tier between 0 and 2),
  changed_at timestamptz not null default now()
);
alter table public.leagues enable row level security;
revoke all on public.leagues from anon, authenticated;

create or replace function public.season_scores(since timestamptz, until timestamptz)
returns table (user_id uuid, pseudo text, tier smallint, xp integer, last_at timestamptz)
language sql
stable
security definer
set search_path = ''
as $$
  select f.user_id, f.pseudo, coalesce(l.tier, 0::smallint), sum(v.xp)::integer, max(v.at)
  from public.profiles f
  join public.validations v on v.user_id = f.user_id and v.at >= since and v.at < until
  left join public.leagues l on l.user_id = f.user_id
  where f.in_ranking
  group by f.user_id, f.pseudo, l.tier
  having sum(v.xp) > 0;
$$;
revoke all on function public.season_scores(timestamptz, timestamptz) from public, anon, authenticated;

drop function if exists public.season_board(integer);
create function public.season_board(lim integer default 20)
returns table (tier smallint, rang bigint, pseudo text, xp integer, moi boolean, avatar text)
language sql
stable
security definer
set search_path = ''
as $$
  with r as (
    select s.*, rank() over (partition by s.tier order by s.xp desc, s.last_at asc) as rang
    from public.season_scores(date_trunc('month', now()), date_trunc('month', now()) + interval '1 month') s
  )
  select r.tier, r.rang, r.pseudo, r.xp, r.user_id = auth.uid(),
    (select a.url from (
       select i.identity_data->>'avatar_url' as url
       from auth.identities i
       where i.user_id = r.user_id and i.provider in ('github', 'discord')
       order by i.last_sign_in_at desc nulls last
       limit 1
     ) a
     where a.url ~ '^https://(avatars\.githubusercontent\.com|cdn\.discordapp\.com)/[A-Za-z0-9/._?=&-]+$')
  from r
  where r.rang <= least(greatest(coalesce(lim, 20), 1), 50) or r.user_id = auth.uid()
  order by r.tier desc, r.rang;
$$;
revoke all on function public.season_board(integer) from public;
grant execute on function public.season_board(integer) to anon, authenticated;

create or replace function public.close_season()
returns integer
language plpgsql
security definer
set search_path = ''
as $$
declare
  n integer;
begin
  with s as (
    select * from public.season_scores(date_trunc('month', now()) - interval '1 month', date_trunc('month', now()))
  ), r as (
    select s.user_id, s.tier,
      rank() over (partition by s.tier order by s.xp desc, s.last_at asc) as haut,
      rank() over (partition by s.tier order by s.xp asc, s.last_at desc) as bas,
      count(*) over (partition by s.tier) as taille
    from s
  ), moves as (
    select user_id, case when haut <= 3 and tier < 2 then tier + 1
                         when bas <= 3 and taille > 3 and tier > 0 then tier - 1 end as nouveau
    from r
  )
  insert into public.leagues (user_id, tier, changed_at)
  select user_id, nouveau, now() from moves where nouveau is not null
  on conflict (user_id) do update set tier = excluded.tier, changed_at = excluded.changed_at;
  get diagnostics n = row_count;
  return n;
end;
$$;
revoke all on function public.close_season() from public, anon, authenticated;

-- Classement d'une semaine de golf : le moins de caractères, puis le premier arrivé. Le code des autres
-- n'est rendu que pour une semaine terminée (semaine 1 = celle du lundi 30 novembre 2026).
drop function if exists public.golf_board(integer, integer);
create function public.golf_board(w integer, lim integer default 20)
returns table (rang bigint, pseudo text, chars integer, moi boolean, avatar text, code text)
language sql
stable
security definer
set search_path = ''
as $$
  with g as (
    select e.user_id, f.pseudo, e.chars, e.code, rank() over (order by e.chars asc, e.at asc) as rang
    from public.golf_entries e
    join public.profiles f on f.user_id = e.user_id
    where e.week = w and f.in_ranking
  )
  select g.rang, g.pseudo, g.chars, g.user_id = auth.uid(),
    (select a.url from (
       select i.identity_data->>'avatar_url' as url
       from auth.identities i
       where i.user_id = g.user_id and i.provider in ('github', 'discord')
       order by i.last_sign_in_at desc nulls last
       limit 1
     ) a
     where a.url ~ '^https://(avatars\.githubusercontent\.com|cdn\.discordapp\.com)/[A-Za-z0-9/._?=&-]+$'),
    case when w < floor(extract(epoch from (now() - timestamptz '2026-11-30 00:00+00')) / 604800)::integer + 1 or g.user_id = auth.uid() then g.code end
  from g
  where g.rang <= least(greatest(coalesce(lim, 20), 1), 50) or g.user_id = auth.uid()
  order by g.rang;
$$;
revoke all on function public.golf_board(integer, integer) from public;
grant execute on function public.golf_board(integer, integer) to anon, authenticated;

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
-- Chaque lundi à 1 h 07 (UTC) : les entrées de golf de plus d'un an sont effacées.
select cron.schedule('rouille-golf', '7 1 * * 1', 'delete from public.golf_entries where at < now() - interval ''1 year''');
-- Le 1er de chaque mois à 0 h 05 (UTC) : fin de saison, montées et descentes de ligue.
select cron.schedule('rouille-saisons', '5 0 1 * *', 'select public.close_season()');
-- Chaque nuit à 3 h 47 (UTC) : les duels de plus d'un jour et les signalements de plus d'un an sont effacés.
select cron.schedule('rouille-menage', '47 3 * * *', 'delete from public.duels where created_at < now() - interval ''1 day''; delete from public.community_reports where at < now() - interval ''1 year''');
