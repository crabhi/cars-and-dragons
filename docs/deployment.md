# Production deployment on Cloudflare

The server runs as one Cloudflare Worker with one D1 database. Cloudflare Access does the login with Google, before a
request reaches the Worker.

**The Worker has no login of its own.** Until Access protects it, anyone with its address could read and change
everything. So the steps below give it an address last.

Nobody has gone through this guide on a real account yet. The build, the configuration and the migrations were tried with
Wrangler 4.177 on a local database. Steps marked *unconfirmed* come only from documentation.

## What to know first

- **One shared table.** The Worker treats everyone as the same owner. All people you let in see and can change all
  campaigns.
- **No debug pages.** The Worker serves only `/mcp`. Until the debug pages are added, look at the data with SQL, see
  [Look inside](#look-inside).
- **The books are fixed.** The guide and the stories come from the migration `0004_content.sql`. Later edits in `content`
  do not reach production. Tools and the server's instructions do, because they are part of the code.
- **No full export.** D1 cannot export a database with a full-text index, and ours has one. See [Back up](#back-up).

## What you need

- A Cloudflare account with a domain on it. This guide uses `dm.example.com`.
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
npx wrangler d1 create dungeon-master --location weur
```

Put the printed ID in `database_id` in `wrangler.production.toml` and commit it. It is not a secret. If Wrangler offers to
edit the configuration for you, decline.

### 2. Fill the database

```bash
npx wrangler d1 migrations apply dungeon-master --remote -c wrangler.production.toml
```

*Unconfirmed:* Wrangler sends each migration in a single request, and `0004_content.sql` is 6 MB. If Cloudflare refuses
that one, load it as a file instead:

```bash
npx wrangler d1 execute dungeon-master --remote -c wrangler.production.toml --file ../core/migrations/0004_content.sql
```

Only if that succeeded, record it as applied:

```bash
npx wrangler d1 execute dungeon-master --remote -c wrangler.production.toml --command "INSERT INTO d1_migrations (name) VALUES ('0004_content.sql')"
```

Either way, check that the books are there. There should be 1484 pages in all.

```bash
npx wrangler d1 execute dungeon-master --remote -c wrangler.production.toml --command "SELECT scope, count(*) AS pages FROM pages GROUP BY scope"
```

### 3. Upload the Worker without an address

`wrangler.production.toml` turns off the `workers.dev` address and the previews, and its domain is commented out. So
nobody can reach the Worker yet.

```bash
npx wrangler deploy -c wrangler.production.toml
```

### 4. Set up the Google login

1. Follow Cloudflare's steps to [add Google as an identity
   provider](https://developers.cloudflare.com/cloudflare-one/integrations/identity-providers/google/). You create an
   OAuth client in the Google Cloud console and enter its ID and secret in Zero Trust.
2. Leave the Google app in testing mode and add every player who will log in as a test user.
3. In Zero Trust, create a reusable Access policy with the action **Allow**, which includes the **email addresses** of the
   same people. Never allow a whole public domain such as `gmail.com`: that lets in everyone with such an address.

### 5. Put the Worker behind Access

1. In the Cloudflare dashboard open **Workers & Pages**, the Worker `dungeon-master`, then the **Access** tab.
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
`dm.example.com` with the same policy, and turn it on there.

### 6. Give it an address

Uncomment `[[routes]]` in `wrangler.production.toml`, enter your domain, and deploy again.

```bash
npx wrangler deploy -c wrangler.production.toml
```

### 7. Check that strangers are kept out

```bash
curl -i -X POST https://dm.example.com/mcp -H 'Content-Type: application/json' -d '{"jsonrpc":"2.0","id":1,"method":"tools/list"}'
```

The answer must be `401` with a `WWW-Authenticate` header. **If you see a list of tools, the Worker is open to everyone.**
Remove the domain at once under the Worker's **Settings > Domains & Routes**, then go back to step 5.

### 8. Connect Claude

Add `https://dm.example.com/mcp` as a [custom
connector](https://claude.com/docs/connectors/custom/add-unlisted.md). On Team and Enterprise plans an owner adds it for
the organization. For Claude Code:

```bash
claude mcp add --transport http dungeon-master https://dm.example.com/mcp
```

Log in with Google, then ask Claude to start a game. It should offer the stories. Then try an account that is not in the
policy, which must be refused.

### 9. Turn on the contradiction check, if you want it

This sends saved pages to the decision model Jev, run by TypeSafe. Without the key everything else works the same. The
command asks for the key and deploys at once.

```bash
npx wrangler secret put TYPESAFE_API_KEY -c wrangler.production.toml
```

## Deploy a new version

1. Deploy only a commit whose CI is green, and not in the middle of a game.
2. If there are new migrations, note the database's current bookmark, so that you can come back to it:

   ```bash
   npx wrangler d1 time-travel info dungeon-master -c wrangler.production.toml
   ```

3. Apply the migrations, then deploy. The old code runs for a moment on the new database, so a migration should only add
   things.

   ```bash
   npx wrangler d1 migrations apply dungeon-master --remote -c wrangler.production.toml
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
npx wrangler d1 time-travel restore dungeon-master -c wrangler.production.toml --bookmark=BOOKMARK
```

Instead of a bookmark you can give a time, such as `--timestamp=2027-01-15T20:00:00Z`.

## Back up

D1 can [go back to any minute](https://developers.cloudflare.com/d1/reference/time-travel/) of the last 30 days on the
paid plan, and you need not set anything up. This does not help if the database or the account is deleted.

For a copy of your own, save the tables `campaigns`, `pages`, `links`, `wiki_log` and `call_log` one by one. The search
index is not needed, since it can be built from the pages. There is no script yet that restores such a copy.

```bash
npx wrangler d1 execute dungeon-master --remote -c wrangler.production.toml --json --command "SELECT * FROM pages" > pages.json
```

## Look inside

Errors and requests as they happen:

```bash
npx wrangler tail -c wrangler.production.toml
```

Older ones are in the dashboard, in the Worker's **Observability** tab. For the data, use `d1 execute --command` as above
with one of these:

| To see | SQL |
| --- | --- |
| The campaigns | `SELECT id, title, played FROM campaigns ORDER BY played DESC` |
| The last tool calls of a campaign | `SELECT seq, tool, reason, failed FROM call_log WHERE campaign = 'ID' ORDER BY seq DESC LIMIT 20` |
| What Jev said about changes | `SELECT at, scope, slug, verdict FROM wiki_log WHERE verdict IS NOT NULL ORDER BY id DESC LIMIT 20` |

## When something is wrong

| What you see | What to check |
| --- | --- |
| Claude cannot connect or log in | Managed OAuth is on and the redirect address from step 5 is allowed. `https://dm.example.com/.well-known/oauth-authorization-server` must answer without a login. |
| Google refuses the login | The person is a test user of the Google app. |
| Access refuses after the login | The person's address is in the policy. |
| `404` | The address ends with `/mcp`. Opening it in a browser always gives `404`. |
| Error 1102 | The request used too much processor time, which is likely only on the free plan. |
| "no such table" | The migrations were applied with `--remote` and the production configuration. |

To close the server at once, remove its domain under **Settings > Domains & Routes**. The data stays. Also comment out
`[[routes]]`, or the next deployment puts the domain back.
