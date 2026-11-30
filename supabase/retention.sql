-- Mesurer si les joueurs reviennent. Requêtes en lecture seule : à coller dans l'éditeur SQL de Supabase.
-- Ne concerne que les comptes connectés (la progression des invités reste dans leur navigateur).
-- « Actif un jour » = une réussite vérifiée, une partie du Bug du jour ou une entrée de Golf Rust ce jour-là (UTC).
-- Limite : validations garde une ligne par exercice (la dernière amélioration), donc les jours anciens sont sous-comptés.

-- 1. Rétention par semaine d'inscription : part des comptes revenus à J+1, J+7 et J+30.
with activite as (
  select user_id, (at at time zone 'utc')::date as jour from public.validations
  union
  select user_id, day from public.bug_runs
  union
  select user_id, (at at time zone 'utc')::date from public.golf_entries
), cohortes as (
  select user_id, (created_at at time zone 'utc')::date as debut,
         date_trunc('week', created_at at time zone 'utc')::date as semaine
  from public.profiles
)
select c.semaine,
       count(*) as inscrits,
       round(100.0 * count(*) filter (where exists (select 1 from activite a where a.user_id = c.user_id and a.jour = c.debut + 1)) / count(*), 1) as j1_pct,
       round(100.0 * count(*) filter (where exists (select 1 from activite a where a.user_id = c.user_id and a.jour between c.debut + 7 and c.debut + 13)) / count(*), 1) as j7_pct,
       round(100.0 * count(*) filter (where exists (select 1 from activite a where a.user_id = c.user_id and a.jour between c.debut + 30 and c.debut + 36)) / count(*), 1) as j30_pct
from cohortes c
group by c.semaine
order by c.semaine desc;

-- 2. Joueurs actifs par jour sur les 30 derniers jours, et combien ont joué au Bug du jour.
with activite as (
  select user_id, (at at time zone 'utc')::date as jour from public.validations
  union
  select user_id, day from public.bug_runs
  union
  select user_id, (at at time zone 'utc')::date from public.golf_entries
)
select a.jour,
       count(distinct a.user_id) as actifs,
       (select count(*) from public.bug_runs b where b.day = a.jour) as bug_du_jour,
       (select count(*) from public.bug_runs b where b.day = a.jour and b.ms is not null) as bug_resolus
from activite a
where a.jour > current_date - 30
group by a.jour
order by a.jour desc;

-- 3. Golf Rust : participants et meilleur score par semaine.
select week as semaine, defi, count(*) as joueurs, min(chars) as record
from public.golf_entries
group by week, defi
order by week desc;
