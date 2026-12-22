# Web Admin UI

React + TypeScript + Vite + Tailwind CSS + shadcn/ui frontend for the admin console.

## Commands

```bash
pnpm install                 # Install dependencies
pnpm dev                     # Start dev server (proxies /api and /health to 127.0.0.1:3000)
pnpm build                   # Type-check and build into dist/
pnpm lint                    # Run ESLint
```

Set `VITE_API_PROXY_TARGET` to point the dev proxy at a different backend address.

For production, run `pnpm build` before building the Rust binary: `web/dist/` is embedded into the executable via `rust-embed`.
