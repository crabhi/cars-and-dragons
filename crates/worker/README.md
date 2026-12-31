# Cloudflare Workers trial

Shows that the core runs unchanged on Workers with D1. It has no login and does not load the guide or the stories,
so run it locally only and never deploy it.

```bash
cargo install worker-build
```

```bash
npx wrangler d1 migrations apply dungeon-master --local
```

```bash
npx wrangler dev
```
