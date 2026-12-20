use laravel::schedule::{self, Schedule};

use crate::models::{ErrorLog, PersonalAccessToken};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(PersonalAccessToken::prune_expired).daily();
    schedule.call(ErrorLog::prune).daily();
    // Failed jobs keep their payloads, which can hold personal data...
    schedule.command("queue:flush --hours=168").daily();
}
