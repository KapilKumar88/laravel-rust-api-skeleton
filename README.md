# Task API

A JSON API for personal task management with file attachments, built with
[Laravel for Rust](https://laravel.com/rust/docs) and PostgreSQL. Any front end can consume it.
See [docs/SPEC.md](docs/SPEC.md) for the endpoints and their rules.

## Running with Docker

The only requirement is Docker.

```shell
docker compose up --build
```

The first start takes several minutes while Rust compiles.

| Service | Address |
| --- | --- |
| API | http://localhost:8000/api/v1 |
| Health check | http://localhost:8000/up |
| PostgreSQL | `127.0.0.1:5432` (database and user `laravel`, password `secret`) |
| Mailpit inbox | http://localhost:8025 |

Run commands inside the app container:

```shell
docker compose exec app cargo test
docker compose exec app laravel route:list
```

This setup is for local development only: debug mode is on and the credentials are public.
