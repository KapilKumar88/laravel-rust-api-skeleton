# Task API

![Status: completed](https://img.shields.io/badge/status-completed-brightgreen)

A JSON API for personal task management with file attachments, built with
[Laravel for Rust](https://laravel.com/rust/docs) and PostgreSQL. Any front end can consume it.
See [docs/SPEC.md](docs/SPEC.md) for the endpoints and their rules.

## Running with Docker

The only requirement is Docker.

```shell
docker compose up --build
```

The first start takes several minutes while Rust compiles. It migrates the database and seeds an
empty one with 20 users and 100 tasks. To try the API, log in as `test@example.com` with the
password `password`.

| Service | Address |
| --- | --- |
| API | http://localhost:8000/api/v1 |
| API docs | http://localhost:8000/docs |
| Health check | http://localhost:8000/up |
| PostgreSQL | `127.0.0.1:5432` (database and user `laravel`, password `secret`) |
| Mailpit inbox | http://localhost:8025 |

Run commands inside the app container:

```shell
docker compose exec app cargo test
docker compose exec app laravel route:list
```

If code changes seem to have no effect, the Docker clock may have drifted ahead of your
computer's. Restart Docker Desktop, or run `docker compose exec app cargo clean -p app`.

This setup is for local development only: debug mode is on and the credentials are public.
