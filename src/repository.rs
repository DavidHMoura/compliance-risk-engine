use sqlx::{PgPool, Error};
use uuid::Uuid;
use chrono::Utc;

// ==========================
// Data Transfer Object (DTO)
// ==========================
#[derive(Debug)]
pub struct PendingExtractionJob {
    pub obligation_id: Uuid,
    pub target_company_id: Uuid,
    pub tax_id: String,
    pub obligation_type: String,
}

pub async fn fetch_pending_obligations(
    pool: &PgPool,
    batch_size: i64,
) -> Result<Vec<PendingExtractionJob>, Error> {
    
    let pending_jobs = sqlx::query_as!(
        PendingExtractionJob,
        r#"
        SELECT 
            co.id as obligation_id, 
            tc.id as target_company_id, 
            tc.tax_id, 
            co.obligation_type
        FROM compliance_obligations co
        INNER JOIN target_companies tc ON co.target_company_id = tc.id
        WHERE co.next_verification_due <= $1
          AND tc.is_active = true
        ORDER BY co.next_verification_due ASC
        LIMIT $2
        "#,
        Utc::now(),
        batch_size
    )
    .fetch_all(pool)
    .await?;

    Ok(pending_jobs)
}

pub async fn update_obligation_status(
    pool: &PgPool,
    obligation_id: Uuid,
    new_status: &str,
) -> Result<(), Error> {
    sqlx::query!(
        r#"
        UPDATE compliance_obligations
        SET status = $1, last_verified_at = $2
        WHERE id = $3
        "#,
        new_status,
        Utc::now(),
        obligation_id
    )
    .execute(pool)
    .await?;

    Ok(())
}