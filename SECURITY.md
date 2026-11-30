# Sécurité

*[English below](#security-policy)*

## Signaler une faille

Merci de ne pas ouvrir de ticket public. Passe par **Security → Report a vulnerability** sur la page GitHub du dépôt : le signalement reste privé jusqu'à sa correction. Décris ce qui se passe, comment le reproduire et ce que ça permet. Tu auras une réponse sous quelques jours.

## Ce qui protège Rouille Academy

**`cargo rouille site` (version locale)**

- Le serveur n'écoute que sur `127.0.0.1`. Il refuse toute requête dont l'en-tête `Host` n'est pas `localhost:<port>` ou `127.0.0.1:<port>` (protection contre le DNS rebinding), ou dont l'`Origin` vient d'un autre site.
- Une requête `POST` doit être en `application/json` : un formulaire d'un autre site ne peut pas lancer cargo.
- Les fichiers servis ne peuvent pas sortir des dossiers `site/` et `course/` (`..`, chemins absolus, lecteurs Windows, octets nuls refusés).
- Les requêtes sont bornées : 8 Kio par ligne, 100 en-têtes, 2 Mo de corps, 15 s d'attente au plus entre deux lectures.
- Chaque réponse porte une CSP stricte, `X-Frame-Options: DENY`, `nosniff` et `Referrer-Policy: no-referrer`.

**Site en ligne**

- Tout texte affiché passe par un échappement HTML. Les liens du markdown n'acceptent que `http(s)`, `#` et les chemins relatifs.
- Une CSP n'autorise que les scripts du site, le client Supabase (copié sur le site, vérifié par son empreinte SHA-384) et le Playground Rust ; les polices sont aussi servies par le site.
- Une progression importée ou venue d'un compte est nettoyée : seulement des niveaux qui existent et des valeurs possibles.
- Le code envoyé au Playground ne peut pas neutraliser les tests (macros d'assertion redéfinies, attributs de crate, module `tests`).

**Comptes (facultatifs)**

- Connexion GitHub ou Discord par Supabase avec PKCE. Seule la clé publique (`sb_publishable_…`) est dans le dépôt.
- Les règles RLS de [`supabase/schema.sql`](supabase/schema.sql) : chaque personne ne lit et n'écrit que sa propre ligne. Les comptes inactifs depuis 2 ans sont supprimés. Voir [docs/COMPTES.md](docs/COMPTES.md).

**Extension VS Code**

- Désactivée dans un dossier non approuvé (*Restricted Mode*). Les commandes passent par `execFile`, sans shell. Les liens `vscode://` sont vérifiés avant usage.

**Tests**

`cargo test -p rouille` (serveur local) et `node site/test/security.js` (site, CSP, absence de secrets) tournent à chaque commit dans la CI.

---

# Security policy

## Reporting a vulnerability

Please don't open a public issue. Use **Security → Report a vulnerability** on the repository's GitHub page: the report stays private until it is fixed. Describe what happens, how to reproduce it and what it allows. You'll get an answer within a few days.

## What protects Rouille Academy

**`cargo rouille site` (local version)**

- The server only listens on `127.0.0.1`. It rejects any request whose `Host` header is not `localhost:<port>` or `127.0.0.1:<port>` (DNS rebinding protection), or whose `Origin` is another site.
- A `POST` request must be `application/json`: a form on another site can't start cargo.
- Served files can't leave the `site/` and `course/` folders (`..`, absolute paths, Windows drives and null bytes are rejected).
- Requests are bounded: 8 KiB per line, 100 headers, 2 MB of body, at most 15 s of waiting between reads.
- Every response carries a strict CSP, `X-Frame-Options: DENY`, `nosniff` and `Referrer-Policy: no-referrer`.

**Online site**

- Every displayed text is HTML-escaped. Markdown links only accept `http(s)`, `#` and relative paths.
- A CSP only allows the site's own scripts, the Supabase client (copied onto the site, checked by its SHA-384 hash) and the Rust Playground; fonts are served by the site too.
- Progress that is imported or comes from an account is cleaned: only existing levels and possible values.
- Code sent to the Playground can't disable the tests (redefined assertion macros, crate attributes, a `tests` module).

**Accounts (optional)**

- GitHub or Discord sign-in through Supabase with PKCE. Only the public key (`sb_publishable_…`) is in the repository.
- The RLS rules in [`supabase/schema.sql`](supabase/schema.sql): each person only reads and writes their own row. Accounts inactive for 2 years are deleted. See [docs/ACCOUNTS.md](docs/ACCOUNTS.md).

**VS Code extension**

- Disabled in an untrusted folder (Restricted Mode). Commands go through `execFile`, with no shell. `vscode://` links are checked before use.

**Tests**

`cargo test -p rouille` (local server) and `node site/test/security.js` (site, CSP, no secrets) run on every commit in CI.
