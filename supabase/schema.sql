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
