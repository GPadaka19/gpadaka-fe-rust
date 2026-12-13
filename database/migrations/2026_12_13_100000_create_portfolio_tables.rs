use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("profiles", |table| {
            table.id();
            table.string("name");
            table.string("role");
            table.string("tagline");
            table.string("location");
            table.string("email");
            table.string("github_url");
            table.string("linkedin_url");
            table.string("resume_url").nullable();
            table.text("about");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("focus_areas", |table| {
            table.id();
            table.string("title");
            table.text("description");
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("experiences", |table| {
            table.id();
            table.string("role");
            table.string("organization");
            table.text("summary");
            table.jsonb("tags").default("[]");
            table.date("started_on");
            table.date("ended_on").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("projects", |table| {
            table.id();
            table.string("slug").unique();
            table.string("name");
            table.text("summary");
            table.jsonb("tags").default("[]");
            table.string("url").nullable();
            table.string("repo_url").nullable();
            table.string("image").nullable();
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("achievements", |table| {
            table.id();
            table.string("title");
            table.date("achieved_on");
            table.timestamps();
        })
        .await
}
