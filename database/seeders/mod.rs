use laravel::db::seeder;

/// The site's content comes from the initial content migration and the admin account from `admin:user`,
/// so there is nothing to seed by default.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    Ok(())
}
