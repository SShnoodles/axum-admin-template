# Axum + SeaORM + PostgreSQL Admin Template

[中文文档](README.zh-CN.md)

A full-stack Rust web admin template using Axum, SeaORM, and PostgreSQL on the backend, and React + TypeScript + Vite + shadcn/ui on the frontend. The production frontend bundle is embedded directly into the Rust binary.

## Configuration

Uses TOML configuration files, automatically loaded based on the `APP_ENV` environment variable:

- `APP_ENV=development` (default) → `config.toml`
- `APP_ENV=production` → `config.production.toml`

## Web Admin UI

Frontend lives in `web/` and requires Node.js (24 recommended) and pnpm 11.

### Development mode

Start the backend first (default `127.0.0.1:3000`), then run the Vite dev server which proxies `/api` and `/health` to it:

```bash
cd web
pnpm install
pnpm dev
```

To point the dev proxy at another backend address, set `VITE_API_PROXY_TARGET`.

### Build and embed into the backend

Build the frontend before compiling Rust, because `rust-embed` embeds `web/dist/` into the binary at compile time:

```bash
cd web
pnpm install
pnpm build
cd ..
cargo build --release
```

After starting the binary, open `http://localhost:3000/` for the admin UI. Client-side routes such as `/users` and `/login` fall back to the embedded `index.html`, while `/api/*` and `/health` continue to serve the API.

### Docker

`Dockerfile` builds the frontend in a Node stage and embeds `web/dist` into the release binary automatically.

## Database Migrations

Apply the SQL scripts in `migrations/` to your PostgreSQL database before starting the app:

- `migrations/users.sql`
- `migrations/roles.sql`

## Features

- [x] Users
- [x] Roles
- [ ] Menus
- [ ] Logs
- [ ] Documentation
