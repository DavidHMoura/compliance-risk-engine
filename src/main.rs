mod engine;
mod models;
mod repository;

use dotenvy::dotenv;
use sqlx::postgres::PgPoolOptions;
use std::env;
use tracing::{error, info, Level};
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    
    dotenv().ok();

    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)
        .expect("FATAL: Failed to initialize telemetry");

    info!("System Boot: Initializing Compliance Risk Engine...");

    let db_url = env::var("DATABASE_URL").expect("FATAL: DATABASE_URL missing in .env");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await?;

    info!("Database connected successfully.");

    info!("Scanning for pending compliance obligations...");
    
    let batch_size = 10;
    let pending_jobs = repository::fetch_pending_obligations(&pool, batch_size).await?;

    if pending_jobs.is_empty() {
        info!("No pending jobs found. Engine going into standby mode.");
        return Ok(());
    }

    info!("Found {} pending extraction job(s). Engaging worker threads...", pending_jobs.len());

    for job in pending_jobs {
        info!("Processing Job: [{}] for Tax ID: {}", job.obligation_type, job.tax_id);

        let tax_id_clone = job.tax_id.clone();
        
        let extraction_result = tokio::task::spawn_blocking(move || {
            engine::scraper::run_extraction_cycle(&tax_id_clone)
        })
        .await?;

        match extraction_result {
            Ok(_) => {
                info!("Extraction routine completed for Tax ID: {}. Updating state to ACTIVE.", job.tax_id);
                repository::update_obligation_status(&pool, job.obligation_id, "COMPLETED_OR_BLOCKED").await?;
            }
            Err(e) => {
                error!("Extraction failed structurally for Tax ID: {}. Reason: {:#?}", job.tax_id, e);
                repository::update_obligation_status(&pool, job.obligation_id, "WAF_INTERCEPTED").await?;
            }
        }
    }

    info!("All jobs in the current batch have been processed. Cycle finished.");
    Ok(())
}