# Production deployment on Cloudflare

The server runs as one Cloudflare Worker with one D1 database. Cloudflare Access does the login with Google, before a
request reaches the Worker.

Two things must be true before someone gets in. They have logged in through Access, and an admin has added their address
to the users. The Worker checks both on every request, so without Access it refuses everyone.

The server runs at `cd.sedlakovi.org`, where Access refuses anyone without a login. `wrangler.production.toml` already
has that address and database. Steps marked *unconfirmed* come only from documentation.

## What to know first

- **The first admin** is `sedlak@flih.cz`, added by the migration `0005_users.sql`. Everyone else is added on the debug
  page **Users**.
- **Players** use the game tools and see only their own campaigns. **Admins** also see the debug pages, which show the
  campaigns of everyone.
- **The books are fixed.** The guide and the stories come from the migration `0004_content.sql`. Later edits in `content`
  do not reach production. Tools and the server's instructions do, because they are part of the code.
- **No full export.** D1 cannot export a database with a full-text index, and ours has one. See [Back up](#back-up).

## What you need

- A Cloudflare account with a domain on it. This guide uses `cd.sedlakovi.org`.
- The Workers Paid plan, from [5 USD a month](https://developers.cloudflare.com/workers/platform/pricing/). The free plan
  allows [10 ms of processor time per request](https://developers.cloudflare.com/workers/platform/limits/#cpu-time). We
  have not measured whether that is enough. Paid also keeps 30 days of database history instead of 7.
- [Zero Trust](https://developers.cloudflare.com/cloudflare-one/setup/) turned on in that account. It contains Access.
- A Google account, to create the login app.
- Node.js and Rust on your computer. The Nix shell does not have the tools for the Worker.

```bash
rustup target add wasm32-unknown-unknown
```

```bash
cargo install worker-build
```

Run all later commands in `crates/worker`. Each names the production configuration, `wrangler.production.toml`. Without
it, Wrangler uses the one for local trials.

```bash
npx wrangler login
```

## First deployment

### 1. Create the database

`weur` is Western Europe. `npx wrangler d1 create --help` lists the other locations.

```bash
npx wrangler d1 create cars-and-dragons --location weur
```

Put the printed ID in `database_id` in `wrangler.production.toml` and commit it. It is not a secret. If Wrangler offers to
edit the configuration for you, decline.

### 2. Fill the database

```bash
npx wrangler d1 migrations apply cars-and-dragons --remote -c wrangler.production.toml
```

*Unconfirmed:* Wrangler sends each migration in a single request, and `0004_content.sql` is 6 MB. If Cloudflare refuses
that one, load it as a file instead:

```bash
npx wrangler d1 execute cars-and-dragons --remote -c wrangler.production.toml --file ../core/migrations/0004_content.sql
```

Only if that succeeded, record it as applied:

```bash
npx wrangler d1 execute cars-and-dragons --remote -c wrangler.production.toml --command "INSERT INTO d1_migrations (name) VALUES ('0004_content.sql')"
```

Either way, check that the books are there. There should be 1484 pages in all.

```bash
npx wrangler d1 execute cars-and-dragons --remote -c wrangler.production.toml --command "SELECT scope, count(*) AS pages FROM pages GROUP BY scope"
```

### 3. Upload the Worker without an address

`wrangler.production.toml` turns off the `workers.dev` address and the previews, so nobody can reach the
Worker yet. For a new deployment, first comment out `[[routes]]` there.

```bash
npx wrangler deploy -c wrangler.production.toml
```

### 4. Set up the Google login

1. Follow Cloudflare's steps to [add Google as an identity
   provider](https://developers.cloudflare.com/cloudflare-one/integrations/identity-providers/google/). You create an
   OAuth client in the Google Cloud console and enter its ID and secret in Zero Trust.
2. Leave the Google app in testing mode and add every player who will log in as a test user.
3. In Zero Trust, create a reusable Access policy with the action **Allow**, which includes the **email addresses** of the
   same people. Start with the first admin.

Each new person is then added in three places: as a test user, in this policy, and on the page **Users**. To need only the
last one, publish the Google app and let the policy allow everyone who logs in with Google. Then only the Worker's own
check keeps strangers out.

### 5. Put the Worker behind Access

1. In the Cloudflare dashboard open **Workers & Pages**, the Worker `cars-and-dragons`, then the **Access** tab.
2. Select **Protect this Worker behind Access**, then **All traffic**, and choose the policy from the previous step.
3. In **Zero Trust > Access controls > Applications**, edit the application this created. Allow only Google as the login
   method.
4. In its advanced settings turn on [**Managed
   OAuth**](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/http-apps/managed-oauth/). This
   lets Claude log in, which cannot use the ordinary login page.
5. Under **Allowed redirect URIs** add `https://claude.ai/api/mcp/auth_callback`. For Claude Code also allow localhost
   and loopback clients.
6. Set a short access token lifetime, such as 15 minutes, and a grant session of two weeks. Players then log in every two
   weeks, and someone you remove loses access within minutes.

*Unconfirmed:* Cloudflare documents Managed OAuth for self-hosted applications, and protecting a Worker creates one, but
does not show the two together. If the setting is missing, create a self-hosted application for the address
`cd.sedlakovi.org` with the same policy, and turn it on there.

### 6. Give it an address

Put `[[routes]]` back in `wrangler.production.toml` with your domain, and deploy again.

```bash
npx wrangler deploy -c wrangler.production.toml
```

### 7. Check that strangers are kept out

```bash
curl -i -X POST https://cd.sedlakovi.org/mcp -H 'Content-Type: application/json' -d '{"jsonrpc":"2.0","id":1,"method":"tools/list"}'
```

The answer must be `401` with a `WWW-Authenticate` header. If it is
`403` with "Log in through Cloudflare Access first", the Worker is safe but Access does not protect it, so go back to step
5.

### 8. Connect Claude

Add `https://cd.sedlakovi.org/mcp` as a [custom
connector](https://claude.com/docs/connectors/custom/add-unlisted.md). On Team and Enterprise plans an owner adds it for
the organization. For Claude Code:

```bash
claude mcp add --transport http dungeon-master https://cd.sedlakovi.org/mcp
```

Log in with Google, then ask Claude to start a game. It should offer the stories.

Open `https://cd.sedlakovi.org/` in a browser. The first admin sees the debug pages and adds the others under **Users**.
Then try an account that is not there, which must be refused. Every page has a **Log out** button to change accounts.

### 9. Turn on the contradiction check, if you want it

This sends saved pages to the decision model Jev, run by TypeSafe. Without the key everything else works the same. The
command asks for the key and deploys at once. The debug page **Checks** then says that the server has a key, and lists
every answer.

```bash
npx wrangler secret put TYPESAFE_API_KEY -c wrangler.production.toml
```

## Deploy a new version

1. Deploy only a commit whose CI is green, and not in the middle of a game.
2. If there are new migrations, note the database's current bookmark, so that you can come back to it:

   ```bash
   npx wrangler d1 time-travel info cars-and-dragons -c wrangler.production.toml
   ```

3. Apply the migrations, then deploy. The old code runs for a moment on the new database, so a migration should only add
   things.

   ```bash
   npx wrangler d1 migrations apply cars-and-dragons --remote -c wrangler.production.toml
   ```

   ```bash
   npx wrangler deploy -c wrangler.production.toml
   ```

4. Repeat the check from step 7, then open a campaign in Claude.

New content needs a migration of its own. If pages were edited in production, it also needs a three-way merge, which does
not exist yet. Never change a migration that has been applied: Wrangler goes by its name and would skip it.

## Go back

**The code.** This returns to the previous version and leaves the database as it is.

```bash
npx wrangler rollback -c wrangler.production.toml
```

**The database.** This overwrites the whole database, so everything played since then is lost, in every campaign. It
prints a bookmark for undoing it.

```bash
npx wrangler d1 time-travel restore cars-and-dragons -c wrangler.production.toml --bookmark=BOOKMARK
```

Instead of a bookmark you can give a time, such as `--timestamp=2027-01-15T20:00:00Z`.

## Back up

D1 can [go back to any minute](https://developers.cloudflare.com/d1/reference/time-travel/) of the last 30 days on the
paid plan, and you need not set anything up. This does not help if the database or the account is deleted.

For a copy of your own, save the tables `users`, `campaigns`, `pages`, `links`, `wiki_log` and `call_log` one by one. The search
index is not needed, since it can be built from the pages. There is no script yet that restores such a copy.

```bash
npx wrangler d1 execute cars-and-dragons --remote -c wrangler.production.toml --json --command "SELECT * FROM pages" > pages.json
```

## Look inside

Admins see the campaigns, every call and change, and the answers of Jev in the debug pages at `https://cd.sedlakovi.org/`.

Errors and requests as they happen:

```bash
npx wrangler tail -c wrangler.production.toml
```

Older ones are in the dashboard, in the Worker's **Observability** tab.

If no admin can log in any more, add one by hand, with the address in lower case:

```bash
npx wrangler d1 execute cars-and-dragons --remote -c wrangler.production.toml --command "INSERT INTO users (email, role, added) VALUES ('someone@example.com', 'admin', '2027-01-01T00:00:00Z')"
```

## When something is wrong

| What you see | What to check |
| --- | --- |
| Claude cannot connect or log in | Managed OAuth is on and the redirect address from step 5 is allowed. `https://cd.sedlakovi.org/.well-known/oauth-authorization-server` must answer without a login. |
| Google refuses the login | The person is a test user of the Google app. |
| Access refuses after the login | The person's address is in the policy. |
| `403`, "may not use this server" | An admin has added the address that the message names, under **Users**. |
| `403`, "Log in through Cloudflare Access first" | Access protects the Worker for all traffic, see step 5. |
| `403`, "came from another website" | For forms, the page was opened at the same address that the Worker sees. For tools, the client sends JSON. |
| Claude gets `404` or `405` | The address ends with `/mcp`. |
| Error 1102 | The request used too much processor time, which is likely only on the free plan. |
| "no such table" | The migrations were applied with `--remote` and the production configuration. |

To close the server at once, remove its domain under **Settings > Domains & Routes**. The data stays. Also comment out
`[[routes]]`, or the next deployment puts the domain back.
