#!/bin/sh
# Entry point for the app container: prepare the project, then run the server, queue
# worker and scheduler, restarting them when a file changes.
set -e

if [ ! -f .env ]; then
    cp .env.example .env
    laravel key:generate
fi

# The seeder does nothing once there are users.
laravel migrate --force --seed

# Polling, because file change events don't cross bind mounts on Windows.
watch() {
    watchexec --poll 500ms --restart --stop-signal SIGTERM \
        --watch src --watch database --watch Cargo.toml --watch Cargo.lock --watch .env \
        -- "$@"
}

watch cargo run --quiet -- queue:work &
watch cargo run --quiet -- schedule:work &
watch cargo run
