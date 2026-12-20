# API specification

A REST API for personal task management with file attachments, for any front end to consume.
Ported from the Laravel PHP API Skeleton. JSON only: no React, Inertia or home page.
PostgreSQL replaces MySQL.

Base path `/api/v1`. Protected endpoints need `Authorization: Bearer <token>`.

| Method | Path | Auth | Purpose | Success |
|---|---|---|---|---|
| POST | `/register` | No | Register | 201 |
| POST | `/login` | No | Get a token | 200 |
| GET | `/forgot-password?email=` | No | Request a reset link | 200 |
| POST | `/reset-password` | No | Set a new password | 200 |
| GET | `/user` | Yes | Profile | 200 |
| GET | `/logout` | Yes | Revoke the current token | 200 |
| GET | `/task` | Yes | List tasks | 200 |
| POST | `/task` | Yes | Create a task | 201 |
| GET | `/task/{id}` | Yes | Show a task | 200 |
| PUT, PATCH | `/task/{id}` | Yes | Update a task | 200 |
| DELETE | `/task/{id}` | Yes | Delete a task | 200 |

## Responses

Handlers answer `{ "success", "message", "data", "meta" }`, omitting `data` and `meta` when
empty. Authentication, validation and rate limit errors use the framework shape
`{ "message", "errors" }`. Server errors answer
`{ "success": false, "message": "Internal server error.", "error_id" }` and are recorded in
`error_logs` (in the log if that fails).

401 missing, invalid or expired token, or wrong credentials. 404 the task doesn't exist or
belongs to someone else. 422 validation. 429 rate limit.

## Rate limits

All API routes: 60 a minute, by user ID, or IP for guests. Login: 5 a minute by email and IP.
Password reset submission: 5 a minute by IP. Reset email: 1 per 60 seconds per account.

A successful login clears its count. On protected routes, 60 rejected tokens a minute from one IP
get 429 before any further token is looked up.

## Authentication

- Register: `name` required, max 255, letters, numbers, dashes and underscores (no spaces);
  `email` required, max 255, valid with a DNS MX record (skipped in tests), unique; `password`
  required, at least 8 characters. Returns the user, not a token.
- Login: every login creates a new token. Unknown email and wrong password give the same 401.
- Tokens last 30 days (`API_TOKEN_EXPIRATION`, in minutes). Logout revokes only the token used.

## Password reset

`GET /forgot-password?email=` always answers 200 with the same message and sends the email
after responding, so neither content nor timing reveals whether the account exists. The emailed
link points at the front end: `{FRONTEND_URL}/reset-password/{token}?email=...`. The front end
posts `token`, `email`, `password` (at least 8) and `password_confirmation` to
`POST /reset-password`. Success deletes all of the user's API tokens. Tokens expire after 60
minutes. An unknown email is reported the same way as a bad token.

## Tasks

Every operation is limited to the signed-in user's tasks.

| Field | Create | Update |
|---|---|---|
| `title` | Required, max 255, letters, numbers, dashes, underscores | Optional, same rules, not null |
| `description` | Required, string, max 255 | Optional, same rules, not null |
| `status` | Optional, defaults to open | Optional |
| `files[]` | Optional | Optional, adds to existing |

`status` accepts `open`, `in_progress`, `close` in either case and is returned as `OPEN`,
`IN_PROGRESS`, `CLOSE`.

The task object has `id`, `user_id`, `title`, `description`, `status`, `created_at`,
`updated_at` and `file_url` (an array).

- List: 15 per page, ordered by ID, `?page=`. `meta` has `current_page`, `last_page`,
  `per_page`, `total`.
- Create returns the task. Update returns a message only.
- Delete removes the task, its attachment records and its files.

## Attachments

Up to 5 files a request, 2 MB each: jpg, jpeg, png, gif, pdf, doc, docx, csv, xls, xlsx, txt.
A file's contents must match its extension. A task holds up to 20 files
(`MAX_FILES_PER_TASK`) and a user up to 100 MB (`MAX_UPLOAD_BYTES_PER_USER`); going over answers
422 on `files`.

Sent as `multipart/form-data`, stored on the private `local` disk under `task-{id}/`. `file_url`
holds signed download links valid for 30 minutes. The original name, MIME type, extension and size are
saved but not returned.

## Data

`users` 1 to many `tasks` 1 to many `media`; `users` 1 to many `personal_access_tokens`;
`error_logs`. Seeding creates 20 users (password `password`) and 100 tasks.

## Retention

Expired tokens are pruned daily, as are error logs older than 30 days and failed jobs older than
7 days.

## API documentation

Browsable docs at `/docs` with no access restriction, an OpenAPI 3.0.3 file and a Postman
collection.

## Out of scope

Roles or permissions, email verification, task sharing, search, filtering or sorting, profile
editing, account deletion, attachment removal.
