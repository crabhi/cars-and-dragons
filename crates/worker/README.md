# Cloudflare Workers trial

Shows that the core runs unchanged on Workers with D1. It has no login, so run it locally only and never deploy it.

```bash
cargo install worker-build
```

```bash
npx wrangler d1 migrations apply dungeon-master --local
```

```bash
npx wrangler dev
```

The guide and the stories come in as one more migration, generated from `content`. It is 6 MB and changes with every edit,
so it is committed only with the first release. Until then a test checks that it gives the same books as the standalone
server's import. To try it locally:

```bash
cargo run -p dm-server -- --sql > crates/core/migrations/0004_content.sql
```

To check saved pages for contradictions, set the secret `TYPESAFE_API_KEY`.
