# Axum + SeaORM + PostgreSQL 用户 CRUD 示例

[English](README.md)

完整的 Rust Web 应用示例，使用 Axum、SeaORM 和 PostgreSQL，支持 Docker 部署。

## 配置说明

使用 TOML 配置文件，根据 `APP_ENV` 环境变量自动加载：

- `APP_ENV=development` (默认) → `config.toml`
- `APP_ENV=production` → `config.production.toml`

## 功能模块

- [x] 用户
- [x] 角色
- [ ] 菜单
- [ ] 日志
- [ ] 文档
