# Comptes GitHub et Discord (version en ligne)

La version en ligne du site (GitHub Pages) peut proposer une connexion **GitHub** ou **Discord**. Une fois connecté, la progression (exercices réussis, quiz, records des défis, jours joués) est sauvegardée dans le compte et retrouvée sur tous les appareils.

Tant que rien n'est configuré, le site marche exactement comme avant : la progression reste dans le navigateur et le bouton « Connexion » n'apparaît pas.

La version installée (`cargo rouille site`) n'en a pas besoin : sa progression vit dans le dossier `.rouille/`, partagée par le terminal, le site local et VS Code.

## Comment ça marche

- Le site est statique, donc l'authentification et la sauvegarde passent par [Supabase](https://supabase.com) (offre gratuite suffisante).
- `site/config.js` contient l'URL du projet et sa clé publique « anon ». Cette clé est faite pour être publique : chaque personne ne peut lire et écrire que sa propre ligne, grâce aux règles RLS de [`supabase/schema.sql`](../supabase/schema.sql).
- À la connexion, la progression du navigateur et celle du compte sont **fusionnées** : rien n'est perdu (meilleure XP, meilleur score de quiz, meilleur temps aux défis, union des jours joués). Ensuite, chaque changement est envoyé au bout d'environ une seconde.

## Mise en place (une fois, environ 15 minutes)

### 1. Créer le projet Supabase

1. Crée un compte sur [supabase.com](https://supabase.com), puis un projet (région Europe conseillée).
2. Dans **Project Settings → API** (ou **Data API**), note :
   - le **Project URL** (`https://xxxx.supabase.co`) ;
   - la clé **anon / publishable**. Jamais la clé `service_role` / secret !
3. Dans **SQL Editor**, colle le contenu de `supabase/schema.sql` et exécute-le.
4. Dans **Authentication → URL Configuration** :
   - **Site URL** : `https://mathildeuh.github.io/rouille-academy/`
   - **Redirect URLs** : ajoute la même adresse, plus `http://127.0.0.1:8099/` si tu veux tester en local.

L'adresse de retour OAuth de Supabase, utile pour les deux étapes suivantes, est :
`https://xxxx.supabase.co/auth/v1/callback`

### 2. Connexion GitHub

1. Va sur GitHub → **Settings → Developer settings → OAuth Apps → New OAuth App**.
2. Remplis :
   - Homepage URL : `https://mathildeuh.github.io/rouille-academy/`
   - Authorization callback URL : `https://xxxx.supabase.co/auth/v1/callback`
3. Copie le **Client ID**, génère un **Client secret**.
4. Dans Supabase, sous **Authentication → Sign In / Providers → GitHub**, active le fournisseur et colle les deux valeurs.

### 3. Connexion Discord

1. Va sur le [Discord Developer Portal](https://discord.com/developers/applications) → **New Application**.
2. Dans **OAuth2 → Redirects**, ajoute `https://xxxx.supabase.co/auth/v1/callback`.
3. Copie le **Client ID** et le **Client Secret** (bouton Reset Secret).
4. Dans Supabase, sous **Authentication → Sign In / Providers → Discord**, active le fournisseur et colle les deux valeurs.

### 4. Brancher le site

Au choix :

- **Recommandé :** sur GitHub, dans **Settings → Secrets and variables → Actions → Variables**, crée deux variables de dépôt, `SUPABASE_URL` et `SUPABASE_ANON_KEY`. À chaque déploiement, la CI les écrit dans `config.js`. Relance ensuite le workflow, ou pousse un commit.
- Ou remplis directement `site/config.js` et commite-le.

Recharge le site : le bouton **Connexion** apparaît en haut à droite.

## Bon à savoir

- Sur l'offre gratuite, Supabase met un projet en pause après une semaine sans aucune activité. Un clic dans le tableau de bord le réveille.
- Les données gardées : l'identifiant du compte, le nom et l'avatar fournis par GitHub ou Discord, et un objet JSON de progression (256 Ko maximum).
- Supprimer un compte dans **Authentication → Users** supprime aussi sa progression (`on delete cascade`).
