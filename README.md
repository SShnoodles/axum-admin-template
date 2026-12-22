# Axum + SeaORM + PostgreSQL User CRUD Example

[中文文档](README.zh-CN.md)

A complete Rust web application example using Axum, SeaORM, and PostgreSQL, with Docker support.

## Configuration

Uses TOML configuration files, automatically loaded based on the `APP_ENV` environment variable:

- `APP_ENV=development` (default) → `config.toml`
- `APP_ENV=production` → `config.production.toml`

## Features

- [x] Users
- [x] Roles
- [ ] Menus
- [ ] Logs
- [ ] Documentation
