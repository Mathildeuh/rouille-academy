# Comptes GitHub et Discord (version en ligne)

🇬🇧 *English version: [ACCOUNTS.md](ACCOUNTS.md).*

La version en ligne du site (GitHub Pages) et l'extension VS Code peuvent proposer une connexion **GitHub** ou **Discord**. Une fois connecté, la progression (exercices réussis, quiz, records des défis, jours joués) est sauvegardée dans le compte et retrouvée sur tous les appareils : on peut faire les exercices dans VS Code et retrouver sa progression sur le site en ligne, sans lancer `cargo rouille site`.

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
   - **Redirect URLs** : ajoute la même adresse, puis le retour vers VS Code :
     - `vscode://rouille-academy.rouille-academy/auth`
     - si besoin, la même adresse pour les autres éditeurs : `vscode-insiders://…`, `cursor://…`, `vscodium://…`
     - `http://127.0.0.1:8099/` si tu veux tester le site en local.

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

Dans VS Code, l'extension lit `site/config.js` du dépôt. S'il est vide, elle lit le `config.js` du site en ligne (l'adresse `siteUrl` de `site/config.js`). Les deux options marchent donc.

### 5. Se connecter depuis VS Code

1. Recharge VS Code (ou relance `cargo rouille vscode` pour installer la nouvelle version de l'extension).
2. Clique sur **Connexion** dans la barre d'état (ou sur l'icône 👤 du panneau Rouille Academy), puis choisis GitHub ou Discord. Le nom du serveur Supabase est affiché : vérifie que c'est le tien.
3. Le navigateur s'ouvre. Accepte, puis accepte d'ouvrir VS Code.
4. La progression de `.rouille/` et celle du compte sont fusionnées, puis synchronisées à chaque exercice réussi et à chaque retour dans VS Code.

Si le navigateur arrive sur le site au lieu de revenir dans VS Code, l'adresse `vscode://rouille-academy.rouille-academy/auth` manque dans les **Redirect URLs** de Supabase.

Le bouton 🌐 du panneau propose maintenant le site en ligne (progression synchronisée) ou le site local.

### 6. Classement vérifié (fonction `verify`)

Le navigateur ne fixe pas l'XP du classement : n'importe qui peut modifier une page web depuis sa console. C'est la fonction Supabase [`supabase/functions/verify`](../supabase/functions/verify/index.ts) qui s'en charge :

- à chaque réussite d'une personne connectée, le site lui envoie le code ;
- elle y recolle les **tests officiels**, lus sur le site publié (jamais ceux du navigateur), refuse les mêmes contournements que le site (`assert!` redéfini ou renommé, attributs de crate, faux module de tests, sortie du banc de test par `process::exit`, la sortie standard, les fichiers ou `unsafe`) et fait tout tester par le Playground Rust ;
- si tout passe, elle enregistre la réussite dans `validations`, une table que le navigateur peut lire mais pas écrire. La base recalcule l'XP du profil à partir de ces réussites ;
- pour les défis, elle note elle-même l'heure de départ et mesure le temps à la milliseconde. Sous un temps plancher (un douzième du temps imparti, 15 s au moins), c'est un copier-coller : la réussite compte comme hors temps, sans record ;
- elle garde en mémoire, une heure, le verdict de chaque programme déjà testé (par empreinte SHA-256) : le même code n'est pas renvoyé au Playground. Si le Playground ne répond pas, elle renvoie une erreur 503 (« réessaie dans 30 s ») ;
- les défis ont des tests cachés : à chaque vérification, la fonction tire ~15 entrées au hasard (dans les règles de l'énoncé) et compare la réponse du joueur à celle de la solution officielle, compilée à côté. Un code qui recopie les réponses des tests visibles ne compte pas ;
- le Bug du jour réparé à temps rapporte 20 XP au classement (30 en moins d'une minute), une fois par jour, et le golf 15 XP par semaine ; ils vont dans `validations` (`bug:AAAA-MM-JJ`, `golf:<semaine>`) ;
- Fantôme du n°1 : `defi_records()` rend le meilleur temps vérifié de chaque défi (pseudo et temps, parmi les inscrits au classement) ;
- Défis de la communauté : la fonction `verify` (action `propose`) vérifie qu'un défi proposé tient debout (la solution passe ses tests, le code de départ non, rien d'interdit) et l'ajoute à `community_defis` avec le statut `pending` (3 en attente au plus par joueur). **C'est toi qui publies** : dans Table Editor → `community_defis`, relis le titre, l'énoncé, le code et la solution, puis passe `status` à `approved` (ou `rejected`). En SQL : `update public.community_defis set status = 'approved' where id = 12;`. Le site lit les défis publiés par `community_list(lng)`, jamais la solution ;
- Page d'admin (`#/admin`, lien dans ton profil) : chiffres du site, relecture des défis proposés (publier, refuser, modifier, vérifier sur le Playground, « Corriger avec l'IA » avec ta propre clé Claude, ChatGPT ou Gemini, appelée depuis ton navigateur et jamais enregistrée côté serveur) et gestion des comptes (classement, pseudo, XP, blocage, suppression). Seuls les comptes de la table `admins` y ont accès : chaque fonction `admin_*` le vérifie dans la base. Le premier lancement du schéma y met le compte « Mathildeuh » ; pour ajouter quelqu'un : `insert into public.admins (user_id) select user_id from public.profiles where pseudo = 'Pseudo';`.
- Notification à chaque défi proposé : la fonction `verify` prévient les navigateurs des admins abonnés aux notifications (les mêmes que pour le Bug du jour). Défis de la communauté : réussites vérifiées (`community_solves`), un vote par joueur après l'avoir réussi (`community_votes`), 50 XP à l'auteur tant que son défi est publié (`comm:<id>` dans `validations`). Duels en direct (`#/duel`, table `duels`) : la fonction `verify` désigne le gagnant, sans XP.
- Signalements (`community_reports`, bouton « Signaler ce défi », 10 par jour et par compte) : traités dans la section Signalements de la page admin. Bloquer un compte le retire aussi du classement. Tâche planifiée `rouille-menage` (chaque nuit) : duels de plus d'un jour et signalements de plus d'un an effacés.
- Golf Rust : `golf_entries` garde le code le plus court de chaque joueur par semaine (contrainte vérifiée par la fonction) ; `golf_board` rend le classement, et le code des autres seulement pour une semaine finie ;
- les saisons : `season_board` donne le classement du mois par ligue (Bronze, Rouille, Acier) à partir des réussites datées du mois ; le 1er, la tâche planifiée `rouille-saisons` lance `close_season()` (3 premiers montent, 3 derniers descendent, table `leagues`) ;
- pour le Bug du jour, pareil (table `bug_runs`, une partie par jour et par compte, effacée au bout de 60 jours) : la fonction `bug_leaderboard` donne le classement du jour, sans XP. Le nombre de compilations, lui, reste dans le navigateur ;
- à XP égale, le premier arrivé passe devant (`xp_at`, à la microseconde) ;
- au plus 30 vérifications par minute et par compte.

Les quiz ne comptent pas au classement : leurs réponses sont dans la page. Comme les solutions sont publiques (dépôt, bouton « Solution »), on peut toujours recopier une solution : la fonction rend la triche fastidieuse, pas impossible.

**Déploiement (une fois, puis à chaque changement de la fonction) :**

1. Ré-exécute tout `supabase/schema.sql` dans le **SQL Editor** (tables `validations`, `defi_starts`, `bug_runs`, `verify_calls`, droits du profil). L'XP déjà affichée au classement repart de zéro : elle venait des navigateurs.
2. Dans **Edge Functions → Deploy a new function → Via Editor** : nomme-la `verify`, colle le contenu de `supabase/functions/verify/index.ts`, puis **Deploy**. Garde l'option **Verify JWT** activée.
   Avec la CLI Supabase, c'est `supabase functions deploy verify`.
3. Facultatif, dans **Edge Functions → Secrets** :
   - `SITE_URL` si le site n'est pas à `https://mathildeuh.github.io/rouille-academy/` ;
   - `ALLOWED_ORIGINS` pour accepter d'autres origines (séparées par des virgules), par exemple `https://mathildeuh.github.io,http://127.0.0.1:8099` pour tester en local.

La fonction utilise la clé de service que Supabase lui fournit sur ses propres serveurs : elle ne passe ni par le dépôt, ni par le navigateur, et tu n'as rien à copier.

Une fois la fonction en place, chacun peut faire compter ses réussites passées depuis la page du classement (bouton « Faire compter mes réussites passées ») : le site renvoie le code gardé dans ce navigateur, exercice par exercice. Les réussites faites dans VS Code ou en ligne de commande ne comptent qu'une fois refaites sur le site.

### Notifications push

Un joueur connecté peut demander une notification chaque jour (profil, ou fin du Bug du jour), à l'heure choisie. Le rappel ne part que si le Bug du jour n'est pas encore joué ce jour-là, au plus une fois par jour. Sur iPhone, il faut d'abord ajouter le site à l'écran d'accueil.

1. Génère une paire de clés : `npx web-push generate-vapid-keys`.
2. Mets-les en secrets : `supabase secrets set VAPID_PUBLIC_KEY=… VAPID_PRIVATE_KEY=…`.
3. Déploie la fonction, sans vérification de jeton (la tâche horaire l'appelle sans compte ; un appel en trop n'envoie rien de plus) : `supabase functions deploy push --no-verify-jwt`.
4. Ré-exécute `supabase/schema.sql` (table `push_subs`), puis programme l'appel horaire dans le **SQL Editor**, en remplaçant `<ref>` par l'identifiant du projet :

```sql
create extension if not exists pg_net;
select cron.schedule('rouille-push', '0 * * * *', $$select net.http_post(url := 'https://<ref>.supabase.co/functions/v1/push', body := '{"action":"tick"}'::jsonb, headers := '{"Content-Type":"application/json"}'::jsonb)$$);
```

## Sécurité

- **Aucun secret dans le dépôt.** Seules l'URL du projet et la clé « anon » sont publiques. Les secrets OAuth de GitHub et Discord restent dans Supabase. La clé `service_role` n'est jamais dans le dépôt ni dans le navigateur : seule la fonction `verify` s'en sert, sur les serveurs de Supabase.
- **Chacun ne voit que sa ligne.** Les règles RLS de `supabase/schema.sql` limitent la lecture et l'écriture à `auth.uid() = user_id`.
- **Connexion PKCE**, sur le site comme dans VS Code. Le code renvoyé par le navigateur ne sert à rien sans un vérificateur aléatoire qui ne quitte jamais l'éditeur. VS Code refuse tout retour qu'il n'a pas demandé, ou demandé il y a plus de 10 minutes.
- **Jetons dans le trousseau du système.** VS Code range le jeton de renouvellement dans le stockage sécurisé de l'OS (SecretStorage), jamais dans un fichier ni dans `.rouille/`. Le jeton d'accès reste en mémoire. « Se déconnecter » révoque la session chez Supabase et efface le jeton.
- **HTTPS obligatoire** pour parler à Supabase.
- **Données vérifiées.** Avant d'écrire dans `.rouille/progress.json`, l'extension garde seulement les exercices, quiz et défis qui existent dans le cours, avec des nombres et des dates valides.

## Bon à savoir

- Sur l'offre gratuite, Supabase met un projet en pause après une semaine sans aucune activité. Un clic dans le tableau de bord le réveille.
- Les indices et solutions consultés restent locaux (ils ne sont pas synchronisés).
- Les données gardées : l'identifiant du compte, le nom et l'avatar fournis par GitHub ou Discord, le pseudo choisi et un objet JSON de progression (256 Ko maximum).
- **Pseudo.** À la première connexion, le site propose de choisir un pseudo (3 à 20 caractères : lettres sans accent, chiffres, `-` et `_`), prérempli avec le nom GitHub ou Discord. Il est unique sans tenir compte des majuscules et se change depuis **Mon profil**. Personne ne peut lire le pseudo des autres. VS Code l'affiche aussi.
- **Supprimer son compte.** Dans **Mon profil → Supprimer mon compte**, après avoir retapé son pseudo. La fonction SQL `delete_my_account()` n'efface que la personne connectée ; sa progression et son profil partent avec (`on delete cascade`), et le navigateur est vidé. L'autorisation donnée à l'application reste visible dans les réglages GitHub ou Discord, d'où on peut la retirer.
- Un compte peut aussi être supprimé à la main dans **Authentication → Users**.
- **Comptes inactifs (RGPD).** Une tâche planifiée (`pg_cron`, tous les jours à 3 h 17 UTC) supprime les comptes sans aucune activité depuis 2 ans : ni connexion, ni synchronisation, ni changement de pseudo. La durée se règle dans `delete_inactive_accounts()` (`interval '2 years'`). Pour voir la tâche et ses exécutions : **Integrations → Cron** dans Supabase. Le site prévient les visiteurs dans la fenêtre de connexion et dans **Mon profil**.
- **Projet déjà en place ?** Ré-exécute tout `supabase/schema.sql` dans le SQL Editor : il ne casse rien et ajoute ce qui manque (pseudos, suppression de compte).

## Mettre à jour supabase-js

Le site ne charge aucun module à la volée : `site/vendor/supabase-js-<version>.js` est le fichier `dist/umd/supabase.js` du paquet npm officiel, copié tel quel, et `app.js` (constante `SUPABASE_JS`) donne son empreinte SHA-384, que le navigateur vérifie avant de l'exécuter.

1. `npm pack @supabase/supabase-js@<version>` dans un dossier temporaire, puis extraire l'archive.
2. Copier `package/dist/umd/supabase.js` vers `site/vendor/supabase-js-<version>.js` (et supprimer l'ancien).
3. Calculer l'empreinte : `node -e "console.log('sha384-'+require('crypto').createHash('sha384').update(require('fs').readFileSync(process.argv[1])).digest('base64'))" site/vendor/supabase-js-<version>.js`
4. Mettre le nom du fichier et l'empreinte dans `SUPABASE_JS` (site/app.js). `node site/test/security.js` vérifie que les deux correspondent.
