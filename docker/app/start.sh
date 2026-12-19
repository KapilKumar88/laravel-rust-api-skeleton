#!/bin/sh
# Entry point for the app container: prepare the project, then run the dev servers.
set -e

# Reinstall only when the lock file changes.
if ! cmp -s package-lock.json node_modules/.installed-lock; then
    npm ci
    cp package-lock.json node_modules/.installed-lock
fi

if [ ! -f .env ]; then
    cp .env.example .env
    laravel key:generate
fi

laravel migrate --force

exec laravel dev
