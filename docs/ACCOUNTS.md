# GitHub and Discord accounts (online version)

🇫🇷 *Version française : [COMPTES.md](COMPTES.md).*

The online version of the site (GitHub Pages) and the VS Code extension can offer a **GitHub** or **Discord** sign-in. Once signed in, your progress (solved exercises, quizzes, challenge records, days played) is saved in the account and found again on every device: you can do the exercises in VS Code and find your progress on the online site, without running `cargo rouille site`.

As long as nothing is set up, the site works exactly as before: progress stays in the browser and the "Sign in" button doesn't show.

The installed version (`cargo rouille site`) doesn't need any of this: its progress lives in the `.rouille/` folder, shared by the terminal, the local site and VS Code.

## How it works

- The site is static, so sign-in and saving go through [Supabase](https://supabase.com) (the free plan is enough).
- `site/config.js` holds the project URL and its public "anon" key. That key is meant to be public: each person can only read and write their own row, thanks to the RLS rules in [`supabase/schema.sql`](../supabase/schema.sql).
- On sign-in, the browser's progress and the account's progress are **merged**: nothing is lost (best XP, best quiz score, best challenge time, union of the days played). After that, each change is sent about one second later.

## Setup (once, about 15 minutes)

### 1. Create the Supabase project

1. Create an account on [supabase.com](https://supabase.com), then a project (a European region is recommended).
2. In **Project Settings → API** (or **Data API**), note:
   - the **Project URL** (`https://xxxx.supabase.co`);
   - the **anon / publishable** key. Never the `service_role` / secret key!
3. In the **SQL Editor**, paste the content of `supabase/schema.sql` and run it.
4. In **Authentication → URL Configuration**:
   - **Site URL**: `https://mathildeuh.github.io/rouille-academy/`
   - **Redirect URLs**: add the same address, then the way back to VS Code:
     - `vscode://rouille-academy.rouille-academy/auth`
     - if needed, the same address for other editors: `vscode-insiders://…`, `cursor://…`, `vscodium://…`
     - `http://127.0.0.1:8099/` if you want to test the site locally.

Supabase's OAuth callback address, needed for the next two steps, is:
`https://xxxx.supabase.co/auth/v1/callback`

### 2. GitHub sign-in

1. Go to GitHub → **Settings → Developer settings → OAuth Apps → New OAuth App**.
2. Fill in:
   - Homepage URL: `https://mathildeuh.github.io/rouille-academy/`
   - Authorization callback URL: `https://xxxx.supabase.co/auth/v1/callback`
3. Copy the **Client ID** and generate a **Client secret**.
4. In Supabase, under **Authentication → Sign In / Providers → GitHub**, enable the provider and paste both values.

### 3. Discord sign-in

1. Go to the [Discord Developer Portal](https://discord.com/developers/applications) → **New Application**.
2. In **OAuth2 → Redirects**, add `https://xxxx.supabase.co/auth/v1/callback`.
3. Copy the **Client ID** and the **Client Secret** (Reset Secret button).
4. In Supabase, under **Authentication → Sign In / Providers → Discord**, enable the provider and paste both values.

### 4. Connect the site

Either:

- **Recommended:** on GitHub, in **Settings → Secrets and variables → Actions → Variables**, create two repository variables, `SUPABASE_URL` and `SUPABASE_ANON_KEY`. On every deployment, CI writes them into `config.js`. Then re-run the workflow, or push a commit.
- Or fill in `site/config.js` directly and commit it.

Reload the site: the **Sign in** button shows up at the top right.

In VS Code, the extension reads the repository's `site/config.js`. If it's empty, it reads the online site's `config.js` (the `siteUrl` address in `site/config.js`). Both options work.

### 5. Signing in from VS Code

1. Reload VS Code (or run `cargo rouille vscode` again to install the new version of the extension).
2. Click **Sign in to sync** in the status bar (or the 👤 icon in the Rouille Academy panel), then choose GitHub or Discord. The Supabase server's name is shown: check it's yours.
3. The browser opens. Accept, then accept opening VS Code.
4. The progress in `.rouille/` and the account's progress are merged, then synced on every solved exercise and every time you come back to VS Code.

If the browser lands on the site instead of going back to VS Code, the address `vscode://rouille-academy.rouille-academy/auth` is missing from Supabase's **Redirect URLs**.

The panel's 🌐 button now offers the online site (synced progress) or the local site.

### 6. Verified leaderboard (`verify` function)

The browser does not set leaderboard XP: anyone can change a web page from their console. The Supabase function [`supabase/functions/verify`](../supabase/functions/verify/index.ts) does:

- each time a signed-in person succeeds, the site sends it the code;
- it adds the **official tests**, read from the published site (never the browser's), rejects the same workarounds as the site (redefined or renamed `assert!`, crate attributes, fake test module, escaping the test harness through `process::exit`, standard output, files or `unsafe`), and has everything tested by the Rust Playground;
- if everything passes, it records the success in `validations`, a table the browser can read but not write. The database recomputes the profile's XP from those successes;
- for challenges, it records the start time itself and measures the time to the millisecond. Under a floor time (a twelfth of the time limit, 15 s at least), it is a copy-paste: the success counts as out of time, with no record;
- it keeps in memory, for an hour, the verdict of every program already tested (by SHA-256 fingerprint): the same code is not sent to the Playground again. If the Playground does not answer, it returns a 503 error ("try again in 30 s");
- challenges have hidden tests: on each check, the function draws ~15 random inputs (within the brief's rules) and compares the player's answer with the official solution, compiled alongside. Code that copies the visible tests' answers does not count;
- a daily bug fixed in time gives 20 leaderboard XP (30 in under a minute), once a day, and golf 15 XP a week; they go into `validations` (`bug:YYYY-MM-DD`, `golf:<week>`);
- Ghost of the #1: `defi_records()` returns the best verified time for each challenge (nickname and time, among players in the leaderboard);
- Community challenges: the `verify` function (action `propose`) checks that a proposed challenge holds up (the solution passes its tests, the starter code does not, nothing forbidden) and adds it to `community_defis` with status `pending` (at most 3 pending per player). **You publish them**: in Table Editor → `community_defis`, read the title, brief, code and solution, then set `status` to `approved` (or `rejected`). In SQL: `update public.community_defis set status = 'approved' where id = 12;`. The site reads published challenges through `community_list(lng)`, never the solution;
- Admin page (`#/admin`, linked from your profile): site figures, review of proposed challenges (publish, reject, edit, check on the Playground, "Fix with AI" with your own Claude, ChatGPT or Gemini key, called from your browser and never stored server-side) and account management (ranking, nickname, XP, blocking, deletion). Only accounts in the `admins` table get in: every `admin_*` function checks it in the database. The first schema run adds the "Mathildeuh" account; to add someone: `insert into public.admins (user_id) select user_id from public.profiles where pseudo = 'Nickname';`.
- A notification for every proposed challenge: the `verify` function alerts admins' browsers subscribed to notifications (the same as for the daily bug). Community challenges: verified solves (`community_solves`), one vote per player after solving (`community_votes`), 50 XP to the author while the challenge is published (`comm:<id>` in `validations`). Live duels (`#/duel`, `duels` table): the `verify` function picks the winner, no XP.
- Reports (`community_reports`, "Report this challenge" button, 10 a day per account): handled in the Reports section of the admin page. Blocking an account also takes it off the leaderboard. Scheduled job `rouille-menage` (nightly): duels older than a day and reports older than a year are deleted.
- Rust golf: `golf_entries` keeps each player's shortest code per week (rule checked by the function); `golf_board` returns the leaderboard, and other players' code only for a finished week;
- seasons: `season_board` gives the month's leaderboard per league (Bronze, Rust, Steel) from the successes dated this month; on the 1st, the scheduled job `rouille-saisons` runs `close_season()` (top 3 move up, bottom 3 move down, table `leagues`);
- the same for the Daily bug (table `bug_runs`, one game per day and per account, deleted after 60 days): the `bug_leaderboard` function gives today's leaderboard, without XP. The number of compiles stays in the browser;
- on equal XP, whoever got there first ranks higher (`xp_at`, to the microsecond);
- at most 30 checks per minute per account.

Quizzes do not count on the leaderboard: their answers are in the page. Since solutions are public (repository, "Solution" button), copying one is still possible: the function makes cheating tedious, not impossible.

**Deployment (once, then whenever the function changes):**

1. Run the whole `supabase/schema.sql` again in the **SQL Editor** (tables `validations`, `defi_starts`, `bug_runs`, `verify_calls`, profile permissions). XP already shown on the leaderboard goes back to zero: it came from browsers.
2. In **Edge Functions → Deploy a new function → Via Editor**: name it `verify`, paste the content of `supabase/functions/verify/index.ts`, then **Deploy**. Keep **Verify JWT** turned on.
   With the Supabase CLI: `supabase functions deploy verify`.
3. Optional, in **Edge Functions → Secrets**:
   - `SITE_URL` if the site is not at `https://mathildeuh.github.io/rouille-academy/`;
   - `ALLOWED_ORIGINS` to accept other origins (comma-separated), for example `https://mathildeuh.github.io,http://127.0.0.1:8099` to test locally.

The function uses the service key that Supabase provides on its own servers: it goes through neither the repository nor the browser, and you have nothing to copy.

Once the function is live, anyone can count their past successes from the leaderboard page ("Count my past successes" button): the site resends the code kept in that browser, exercise by exercise. Successes made in VS Code or on the command line only count once redone on the site.

### Push notifications

A signed-in player can ask for a notification every day (profile, or the end of the daily bug), at the time they choose. It is only sent if the daily bug has not been played yet that day, at most once a day. On iPhone, the site must first be added to the home screen.

1. Generate a key pair: `npx web-push generate-vapid-keys`.
2. Store them as secrets: `supabase secrets set VAPID_PUBLIC_KEY=… VAPID_PRIVATE_KEY=…`.
3. Deploy the function without token checks (the hourly job calls it without an account; an extra call sends nothing more): `supabase functions deploy push --no-verify-jwt`.
4. Re-run `supabase/schema.sql` (table `push_subs`), then schedule the hourly call in the **SQL Editor**, replacing `<ref>` with the project id:

```sql
create extension if not exists pg_net;
select cron.schedule('rouille-push', '0 * * * *', $$select net.http_post(url := 'https://<ref>.supabase.co/functions/v1/push', body := '{"action":"tick"}'::jsonb, headers := '{"Content-Type":"application/json"}'::jsonb)$$);
```

## Security

- **No secret in the repository.** Only the project URL and the "anon" key are public. The GitHub and Discord OAuth secrets stay in Supabase. The `service_role` key is never in the repository or the browser: only the `verify` function uses it, on Supabase's servers.
- **Everyone only sees their own row.** The RLS rules in `supabase/schema.sql` limit reading and writing to `auth.uid() = user_id`.
- **PKCE sign-in**, on the site as in VS Code. The code sent back by the browser is useless without a random verifier that never leaves the editor. VS Code rejects any return it didn't ask for, or asked for more than 10 minutes ago.
- **Tokens in the system keychain.** VS Code keeps the refresh token in the OS's secure storage (SecretStorage), never in a file or in `.rouille/`. The access token stays in memory. "Sign out" revokes the session at Supabase and erases the token.
- **HTTPS required** to talk to Supabase.
- **Checked data.** Before writing to `.rouille/progress.json`, the extension only keeps the exercises, quizzes and challenges that exist in the course, with valid numbers and dates.

## Good to know

- On the free plan, Supabase pauses a project after a week without any activity. One click in the dashboard wakes it up.
- Hints and solutions you looked at stay local (they aren't synced).
- The data kept: the account id, the name and avatar provided by GitHub or Discord, the chosen username and a JSON progress object (256 KB maximum).
- **Username.** On the first sign-in, the site asks you to choose a username (3 to 20 characters: unaccented letters, digits, `-` and `_`), pre-filled with the GitHub or Discord name. It's unique regardless of capitals and can be changed from **My profile**. Nobody can read other people's usernames. VS Code shows it too.
- **Deleting your account.** In **My profile → Delete my account**, after typing your username again. The SQL function `delete_my_account()` only deletes the signed-in person; their progress and profile go with it (`on delete cascade`), and the browser is cleared. The permission given to the app stays visible in your GitHub or Discord settings, where you can revoke it.
- An account can also be deleted by hand in **Authentication → Users**.
- **Inactive accounts (GDPR).** A scheduled job (`pg_cron`, every day at 3:17 UTC) deletes accounts with no activity at all for 2 years: no sign-in, no sync, no username change. The duration is set in `delete_inactive_accounts()` (`interval '2 years'`). To see the job and its runs: **Integrations → Cron** in Supabase. The site warns visitors in the sign-in window and in **My profile**.
- **Project already set up?** Re-run the whole `supabase/schema.sql` in the SQL Editor: it breaks nothing and adds what's missing (usernames, account deletion).

## Updating supabase-js

The site loads no module on the fly: `site/vendor/supabase-js-<version>.js` is the `dist/umd/supabase.js` file from the official npm package, copied as is, and `app.js` (the `SUPABASE_JS` constant) holds its SHA-384 hash, which the browser checks before running it.

1. `npm pack @supabase/supabase-js@<version>` in a temporary folder, then extract the archive.
2. Copy `package/dist/umd/supabase.js` to `site/vendor/supabase-js-<version>.js` (and delete the old one).
3. Compute the hash: `node -e "console.log('sha384-'+require('crypto').createHash('sha384').update(require('fs').readFileSync(process.argv[1])).digest('base64'))" site/vendor/supabase-js-<version>.js`
4. Put the file name and the hash in `SUPABASE_JS` (site/app.js). `node site/test/security.js` checks that they match.
