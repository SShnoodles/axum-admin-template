# Axum + SeaORM + PostgreSQL 后台管理模板

[English](README.md)

基于 Axum、SeaORM 和 PostgreSQL 后端，以及 React + TypeScript + Vite + shadcn/ui 前端的完整后台管理模板。生产环境前端构建产物会直接嵌入 Rust 二进制中。

## 配置说明

使用 TOML 配置文件，根据 `APP_ENV` 环境变量自动加载：

- `APP_ENV=development` (默认) → `config.toml`
- `APP_ENV=production` → `config.production.toml`

## 后台管理前端

前端代码位于 `web/` 目录，需要 Node.js（推荐 24）和 pnpm 11。

### 开发模式

先启动后端服务（默认 `127.0.0.1:3000`），再启动 Vite 开发服务器（已配置将 `/api` 和 `/health` 代理到后端）：

```bash
cd web
pnpm install
pnpm dev
```

如需代理到其他后端地址，可设置环境变量 `VITE_API_PROXY_TARGET`。

### 打包并嵌入后端

`rust-embed` 在编译期将 `web/dist/` 嵌入二进制，因此需要先构建前端再编译 Rust：

```bash
cd web
pnpm install
pnpm build
cd ..
cargo build --release
```

启动二进制后访问 `http://localhost:3000/` 即可打开管理后台。前端路由（如 `/users`、`/login`）会自动回退到内嵌的 `index.html`，而 `/api/*` 和 `/health` 仍由后端接口处理。

### Docker 部署

`Dockerfile` 已包含多阶段构建：先在 Node 阶段打包前端，再将 `web/dist` 交给 Rust 编译嵌入，无需额外手动操作。

## 数据库迁移

启动服务前，请先在 PostgreSQL 数据库中执行 `migrations/` 目录下的 SQL 脚本：

- `migrations/users.sql`
- `migrations/roles.sql`

## 功能模块

- [x] 用户
- [x] 角色
- [ ] 菜单
- [ ] 日志
- [ ] 文档
