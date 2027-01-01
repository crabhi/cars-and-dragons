# Cloudflare Workers trial

Shows that the core runs unchanged on Workers with D1. It has no login of its own. To run it in production, behind
Cloudflare Access, follow [the deployment guide](../../docs/deployment.md). The steps below are for trying it locally.

```bash
cargo install worker-build
```

```bash
npx wrangler d1 migrations apply dungeon-master --local
```

```bash
npx wrangler dev
```

The guide and the stories come in with the migration `0004_content.sql`. It holds them as they were when it was written,
and it is not regenerated when `content` changes.

To check saved pages for contradictions, set the secret `TYPESAFE_API_KEY`. The standalone server does the same check when
that is an environment variable.
